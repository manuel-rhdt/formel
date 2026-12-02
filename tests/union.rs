//! `StyleOptions::merge_outlines`: what belongs together is reported as one `Fragment::Path`.
#![cfg(all(feature = "mathml_parser", feature = "union"))]

use formel::host::{Fragment, MathFont, NodeLayout, PathCommand};
use formel::mathmlparser;
use formel::shaper::Shaper;
use formel::standalone::{MathDocument, NodeId, StyleOptions};

const FONT: &[u8] = include_bytes!("testfiles/latinmodern-math.otf");

struct Layout {
    document: MathDocument,
    layouts: std::collections::HashMap<NodeId, NodeLayout>,
}

impl Layout {
    /// The fragments of every node, in document order.
    fn fragments(&self) -> Vec<&Fragment> {
        let mut nodes: Vec<_> = self.layouts.keys().copied().collect();
        nodes.sort();
        nodes
            .into_iter()
            .flat_map(|node| &self.layouts[&node].fragments)
            .collect()
    }

    fn paths(&self) -> Vec<&Vec<PathCommand>> {
        self.fragments()
            .into_iter()
            .filter_map(|f| match f {
                Fragment::Path(commands) => Some(commands),
                _ => None,
            })
            .collect()
    }

    fn glyphs(&self) -> usize {
        self.fragments()
            .into_iter()
            .map(|f| match f {
                Fragment::Glyphs { glyphs, .. } => glyphs.len(),
                _ => 0,
            })
            .sum()
    }

    fn rules(&self) -> usize {
        self.fragments()
            .into_iter()
            .filter(|f| matches!(f, Fragment::Rule(_)))
            .count()
    }
}

fn layout(math: &str, merge_outlines: bool) -> Layout {
    let document = mathmlparser::parse(math.as_bytes()).expect("valid MathML");
    let font = Shaper::from_slice(FONT, 0).expect("font has a MATH table");
    let options = StyleOptions {
        font_size: font.units_per_em() as f32,
        merge_outlines,
        ..Default::default()
    };
    let layouts = formel::layout(&document, &font, options).layouts;
    Layout { document, layouts }
}

fn contours(path: &[PathCommand]) -> usize {
    path.iter()
        .filter(|c| matches!(c, PathCommand::MoveTo(_)))
        .count()
}

#[test]
fn off_by_default() {
    let math = "<math><msqrt><mi>x</mi></msqrt></math>";
    let document = mathmlparser::parse(math.as_bytes()).unwrap();
    let font = Shaper::from_slice(FONT, 0).unwrap();
    let default = formel::layout(&document, &font, StyleOptions::default());
    assert!(
        default
            .layouts
            .values()
            .flat_map(|l| &l.fragments)
            .all(|f| !matches!(f, Fragment::Path(_)))
    );
}

#[test]
fn radical_bar_and_surd_are_one_contour() {
    let math = "<math><msqrt><mi>x</mi></msqrt></math>";
    let plain = layout(math, false);
    let merged = layout(math, true);
    assert_eq!((plain.glyphs(), plain.rules(), plain.paths().len()), (2, 1, 0));
    // the bar is part of the surd; the radicand `x` stays a glyph of its own
    assert_eq!((merged.glyphs(), merged.rules()), (1, 0));
    let paths = merged.paths();
    assert_eq!(paths.len(), 1);
    assert_eq!(contours(paths[0]), 1, "surd and bar are one contour");
}

#[test]
fn fraction_bar_is_left_alone() {
    let math = "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>";
    assert_eq!(layout(math, false).fragments(), layout(math, true).fragments());
}

#[test]
fn overlapping_glyphs_that_are_not_a_group_are_left_alone() {
    // glyphs of one token whose boxes overlap (kerned pairs, italic overhangs)
    for math in [
        "<math><mtext>AVAVAVAV</mtext></math>",
        "<math><mi>fffff</mi></math>",
        "<math><mrow><mi>f</mi><mi>f</mi><mo>&#x2062;</mo><mi>j</mi></mrow></math>",
    ] {
        assert_eq!(layout(math, false).fragments(), layout(math, true).fragments());
    }
}

#[test]
fn a_horizontal_assembly_is_one_contour() {
    let math = r#"<math><mover><mpadded width="9000px"><mi mathvariant="normal">A</mi></mpadded>
        <mo stretchy="true">&#x23DE;</mo></mover></math>"#;
    let plain = layout(math, false);
    let merged = layout(math, true);
    assert!(plain.glyphs() > 2, "the brace is an assembly");
    assert_eq!(merged.glyphs(), 1, "only the `A` is left");
    assert_eq!(merged.paths().len(), 1);
}

#[test]
fn nothing_to_merge_is_unchanged() {
    let math = "<math><mi>x</mi><mo>=</mo><mn>2</mn></math>";
    assert_eq!(layout(math, false).fragments(), layout(math, true).fragments());
}

#[test]
fn parts_of_an_assembly_are_one_contour() {
    // a parenthesis around something far taller than the largest variant
    let math = r#"<math><mrow><mo stretchy="true" symmetric="true">(</mo>
        <mpadded height="9000px" depth="9000px"><mi mathvariant="normal">A</mi></mpadded></mrow></math>"#;
    let plain = layout(math, false);
    let merged = layout(math, true);
    let parts = plain.glyphs() - 1; // all but the `A`
    assert!(parts >= 3, "the parenthesis is an assembly of {parts} parts");
    assert_eq!(merged.glyphs(), 1, "only the `A` is left");
    let paths = merged.paths();
    assert_eq!(paths.len(), 1);
    assert_eq!(contours(paths[0]), 1, "one contour");
}

#[cfg(feature = "svg")]
#[test]
fn the_svg_draws_the_merged_path() {
    use formel::svg_renderer::{self, Flags};
    let font = Shaper::from_slice(FONT, 0).unwrap();
    let units = font.units_per_em() as f32;
    let merged = layout("<math><msqrt><mi>x</mi></msqrt></math>", true);
    let svg = svg_renderer::render_to_string(
        &merged.document,
        &merged.layouts,
        &font,
        units,
        Flags::default(),
    );
    assert_eq!(svg.matches("<rect").count(), 0, "{svg}");
    assert_eq!(svg.matches(r#"fill-rule="evenodd""#).count(), 1, "{svg}");
}
