//! Checks the MathML of `docs/tex-to-mathml.md`, so that the page cannot drift from the layout.
//!
//! Every ```` ```xml ```` block of the page follows a marker `<!-- tex: NAME KIND -->`:
//!
//! - `oracle`: the MathML of the case NAME of `tex_oracle/mathml.tsv`, which `tex_oracle.rs`
//!   compares with TeX.
//! - `exact`: MathML that gives the box and the glyph positions of TeX.
//! - `default`: MathML with no spacing of its own. It shows what the defaults of formel make of
//!   the construct; how far that is from TeX is a choice, recorded in `DEFAULTS`.
//!
//! `exact` and `default` are compared with `tex_oracle/tables-{golden,glyphs}.tsv`, written by
//! `tex_oracle/generate.py --tables`.
#![cfg(feature = "mathml_parser")]

use std::collections::BTreeMap;

use formel::host::{Fragment, MathFont, MathStyle};
use formel::mathmlparser;
use formel::shaper::Shaper;
use formel::standalone::StyleOptions;

const MATHML: &str = include_str!("tex_oracle/mathml.tsv");
const GOLDEN: &str = include_str!("tex_oracle/tables-golden.tsv");
const GLYPHS: &str = include_str!("tex_oracle/tables-glyphs.tsv");

/// Font units, 1000 per em.
const TOLERANCE: f32 = 3.0;

/// The default layout minus TeX's: width, height, depth. Update these only when changing a default
/// on purpose.
const DEFAULTS: &[(&str, [f32; 3])] = &[
    ("matrix-bare", [0.0, 50.0, 50.0]),
    ("matrix-2x2", [0.0, 50.0, 50.0]),
    ("matrix-3x3", [0.0, 100.0, 100.0]),
    ("matrix-fractions", [0.0, 50.0, 50.0]),
    ("cases", [-272.0, -250.0, -250.0]),
    ("aligned", [0.0, -25.0, -25.0]),
    ("substack", [166.6, 0.0, 558.6]),
    ("smallmatrix", [439.0, 328.2, 382.2]),
];

/// `(name, kind, MathML)` of each block, or `None` without the page (the published crate has no
/// `docs/`).
fn blocks() -> Option<Vec<(String, String, String)>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/tex-to-mathml.md");
    let page = std::fs::read_to_string(path).ok()?;
    let mut lines = page.lines();
    let mut blocks = vec![];
    while let Some(line) = lines.next() {
        let Some(marker) = line.strip_prefix("<!-- tex: ") else {
            continue;
        };
        let (name, kind) = marker.trim_end_matches(" -->").split_once(' ').unwrap();
        assert_eq!(lines.next(), Some("```xml"), "{name}");
        let mathml = lines
            .by_ref()
            .take_while(|&l| l != "```")
            .map(str::trim)
            .collect();
        blocks.push((name.to_owned(), kind.to_owned(), mathml));
    }
    Some(blocks)
}

/// The tab separated rows of a data file, without comments.
fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').collect())
}

/// A glyph index with x from the left edge and y up from the baseline.
type Glyph = (u32, f32, f32);

/// Width, height and depth of the formula, and its glyphs from left to right.
fn lay_out(mathml: &str, font: &Shaper) -> ([f32; 3], Vec<Glyph>) {
    let doc = mathmlparser::parse(mathml.as_bytes()).expect("valid MathML");
    let options = StyleOptions {
        font_size: font.units_per_em() as f32,
        math_style: MathStyle::Compact,
        ..Default::default()
    };
    let result = formel::layout(&doc, font, options);
    let root = doc.root().unwrap();
    let layout = &result.layouts[&root];
    let baseline = layout.baseline;
    let size = [layout.size.width, baseline, layout.size.height - baseline];
    let mut glyphs = vec![];
    let mut stack = vec![(root, 0.0, 0.0)];
    while let Some((node, parent_x, parent_y)) = stack.pop() {
        let Some(layout) = result.layouts.get(&node) else {
            continue;
        };
        let (x, y) = (parent_x + layout.location.x, parent_y + layout.location.y);
        for fragment in &layout.fragments {
            if let Fragment::Glyphs {
                origin,
                glyphs: run,
                ..
            } = fragment
            {
                glyphs.extend(run.iter().map(|g| {
                    (
                        g.glyph as u32,
                        x + origin.x + g.offset.x,
                        baseline - (y + origin.y + g.offset.y),
                    )
                }));
            }
        }
        stack.extend(doc.node(node).children.iter().map(|&child| (child, x, y)));
    }
    (size, sorted(glyphs))
}

fn sorted(mut glyphs: Vec<Glyph>) -> Vec<Glyph> {
    glyphs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    glyphs
}

fn close(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() <= TOLERANCE)
}

#[test]
fn documented_mathml_lays_out_as_stated() {
    let Some(blocks) = blocks() else { return };
    let font =
        Shaper::from_static(include_bytes!("testfiles/newcomputermodern-math.otf"), 0).unwrap();
    let oracle: BTreeMap<&str, &str> = rows(MATHML).map(|r| (r[0], r[1])).collect();
    let number = |s: &str| s.parse::<f32>().unwrap();
    let golden: BTreeMap<&str, [f32; 3]> = rows(GOLDEN)
        .map(|r| (r[0], [number(r[2]), number(r[3]), number(r[4])]))
        .collect();

    let mut failures = vec![];
    for (name, kind, mathml) in &blocks {
        let name = name.as_str();
        if kind == "oracle" {
            if oracle.get(name) != Some(&mathml.as_str()) {
                failures.push(format!("{name}: not the MathML of mathml.tsv"));
            }
            continue;
        }
        let (size, glyphs) = lay_out(mathml, &font);
        let tex = golden[name];
        let diff = [size[0] - tex[0], size[1] - tex[1], size[2] - tex[2]];
        let expected = match kind.as_str() {
            "exact" => [0.0; 3],
            "default" => DEFAULTS.iter().find(|(n, _)| *n == name).unwrap().1,
            _ => panic!("{name}: unknown kind {kind}"),
        };
        if !close(diff, expected) {
            failures.push(format!(
                "{name} {kind}: formel minus TeX is {diff:?}, expected {expected:?}"
            ));
        }
        if kind == "exact" {
            let tex_glyphs = sorted(
                rows(GLYPHS)
                    .filter(|r| r[0] == name)
                    .map(|r| (r[1].parse().unwrap(), number(r[2]), number(r[3])))
                    .collect(),
            );
            let same = tex_glyphs.len() == glyphs.len()
                && tex_glyphs
                    .iter()
                    .zip(&glyphs)
                    .all(|(t, g)| t.0 == g.0 && close([t.1, t.2, 0.0], [g.1, g.2, 0.0]));
            if !same {
                failures.push(format!(
                    "{name}: glyphs differ\n  TeX    {tex_glyphs:?}\n  formel {glyphs:?}"
                ));
            }
        }
    }
    // every table construct is documented both ways
    for name in golden.keys() {
        for kind in ["exact", "default"] {
            if !blocks.iter().any(|(n, k, _)| n == name && k == kind) {
                failures.push(format!("{name}: no `{kind}` block"));
            }
        }
    }
    assert!(failures.is_empty(), "\n{}\n", failures.join("\n"));
}
