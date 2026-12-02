//! Proof of concept: draw what belongs together as one outline.
//!
//! The renderer normally paints every glyph of a run, and every rule, as a shape of its own. Where
//! two such shapes are meant to read as one, that leaves seams: the parts of a stretched glyph
//! assembly (a tall brace or integral) overlap by at least `MinConnectorOverlap`, and the overbar of
//! a radical is a rectangle that starts where the surd ends. Under anti-aliasing the shared edges can
//! show as hairlines, and the overlapping areas double-paint translucent colours and strokes.
//!
//! [`merge_fragments`] finds the pieces of one node that touch and replaces each such group by the
//! union of its outlines, computed with the sweep line of [`linesweeper`]. Everything else is left to
//! the ordinary drawing code, so a formula without such groups renders exactly as before.
//!
//! What counts as "touching" is deliberately simple: the bounding boxes of two pieces intersect, which
//! covers the overlapping parts of an assembly. Groups that the boxes join without an actual overlap
//! just come out as disjoint contours of one path. The one case that needs care is a rule that starts
//! at the end of a glyph (the radical bar next to the surd): its box may merely touch the glyph's, or
//! leave a gap if the glyph's ink ends before its advance, so such a rule is first extended into the
//! glyph by half its thickness.

use std::collections::HashMap;
use std::fmt::Write;

use kurbo::{Affine, BezPath, PathEl, Rect as KRect, Shape};
use linesweeper::FillRule;
use linesweeper::topology::Topology;

use super::{GlyphOutlines, Merged};
use crate::host::{Fragment, Point};

struct Piece {
    /// `(fragment, glyph)`, see `Merged::handled`.
    id: (usize, usize),
    path: BezPath,
    bbox: KRect,
    is_rule: bool,
}

/// Unions the touching glyphs and rules among `fragments`, the fragments of the node at `origin`.
pub(super) fn merge_fragments<F: GlyphOutlines + ?Sized>(
    font: &F,
    units_per_em: f32,
    origin: Point,
    fragments: &[Fragment],
) -> Merged {
    let mut pieces = collect_pieces(font, units_per_em, origin, fragments);
    if pieces.len() < 2 {
        return Merged::default();
    }
    attach_rules(&mut pieces);

    // connected components of the "bounding boxes intersect" relation
    let mut parent: Vec<usize> = (0..pieces.len()).collect();
    fn find(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    for i in 0..pieces.len() {
        for j in i + 1..pieces.len() {
            let a = pieces[i].bbox;
            let b = pieces[j].bbox;
            if a.x0 <= b.x1 && b.x0 <= a.x1 && a.y0 <= b.y1 && b.y0 <= a.y1 {
                let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                parent[ri] = rj;
            }
        }
    }
    let mut components: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in 0..pieces.len() {
        let root = find(&mut parent, i);
        components.entry(root).or_default().push(i);
    }

    let mut merged = Merged::default();
    let mut components: Vec<_> = components.into_values().filter(|c| c.len() > 1).collect();
    components.sort(); // the order of the paths in the output should not depend on hashing
    for component in components {
        let Some(path) = union(component.iter().map(|&i| &pieces[i])) else {
            continue; // leave the pieces to the ordinary drawing code
        };
        merged.paths.push(svg_path_data(&path));
        merged
            .handled
            .extend(component.iter().map(|&i| pieces[i].id));
    }
    merged
}

fn collect_pieces<F: GlyphOutlines + ?Sized>(
    font: &F,
    units_per_em: f32,
    origin: Point,
    fragments: &[Fragment],
) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for (index, fragment) in fragments.iter().enumerate() {
        match fragment {
            Fragment::Glyphs {
                origin: run_origin,
                font_size,
                glyphs,
            } => {
                let scale = font_size / units_per_em;
                for (glyph_index, glyph) in glyphs.iter().enumerate() {
                    let (data, face_scale) = font.glyph_path(glyph.glyph);
                    let Ok(mut path) = BezPath::from_svg(&data) else {
                        continue;
                    };
                    if path.elements().is_empty() {
                        continue;
                    }
                    let s = (scale * face_scale) as f64;
                    let x = (origin.x + run_origin.x + glyph.offset.x) as f64;
                    let y = (origin.y + run_origin.y + glyph.offset.y) as f64;
                    // font units, y up -> px, y down (the same transform as `draw_glyph`)
                    path.apply_affine(Affine::new([s, 0.0, 0.0, -s, x, y]));
                    pieces.push(Piece {
                        id: (index, glyph_index),
                        bbox: path.bounding_box(),
                        path,
                        is_rule: false,
                    });
                }
            }
            Fragment::Rule(r) => {
                let rect = KRect::new(
                    (origin.x + r.origin.x) as f64,
                    (origin.y + r.origin.y) as f64,
                    (origin.x + r.right()) as f64,
                    (origin.y + r.bottom()) as f64,
                );
                pieces.push(Piece {
                    id: (index, 0),
                    path: rect.to_path(0.0),
                    bbox: rect,
                    is_rule: true,
                });
            }
            // dashed rules and lines are not solid shapes that can be joined to something
            Fragment::DashedRule(_) | Fragment::Line { .. } => {}
        }
    }
    pieces
}

/// Extends a rule that starts shortly after the ink of a glyph (the bar of a radical, next to its
/// surd) back into that glyph, so that the two overlap and the union has no seam to bridge.
///
/// The font is what makes the join exact (STIX Two lets the top stroke of its surds reach under the
/// start of the bar, see `tests/radical.rs`), but MathML Core only says that the bar starts at the
/// surd's advance, and a font whose ink ends before that would leave a gap.
fn attach_rules(pieces: &mut [Piece]) {
    let glyph_boxes: Vec<KRect> = pieces.iter().filter(|p| !p.is_rule).map(|p| p.bbox).collect();
    for piece in pieces.iter_mut().filter(|p| p.is_rule) {
        let rule = piece.bbox;
        let thickness = rule.width().min(rule.height());
        let reach = thickness; // the largest gap that is bridged
        let overlap = thickness / 2.0;
        let target = glyph_boxes
            .iter()
            .filter(|g| g.y0 < rule.y1 && rule.y0 < g.y1) // next to the rule, not above or below
            .filter(|g| g.x1 < rule.x0 && rule.x0 - g.x1 <= reach)
            .map(|g| g.x1 - overlap)
            .fold(f64::INFINITY, f64::min);
        if target.is_finite() {
            piece.bbox = KRect::new(target, rule.y0, rule.x1, rule.y1);
            piece.path = piece.bbox.to_path(0.0);
        }
    }
}

/// The union of the outlines of `pieces`, as simple contours: outer boundaries and holes, whose
/// even-odd fill is the union. `None` if the sweep fails, which it does for non-finite input.
fn union<'a>(pieces: impl Iterator<Item = &'a Piece>) -> Option<BezPath> {
    let mut all = BezPath::new();
    for piece in pieces {
        let mut path = close_subpaths(&piece.path);
        // The non-zero rule sums windings, so pieces with opposite orientations (a rectangle and a
        // glyph, or glyphs of fonts that disagree) would cancel where they overlap. Make every
        // piece positive: the sign of the area of a glyph is that of its outer contours, since
        // holes are smaller than what they are cut out of.
        if path.area() < 0.0 {
            path = path.reverse_subpaths();
        }
        all.extend(path);
    }
    let bbox = all.bounding_box();
    let magnitude = [bbox.x0, bbox.y0, bbox.x1, bbox.y1]
        .into_iter()
        .map(f64::abs)
        .fold(0.0, f64::max);
    if !magnitude.is_finite() {
        return None;
    }
    // the accuracy `linesweeper::binary_op` picks by itself
    let eps = (magnitude * f64::EPSILON * 64.0).max(1e-6);

    // All pieces go into one sweep: with every piece positively oriented, the union is the set of
    // points with a non-zero winding number. (`linesweeper::binary_op(.., BinaryOp::Union)` is the
    // two-operand form of the same thing; see the test that compares them.)
    let topology = Topology::from_path(&all, eps).ok()?;
    let contours = topology.contours(|winding| FillRule::NonZero.is_inside(*winding));
    let mut out = BezPath::new();
    for contour in contours.contours() {
        out.extend(contour.path.iter());
    }
    Some(out)
}

/// `path` with every subpath closed: the sweep wants closed curves, and a fill closes them anyway.
fn close_subpaths(path: &BezPath) -> BezPath {
    let mut out = BezPath::new();
    let mut open = false;
    for element in path.elements() {
        match element {
            PathEl::MoveTo(_) => {
                if open {
                    out.close_path();
                }
                open = true;
            }
            PathEl::ClosePath => open = false,
            _ => {}
        }
        out.push(*element);
    }
    if open {
        out.close_path();
    }
    out
}

/// SVG path data for `path`, rounded to a thousandth of a px.
pub(super) fn svg_path_data(path: &BezPath) -> String {
    fn num(out: &mut String, value: f64) {
        let rounded = (value * 1000.0).round() / 1000.0;
        // `{}` of a float writes the shortest text that reads back to it, and `-0` for negative zero
        let _ = write!(out, "{}", if rounded == 0.0 { 0.0 } else { rounded });
    }
    let mut out = String::new();
    let point = |out: &mut String, command: char, points: &[kurbo::Point]| {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push(command);
        for (i, p) in points.iter().enumerate() {
            out.push(if i == 0 { ' ' } else { ',' });
            num(out, p.x);
            out.push(' ');
            num(out, p.y);
        }
    };
    for element in path.elements() {
        match element {
            PathEl::MoveTo(p) => point(&mut out, 'M', &[*p]),
            PathEl::LineTo(p) => point(&mut out, 'L', &[*p]),
            PathEl::QuadTo(a, b) => point(&mut out, 'Q', &[*a, *b]),
            PathEl::CurveTo(a, b, c) => point(&mut out, 'C', &[*a, *b, *c]),
            PathEl::ClosePath => point(&mut out, 'Z', &[]),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use linesweeper::{BinaryOp, binary_op};

    fn piece(path: BezPath) -> Piece {
        Piece {
            id: (0, 0),
            bbox: path.bounding_box(),
            path,
            is_rule: false,
        }
    }

    fn area(path: &BezPath) -> f64 {
        // contours are simple and nested, so the even-odd area is the sum of the signed areas of
        // the contours taken with alternating signs; the absolute value of each contour is enough
        // here because the tests only use shapes without holes
        let mut total = 0.0;
        let mut current = BezPath::new();
        for element in path.elements() {
            current.push(*element);
            if matches!(element, PathEl::ClosePath) {
                total += current.area().abs();
                current = BezPath::new();
            }
        }
        total
    }

    #[test]
    fn overlapping_rects_have_the_area_of_their_union() {
        let a = KRect::new(0.0, 0.0, 10.0, 4.0);
        let b = KRect::new(8.0, 1.0, 20.0, 5.0);
        let merged = union([piece(a.to_path(0.0)), piece(b.to_path(0.0))].iter()).unwrap();
        // 40 + 48 - the 2 x 3 overlap
        assert!((area(&merged) - 82.0).abs() < 1e-6, "{}", area(&merged));
    }

    #[test]
    fn opposite_orientations_do_not_cancel() {
        let a = KRect::new(0.0, 0.0, 10.0, 4.0).to_path(0.0);
        let b = KRect::new(8.0, 1.0, 20.0, 5.0).to_path(0.0).reverse_subpaths();
        assert!(a.area() * b.area() < 0.0);
        let merged = union([piece(a), piece(b)].iter()).unwrap();
        assert!((area(&merged) - 82.0).abs() < 1e-6, "{}", area(&merged));
    }

    #[test]
    fn agrees_with_the_binary_union_of_linesweeper() {
        let a = kurbo::Circle::new((0.0, 0.0), 5.0).to_path(0.01);
        let b = kurbo::Circle::new((6.0, 1.0), 4.0).to_path(0.01);
        let ours = union([piece(a.clone()), piece(b.clone())].iter()).unwrap();
        let theirs = binary_op(&a, &b, FillRule::NonZero, BinaryOp::Union).unwrap();
        let theirs: f64 = theirs.contours().map(|c| c.path.area().abs()).sum();
        assert!(
            (area(&ours) - theirs).abs() < 1e-6,
            "{} vs {theirs}",
            area(&ours)
        );
    }
}
