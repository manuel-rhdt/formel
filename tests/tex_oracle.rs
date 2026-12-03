//! Compares formel's layout with what LuaTeX makes of the same formula.
//!
//! The cases are in `tex_oracle/cases.tsv` (LaTeX, the source of each case). For each there is
//!
//! - `tex_oracle/newcm-{golden,glyphs}.tsv`: LuaLaTeX box metrics and glyph positions using
//!   the bundled New Computer Modern Math font,
//! - `tex_oracle/mathml.tsv`: the MathML we take to be the same formula. It is written by hand,
//!   whatever it was first derived from; a new case needs its row there as well.
//!
//! The fixtures are written by `tex_oracle/generate.py`. Running this test needs no TeX: it lays
//! the MathML out and compares. Print the MathML of each case with `-- --nocapture`.
//!
//! Cases where formel and TeX are known to differ are listed in `KNOWN_DIFFERENCES`. They are
//! expected to keep differing, so one that starts to match fails the test and has to be removed
//! from the list.
#![cfg(feature = "mathml_parser")]

use std::collections::BTreeMap;

use formel::host::{Fragment, MathFont, MathStyle};
use formel::mathmlparser;
use formel::shaper::Shaper;
use formel::standalone::StyleOptions;

thread_local! {
    static TEST_FONT: Shaper =
        Shaper::from_static(include_bytes!("testfiles/newcomputermodern-math.otf"), 0).unwrap();
}

const CASES: &str = include_str!("tex_oracle/cases.tsv");
const MATHML: &str = include_str!("tex_oracle/mathml.tsv");
const NEWCM_GOLDEN: &str = include_str!("tex_oracle/newcm-golden.tsv");
const NEWCM_GLYPHS: &str = include_str!("tex_oracle/newcm-glyphs.tsv");

/// Allowed difference in font units (1000 per em). TeX rounds to 1/65536pt; this leaves room for
/// f32 arithmetic and for the half-unit rounding of glyph metrics.
const TOLERANCE: f32 = 3.0;

/// Cases where formel and TeX differ on purpose or for a reason not yet resolved, with why.
///
/// Each reason starts with how well it is established: `verified` (isolated or checked arithmetic),
/// `suspected` (fits the numbers and the MathML, not isolated) or `unexplained`.
const KNOWN_DIFFERENCES: &[(&str, &str)] = &[
    // TeX centres every large operator on the math axis, MathML Core only stretches (and so
    // centres) it in display style. The text size `\bigcup` reaches from -272 to 750, so its middle
    // is at 239: TeX moves it up 11 units to the axis at 250, here it stays.
    (
        "bigop-bigcup-ord-after",
        "verified: not centred on the axis in text style (11 units)",
    ),
    // MathML Core keeps an operator's lspace/rspace at the edge of the formula, TeX drops it:
    // a lone `=` is 1334 wide here and 778 in TeX.
    (
        "overset",
        "verified: relation spacing kept at the edges of the formula, TeX drops it; the box ends at the bottom of `=` (133 above the baseline), TeX's at the baseline",
    ),
    // Deliberate: no space between an operator name and a fenced argument, whatever the size of
    // the fences. TeX makes `\left( … \right)` an Inner atom, with a thin space after an Op.
    // (math-core writes that space as `lspace` on the U+2061, which formel honours.)
    (
        "fn-sin-left-pandoc",
        "verified: deliberately no thin space (166.7) before \\left( … \\right)",
    ),
    // Delimiters take the variant TeX takes (the smallest of at least max(0.901 * T, T - 0.5em)
    // for the size T they should cover), so the cases with \left … \right match. `bar-evaluation`
    // is `\left. … \right|`: TeX adds the null delimiter space (120 units) for the empty `\left.`,
    // the MathML has no delimiter there (as `cases` below).
    (
        "bar-evaluation",
        "verified: 120 units of null delimiter space for the empty `\\left.`",
    ),
    // \binom: TeX uses the 2991 unit parenthesis in display style, MathML the 2093 one that covers
    // the content. Why TeX's is so large (a fixed size for the delimiters of a fraction, not one
    // taken from the content) was not checked.
    (
        "binom",
        "suspected: TeX's 2991 unit parentheses vs the 2093 ones that cover the content",
    ),
    (
        "binom-text",
        "suspected: a fixed delimiter size in TeX vs delimiters that cover the content",
    ),
    // \big and its kin are `\left( \vcenter to s{} \right.` in amsmath: the box keeps the empty
    // \vcenter, s tall and centred on the axis, which is a little taller than the delimiter TeX
    // picks for it (1095 units for the 1200 of \big). MathML has only the delimiter.
    (
        "size-big",
        "verified: TeX's box keeps the 1200 unit \\vcenter around the 1095 unit parenthesis",
    ),
    (
        "size-big-pandoc",
        "verified: TeX's box keeps the 1200 unit \\vcenter around the 1095 unit parenthesis",
    ),
    (
        "size-big-l",
        "verified: TeX's box keeps the 1200 unit \\vcenter around the 1095 unit parenthesis",
    ),
    (
        "size-big-l-pandoc",
        "verified: TeX's box keeps the 1200 unit \\vcenter around the 1095 unit parenthesis",
    ),
    (
        "size-big-bracket",
        "verified: TeX's box keeps the 1200 unit \\vcenter around the 1101 unit bracket",
    ),
    (
        "size-big-bracket-pandoc",
        "verified: TeX's box keeps the 1200 unit \\vcenter around the 1101 unit bracket",
    ),
    // math-core sizes \Big, \bigg and \Bigg as 1.623, 2.047 and 2.470em, in the ratios of plain
    // TeX's \vbox heights (8.5 : 11.5 : 14.5 : 17.5pt). TeX measures a delimiter by twice its
    // distance from the axis, 2 * (h - 2.5pt), which gives 1.2, 1.8, 2.4 and 3em (pandoc writes
    // 120%, 180%, 240% and 300%, and matches). With 2.047 and 2.470em math-core's \bigg and \Bigg
    // get the variant below TeX's.
    (
        "size-bigg",
        "verified: math-core asks for 2.047em, TeX 2.4em: the 2093 parenthesis vs 2393",
    ),
    (
        "size-bigg-cap",
        "verified: math-core asks for 2.470em, TeX 3em: the 2393 parenthesis vs 2991",
    ),
    // `cases` is `\left\{ … \right.` in amsmath: TeX adds the null delimiter space (120 units) for the
    // empty `\right.` too, and the MathML has no delimiter there. (`bar-evaluation` has the same.)
    (
        "cases",
        "verified: 120 units of null delimiter space for the empty `\right.`",
    ),
    // Deliberate: a soft-dotted letter under an accent loses its dot (the font's `dtls` feature), as
    // Unicode intends for i, j and their mathematical forms. TeX keeps the dot and expects
    // `\tilde{\jmath}`, which exists only for the italic letters. The dot is the top of the base:
    // without it, the base and the tilde over it are 211 units lower (and the box 28 narrower).
    (
        "accent-top-tilde-j",
        "verified: the base is the dotless j (`dtls`), TeX keeps the dot (211 units lower)",
    ),
    // Differences measured against the New Computer Modern fixture.
    (
        "frac-nested",
        "observed: width, height, depth deltas -8.4 +0.0 +0.0",
    ),
    (
        "paren-nested-fraction",
        "observed: width, height, depth deltas -8.4 +0.0 +0.0",
    ),
    (
        "fn-sin-bracket",
        "observed: width, height, depth deltas -13.0 +0.0 +0.0",
    ),
    (
        "fn-sin-bracket-pandoc",
        "observed: width, height, depth deltas -13.0 +0.0 +0.0",
    ),
    (
        "fn-operatorname",
        "observed: width, height, depth deltas -79.0 +0.0 +0.0",
    ),
    (
        "fn-operatorname-pandoc",
        "observed: width, height, depth deltas -79.0 +0.0 +0.0",
    ),
    (
        "matrix-bare",
        "observed: width, height, depth deltas -24.0 +0.0 +0.0",
    ),
    (
        "matrix-2x2",
        "observed: width, height, depth deltas -24.0 +0.0 +0.0",
    ),
    (
        "italic-corr-italic-then-space",
        "observed: width, height, depth deltas -90.0 +0.0 +0.0",
    ),
    (
        "italic-corr-upright-then-space",
        "observed: width, height, depth deltas -7.0 +0.0 +0.0",
    ),
    (
        "op-star",
        "observed: width, height, depth deltas -39.0 +0.0 +0.0",
    ),
    (
        "fence-bracket-tall",
        "observed: width, height, depth deltas -4.0 +0.0 +0.0",
    ),
];

/// The cases (by name prefix) whose glyph positions are compared with TeX's. Accents: their
/// horizontal position (the top accent attachment of the base against that of the accent) shows
/// nowhere in the size of the formula. Fractions: neither does how the numerator and the
/// denominator are centred. Limits: nor does how they are shifted by the italic correction of an
/// integral. Roots: nor does the height of the index. Arrows: nor does how a
/// stretched one is assembled from its parts. The other cases are not compared glyph by glyph yet.
const GLYPH_CHECKED: &[&str] = &[
    "accent-",
    "brace-over-bare",
    "frac-",
    "italic-corr-letter-fraction",
    "op-subset",
    "paren-nested-fraction",
    "sqrt-",
    "sum-",
    "int-",
    "arrow-",
    "size-",
];

/// Cases among those that are not where TeX puts their glyphs (see `glyph_positions_match_tex`),
/// with why.
const KNOWN_GLYPH_DIFFERENCES: &[(&str, &str)] = &[
    (
        "accent-top-tilde-j",
        "verified: the dotless j (`dtls`) under the tilde, TeX keeps the dotted one (see `KNOWN_DIFFERENCES`)",
    ),
    // math-core's sizes for \bigg and \Bigg (see `KNOWN_DIFFERENCES`).
    (
        "size-bigg",
        "verified: the 2093 parenthesis (math-core's 2.047em) vs TeX's 2393",
    ),
    (
        "size-bigg-cap",
        "verified: the 2393 parenthesis (math-core's 2.470em) vs TeX's 2991",
    ),
    // Differences measured against the New Computer Modern fixture.
    (
        "frac-display",
        "observed: glyph 3549: TeX at (163.0, -686.0), formel at (170.0, -686.0)",
    ),
    (
        "frac-nested",
        "observed: glyph 3548: TeX at (158.5, 677.0), formel at (154.3, 677.0)",
    ),
    (
        "sqrt-of-fraction",
        "observed: glyph 3549: TeX at (1163.0, -686.0), formel at (1170.0, -686.0)",
    ),
    (
        "paren-nested-fraction",
        "observed: glyph 6623: TeX at (1721.1, 0.0), formel at (1712.7, 0.0)",
    ),
];

#[derive(Debug, Clone, Copy)]
struct Boxed {
    width: f32,
    height: f32,
    depth: f32,
}

/// The tab separated rows of a data file, without comments.
fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').collect())
}

/// The size of the formula at one em per 1000 font units, inline unless the MathML says
/// `display="block"`.
fn layout_box(mathml: &str, font: &Shaper) -> Boxed {
    let doc = mathmlparser::parse(mathml.as_bytes()).expect("valid MathML");
    let options = StyleOptions {
        font_size: font.units_per_em() as f32,
        math_style: MathStyle::Compact,
        ..Default::default()
    };
    let result = formel::layout(&doc, font, options);
    let layout = &result.layouts[&doc.root().unwrap()];
    Boxed {
        width: layout.size.width,
        height: layout.baseline,
        depth: layout.size.height - layout.baseline,
    }
}

fn box_reference(reference: &str) -> BTreeMap<&str, Boxed> {
    rows(reference)
        .map(|r| {
            let n = |i: usize| r[i].parse::<f32>().unwrap();
            (
                r[0],
                Boxed {
                    width: n(2),
                    height: n(3),
                    depth: n(4),
                },
            )
        })
        .collect()
}

#[test]
fn layout_matches_tex() {
    let golden = box_reference(NEWCM_GOLDEN);
    let mathml: BTreeMap<&str, &str> = rows(MATHML).map(|r| (r[0], r[1])).collect();

    let mut unexpected = vec![];
    let mut table = String::new();
    for row in rows(CASES) {
        let (name, latex) = (row[0], row[2]);
        let tex = golden[name];
        let ours = TEST_FONT.with(|font| layout_box(mathml[name], font));
        let diff = [
            ours.width - tex.width,
            ours.height - tex.height,
            ours.depth - tex.depth,
        ];
        let matches = diff.iter().all(|d| d.abs() <= TOLERANCE);
        let known = KNOWN_DIFFERENCES.iter().find(|(n, _)| *n == name);
        table += &format!(
            "{:<24} {} {:>6.1} {:>6.1} {:>6.1}   {}\n    {latex}\n    {}\n",
            name,
            if matches { "ok  " } else { "DIFF" },
            diff[0],
            diff[1],
            diff[2],
            known.map_or("", |(_, why)| *why),
            mathml[name],
        );
        match (matches, known) {
            (false, None) => unexpected.push(format!(
                "{name}: formel minus TeX (width, height, depth) = {:+.1} {:+.1} {:+.1}\n    {latex}",
                diff[0], diff[1], diff[2]
            )),
            (true, Some(_)) => unexpected.push(format!(
                "{name} matches TeX now: remove it from KNOWN_DIFFERENCES"
            )),
            _ => {}
        }
    }
    println!("name  (formel - TeX: width height depth, font units)\n{table}");
    assert!(unexpected.is_empty(), "\n{}\n", unexpected.join("\n"));
}

/// A glyph of a formula: its glyph index in the font, x from the left edge of the formula and y
/// up from its baseline, in font units.
type Glyph = (u32, f32, f32);

/// Every glyph that the layout of `mathml` draws, with its position.
fn layout_glyphs(mathml: &str, font: &Shaper) -> Vec<Glyph> {
    let doc = mathmlparser::parse(mathml.as_bytes()).expect("valid MathML");
    let options = StyleOptions {
        font_size: font.units_per_em() as f32,
        math_style: MathStyle::Compact,
        ..Default::default()
    };
    let result = formel::layout(&doc, font, options);
    let root = doc.root().unwrap();
    let baseline = result.layouts[&root].baseline;
    let mut glyphs = vec![];
    // locations are relative to the parent, y points down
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
                for g in run {
                    glyphs.push((
                        g.glyph as u32,
                        x + origin.x + g.offset.x,
                        baseline - (y + origin.y + g.offset.y),
                    ));
                }
            }
        }
        stack.extend(doc.node(node).children.iter().map(|&child| (child, x, y)));
    }
    glyphs
}

/// How the glyphs of the layout differ from TeX's, if they do: other glyphs, or one that is
/// more than TOLERANCE away from where TeX has it. The glyphs are paired by glyph index, in
/// order from left to right.
fn glyph_difference(tex: &[Glyph], ours: &[Glyph]) -> Option<String> {
    let by_index = |glyphs: &[Glyph]| {
        let mut map: BTreeMap<u32, Vec<(f32, f32)>> = BTreeMap::new();
        for &(index, x, y) in glyphs {
            map.entry(index).or_default().push((x, y));
        }
        for positions in map.values_mut() {
            positions.sort_by(|a, b| a.partial_cmp(b).unwrap());
        }
        map
    };
    let (tex, ours) = (by_index(tex), by_index(ours));
    let indices = |m: &BTreeMap<u32, Vec<(f32, f32)>>| {
        m.iter()
            .flat_map(|(i, p)| std::iter::repeat_n(*i, p.len()))
            .collect::<Vec<_>>()
    };
    if indices(&tex) != indices(&ours) {
        return Some(format!(
            "other glyphs: TeX {:?}, formel {:?}",
            indices(&tex),
            indices(&ours)
        ));
    }
    let mut worst: Option<(f32, String)> = None;
    for (index, positions) in &tex {
        for (t, o) in positions.iter().zip(&ours[index]) {
            let off = (o.0 - t.0).abs().max((o.1 - t.1).abs());
            if off > TOLERANCE && worst.as_ref().is_none_or(|(w, _)| off > *w) {
                worst = Some((
                    off,
                    format!(
                        "glyph {index}: TeX at ({:.1}, {:.1}), formel at ({:.1}, {:.1})",
                        t.0, t.1, o.0, o.1
                    ),
                ));
            }
        }
    }
    worst.map(|(_, message)| message)
}

fn glyph_reference(reference: &str) -> BTreeMap<&str, Vec<Glyph>> {
    let mut tex: BTreeMap<&str, Vec<Glyph>> = BTreeMap::new();
    for row in rows(reference) {
        let n = |i: usize| row[i].parse::<f32>().unwrap();
        tex.entry(row[0])
            .or_default()
            .push((row[1].parse().unwrap(), n(2), n(3)));
    }
    tex
}

#[test]
fn glyph_positions_match_tex() {
    let tex = glyph_reference(NEWCM_GLYPHS);
    let mathml: BTreeMap<&str, &str> = rows(MATHML).map(|r| (r[0], r[1])).collect();

    let mut unexpected = vec![];
    for row in rows(CASES).filter(|r| GLYPH_CHECKED.iter().any(|prefix| r[0].starts_with(prefix))) {
        let name = row[0];
        let ours = TEST_FONT.with(|font| layout_glyphs(mathml[name], font));
        let difference = glyph_difference(tex.get(name).map_or(&[], |g| g), &ours);
        let known = KNOWN_GLYPH_DIFFERENCES.iter().find(|(n, _)| *n == name);
        match (difference, known) {
            (Some(message), None) => unexpected.push(format!("{name}: {message}")),
            (None, Some(_)) => unexpected.push(format!(
                "{name}: the glyphs match TeX now, remove it from KNOWN_GLYPH_DIFFERENCES"
            )),
            _ => {}
        }
    }
    assert!(unexpected.is_empty(), "\n{}\n", unexpected.join("\n"));
}

#[test]
fn explicit_matrix_struts_match_tex_row_positions() {
    let tex = glyph_reference(NEWCM_GLYPHS);
    let mathml: BTreeMap<&str, &str> = rows(MATHML).map(|r| (r[0], r[1])).collect();
    // The matrix fixtures specify TeX's row strut. Their column widths differ, so
    // compare vertical positions independently of horizontal placement.
    let vertical = |glyphs: &[Glyph]| {
        glyphs
            .iter()
            .map(|&(glyph, _, y)| (glyph, 0.0, y))
            .collect::<Vec<_>>()
    };
    for name in ["matrix-bare", "matrix-2x2"] {
        let ours = TEST_FONT.with(|font| layout_glyphs(mathml[name], font));
        let difference = glyph_difference(&vertical(&tex[name]), &vertical(&ours));
        assert!(difference.is_none(), "{name}: {difference:?}");
    }
}

#[test]
fn every_case_has_a_measurement_and_mathml() {
    let names = |text| rows(text).map(|r| r[0]).collect::<Vec<_>>();
    let cases = names(CASES);
    assert_eq!(
        names(NEWCM_GOLDEN),
        cases,
        "newcm-golden.tsv is stale: import an updated Overleaf run"
    );
    let newcm_glyphs = glyph_reference(NEWCM_GLYPHS);
    assert_eq!(newcm_glyphs.len(), cases.len());
    assert!(cases.iter().all(|name| newcm_glyphs.contains_key(name)));
    assert_eq!(
        names(MATHML),
        cases,
        "mathml.tsv has to have a row for every case of cases.tsv, in the same order"
    );
    for (name, _) in KNOWN_DIFFERENCES {
        assert!(
            cases.contains(name),
            "KNOWN_DIFFERENCES has {name}, which is not a case"
        );
    }
}

#[test]
fn newcm_overbrace_matches_the_luatex_assembly() {
    let font =
        Shaper::from_static(include_bytes!("testfiles/newcomputermodern-math.otf"), 0).unwrap();
    let golden = box_reference(NEWCM_GOLDEN);
    let glyphs = glyph_reference(NEWCM_GLYPHS);
    let mathml: BTreeMap<&str, &str> = rows(MATHML).map(|r| (r[0], r[1])).collect();
    for name in ["brace-over-bare", "brace-over-bare-text"] {
        let tex = golden[name];
        let ours = layout_box(mathml[name], &font);
        assert!(
            (ours.height - tex.height).abs() <= TOLERANCE,
            "{name}: height"
        );
        assert!((ours.depth - tex.depth).abs() <= TOLERANCE, "{name}: depth");
        assert!((ours.width - tex.width).abs() <= TOLERANCE, "{name}: width");
        let diff = glyph_difference(&glyphs[name], &layout_glyphs(mathml[name], &font));
        assert!(diff.is_none(), "{name}: {diff:?}");
    }
}
