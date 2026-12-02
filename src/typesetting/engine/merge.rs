//! Merging the outlines that belong together (feature `union`).
//!
//! A node paints its glyphs and rules as shapes of their own. Where two such shapes are meant to read
//! as one, that leaves seams: the parts of a stretched glyph assembly (a tall brace or integral)
//! overlap by at least `MinConnectorOverlap`, and the bar of a radical is a rectangle that starts
//! where the surd ends. Under anti-aliasing the shared edges can show as hairlines, and the overlaps
//! double-paint translucent colors and strokes.
//!
//! [`merge_fragments`] finds the glyphs and rules of one node that touch and replaces each such group
//! by a [`Fragment::Path`] holding the union of their outlines, computed with the sweep line of
//! [`linesweeper`]. Everything else is left as it is.
//!
//! The engine says what belongs together (see `LBox::join`): the parts of a glyph assembly are one
//! group, the surd of a radical and its bar another. Nothing else is merged: ordinary glyphs that
//! happen to overlap, or a fraction bar, stay as they are. A rule that starts at the end of a glyph of
//! its group (the bar next to the surd) may merely touch the glyph's ink, or leave a gap if the ink
//! ends before the advance, so such a rule is first extended into the glyph by half its thickness.

use std::collections::BTreeMap;

use kurbo::{Affine, BezPath, PathEl, Rect as KRect, Shape};
use linesweeper::FillRule;
use linesweeper::topology::Topology;

use crate::host::{Fragment, MathFont, PathCommand, Point};

struct Piece {
    path: BezPath,
    bbox: KRect,
    is_rule: bool,
}

/// `fragments`, the fragments of one node (relative to its border box), with the members of every
/// group (`joins[i]` is the group of `fragments[i]`) replaced by one [`Fragment::Path`], which takes
/// the place of the group's first fragment. A group is left as it is if the font cannot tell the
/// outlines of its glyphs or the sweep fails.
pub(super) fn merge_fragments<F: MathFont>(
    font: &F,
    fragments: Vec<Fragment>,
    joins: &[Option<u32>],
) -> Vec<Fragment> {
    let mut groups: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (index, join) in joins.iter().enumerate() {
        if let Some(join) = join {
            groups.entry(*join).or_default().push(index);
        }
    }

    // the path that replaces the first fragment of a group, and the fragments that go away
    let mut replacement: BTreeMap<usize, Vec<PathCommand>> = BTreeMap::new();
    let mut removed = std::collections::HashSet::new();
    for members in groups.into_values() {
        let Some(mut pieces) = collect_pieces(font, &fragments, &members) else {
            continue;
        };
        if pieces.len() < 2 {
            continue;
        }
        attach_rules(&mut pieces);
        let Some(path) = union(pieces.iter()) else {
            continue;
        };
        replacement.insert(members[0], to_commands(&path));
        removed.extend(members.iter().copied());
    }
    if replacement.is_empty() {
        return fragments;
    }

    let mut out = Vec::with_capacity(fragments.len());
    for (index, fragment) in fragments.into_iter().enumerate() {
        if let Some(commands) = replacement.remove(&index) {
            out.push(Fragment::Path(commands));
        } else if !removed.contains(&index) {
            out.push(fragment);
        }
    }
    out
}

/// The outlines of the glyphs and the rectangles of the rules among the fragments `members` of
/// `fragments`, in px with y down; `None` if the font has no outlines.
fn collect_pieces<F: MathFont>(
    font: &F,
    fragments: &[Fragment],
    members: &[usize],
) -> Option<Vec<Piece>> {
    let mut pieces = Vec::new();
    for &index in members {
        match &fragments[index] {
            Fragment::Glyphs {
                origin,
                font_size,
                glyphs,
            } => {
                let scale = (font_size / font.units_per_em() as f32) as f64;
                for glyph in glyphs {
                    let commands = font.glyph_outline(glyph.glyph)?;
                    let mut path = from_commands(&commands);
                    if path.elements().is_empty() {
                        continue;
                    }
                    let x = (origin.x + glyph.offset.x) as f64;
                    let y = (origin.y + glyph.offset.y) as f64;
                    // font units, y up -> px, y down
                    path.apply_affine(Affine::new([scale, 0.0, 0.0, -scale, x, y]));
                    pieces.push(Piece {
                        bbox: path.bounding_box(),
                        path,
                        is_rule: false,
                    });
                }
            }
            Fragment::Rule(r) => {
                let rect = KRect::new(
                    r.origin.x as f64,
                    r.origin.y as f64,
                    r.right() as f64,
                    r.bottom() as f64,
                );
                pieces.push(Piece {
                    path: rect.to_path(0.0),
                    bbox: rect,
                    is_rule: true,
                });
            }
            // not solid shapes that can be joined to something; the engine does not group them
            Fragment::DashedRule(_) | Fragment::Line { .. } | Fragment::Path(_) => {}
        }
    }
    Some(pieces)
}

/// Extends a rule that starts shortly after the ink of a glyph (the bar of a radical, next to its
/// surd) back into that glyph, so that the two overlap and the union has no seam to bridge.
///
/// The font is what makes the join exact (STIX Two lets the top stroke of its surds reach under the
/// start of the bar, see `tests/radical.rs`), but MathML Core only says that the bar starts at the
/// surd's advance, and a font whose ink ends before that would leave a gap.
fn attach_rules(pieces: &mut [Piece]) {
    let glyph_boxes: Vec<KRect> = pieces
        .iter()
        .filter(|p| !p.is_rule)
        .map(|p| p.bbox)
        .collect();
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

fn from_commands(commands: &[PathCommand]) -> BezPath {
    let point = |p: Point| kurbo::Point::new(p.x as f64, p.y as f64);
    let mut path = BezPath::new();
    for command in commands {
        match *command {
            PathCommand::MoveTo(p) => path.move_to(point(p)),
            PathCommand::LineTo(p) => path.line_to(point(p)),
            PathCommand::QuadTo(a, b) => path.quad_to(point(a), point(b)),
            PathCommand::CurveTo(a, b, c) => path.curve_to(point(a), point(b), point(c)),
            PathCommand::Close => path.close_path(),
        }
    }
    path
}

fn to_commands(path: &BezPath) -> Vec<PathCommand> {
    let point = |p: kurbo::Point| Point::new(p.x as f32, p.y as f32);
    path.elements()
        .iter()
        .map(|element| match *element {
            PathEl::MoveTo(p) => PathCommand::MoveTo(point(p)),
            PathEl::LineTo(p) => PathCommand::LineTo(point(p)),
            PathEl::QuadTo(a, b) => PathCommand::QuadTo(point(a), point(b)),
            PathEl::CurveTo(a, b, c) => PathCommand::CurveTo(point(a), point(b), point(c)),
            PathEl::ClosePath => PathCommand::Close,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use linesweeper::{BinaryOp, binary_op};

    fn piece(path: BezPath) -> Piece {
        Piece {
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
