//! The outlines that belong together are drawn as one path by `svg_renderer::render_merged_to_string`.
#![cfg(all(feature = "mathml_parser", feature = "union"))]

use formel::host::MathFont;
use formel::mathmlparser;
use formel::shaper::Shaper;
use formel::standalone::StyleOptions;
use formel::svg_renderer::{self, Flags};

const FONT: &[u8] = include_bytes!("testfiles/latinmodern-math.otf");

/// The formula as SVG, glyph by glyph and merged.
fn render(math: &str) -> (String, String) {
    let document = mathmlparser::parse(math.as_bytes()).expect("valid MathML");
    let font = Shaper::from_slice(FONT, 0).expect("font has a MATH table");
    let units_per_em = font.units_per_em() as f32;
    let options = StyleOptions {
        font_size: units_per_em,
        ..Default::default()
    };
    let typeset = formel::layout(&document, &font, options);
    let flags = Flags::default();
    (
        svg_renderer::render_to_string(&document, &typeset.layouts, &font, units_per_em, flags),
        svg_renderer::render_merged_to_string(
            &document,
            &typeset.layouts,
            &font,
            units_per_em,
            flags,
        ),
    )
}

/// The `d` of every merged path, which are the ones drawn with the even-odd rule.
fn merged_paths(svg: &str) -> Vec<&str> {
    svg.split("<path")
        .filter(|path| path.contains(r#"fill-rule="evenodd""#))
        .map(|path| {
            let start = path.find("d=\"").expect("a d attribute") + 3;
            let end = start + path[start..].find('"').unwrap();
            &path[start..end]
        })
        .collect()
}

fn count(svg: &str, needle: &str) -> usize {
    svg.matches(needle).count()
}

#[test]
fn radical_bar_and_surd_are_one_contour() {
    let (plain, merged) = render("<math><msqrt><mi>x</mi></msqrt></math>");
    assert_eq!(count(&plain, "<rect"), 1, "the bar is a rectangle: {plain}");
    assert_eq!(count(&merged, "<rect"), 0, "the bar is part of the surd: {merged}");
    let paths = merged_paths(&merged);
    assert_eq!(paths.len(), 1, "{merged}");
    assert_eq!(count(paths[0], "M"), 1, "surd and bar are one contour: {}", paths[0]);
    // the radicand is not part of it
    assert_eq!(count(&merged, "<path"), 2, "{merged}");
}

#[test]
fn fraction_bar_is_left_alone() {
    let (plain, merged) = render("<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>");
    assert_eq!(plain, merged);
}

#[test]
fn parts_of_an_assembly_are_one_contour() {
    // a parenthesis around something far taller than the largest variant
    let math = r#"<math><mrow><mo stretchy="true" symmetric="true">(</mo>
        <mpadded height="9000px" depth="9000px"><mi mathvariant="normal">A</mi></mpadded></mrow></math>"#;
    let (plain, merged) = render(math);
    let parts = count(&plain, "<path") - 1; // all but the `A`
    assert!(parts >= 3, "the parenthesis is an assembly of {parts} parts");
    let paths = merged_paths(&merged);
    assert_eq!(paths.len(), 1, "{merged}");
    assert_eq!(count(paths[0], "M"), 1, "one contour: {}", paths[0]);
    assert_eq!(count(&merged, "<path"), 2, "the `A` and the parenthesis");
}

#[test]
fn nothing_to_merge_renders_as_before() {
    let (plain, merged) = render("<math><mi>x</mi><mo>=</mo><mn>2</mn></math>");
    assert_eq!(plain, merged);
}
