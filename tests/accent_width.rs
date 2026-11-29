//! A stretchy accent over a base (`<mo>→</mo>`, `<mo>¯</mo>` in an `mover` with `accent="true"`) as
//! wide as the base, as in TeX: an arrow takes the largest size variant that is no wider than the
//! base (and an assembly of its parts when the base is wider than all of them), and a bar is a
//! rule of the width of the base. MathML Core takes the smallest variant that covers the base,
//! which in a font with a coarse ladder of variants (STIX Two Math: 0.4, 0.9, 1.3, ... em) gives
//! an accent up to twice as wide as a short base.
#![cfg(feature = "mathml_parser")]

use formel::host::{MathConstant, MathFont};
use formel::mathmlparser;
use formel::shaper::Shaper;
use formel::standalone::StyleOptions;

/// The ladders of the combining overline and arrow are in the subset of STIX Two Math, and in
/// New Computer Modern Math, which has a finer one.
const STIX: &[u8] = include_bytes!("testfiles/stixtwo-math-subset-accents.otf");
const NEW_CM: &[u8] = include_bytes!("testfiles/newcomputermodern-math.otf");

/// (the width of the base, the ink width of the accent) of an accent over `base`, in px at one em
/// per font unit.
fn accent_over(font: &Shaper, base: &str, accent: &str) -> (f32, f32) {
    let (base_width, ink_width, _) = accent_box(font, base, accent, false);
    (base_width, ink_width)
}

/// (the width of the base, the ink width and the height of the accent) of an accent over or under
/// `base`, in px at one em per font unit.
fn accent_box(font: &Shaper, base: &str, accent: &str, under: bool) -> (f32, f32, f32) {
    let xml = if under {
        format!(r#"<math><munder accentunder="true">{base}<mo stretchy="true">{accent}</mo></munder></math>"#)
    } else {
        format!(r#"<math><mover accent="true">{base}<mo stretchy="true">{accent}</mo></mover></math>"#)
    };
    let document = mathmlparser::parse(xml.as_bytes()).expect("valid MathML");
    let options = StyleOptions {
        font_size: font.units_per_em() as f32,
        ..Default::default()
    };
    let result = formel::layout(&document, font, options);
    let root = document.root().unwrap();
    let mover = document.node(root).children[0];
    let [base, accent] = document.node(mover).children[..] else {
        panic!("an mover has a base and an accent")
    };
    (
        result.layouts[&base].size.width,
        result.layouts[&accent].ink_width,
        result.layouts[&accent].size.height,
    )
}

/// Bases of widths from less than the first two variants of the accents to more than the largest.
fn bases() -> Vec<(String, String)> {
    let letters = |text: &str| {
        let letters: String = text.chars().map(|c| format!("<mi>{c}</mi>")).collect();
        format!("<mrow>{letters}</mrow>")
    };
    vec![
        ("one letter".into(), "<mi>z</mi>".into()),
        ("two letters".into(), letters("AB")),
        ("four letters".into(), letters("ABABAB")),
        ("more than the largest variant".into(), letters(&"AB".repeat(12))),
    ]
}

#[test]
fn a_bar_over_a_base_is_a_rule_as_wide_as_the_base() {
    for (name, font) in [("STIX Two Math", STIX), ("New Computer Modern Math", NEW_CM)] {
        let font = Shaper::from_static(font, 0).unwrap();
        for accent in ["\u{AF}", "\u{305}"] {
            for (what, base) in bases() {
                let (base_width, bar_width) = accent_over(&font, &base, accent);
                assert!(
                    (bar_width - base_width).abs() <= 1.0,
                    "{name}: a bar ({accent:?}) over {what}: {bar_width} for a base of {base_width}"
                );
            }
        }
        // (and under it)
        for accent in ["\u{AF}", "\u{332}"] {
            for (what, base) in bases() {
                let (base_width, bar_width, _) = accent_box(&font, &base, accent, true);
                assert!(
                    (bar_width - base_width).abs() <= 1.0,
                    "{name}: a bar ({accent:?}) under {what}: {bar_width} for a base of {base_width}"
                );
            }
        }
    }
}

#[test]
fn an_arrow_over_a_base_is_never_wider_than_the_base() {
    for (name, font) in [("STIX Two Math", STIX), ("New Computer Modern Math", NEW_CM)] {
        let font = Shaper::from_static(font, 0).unwrap();
        for (what, base) in bases() {
            let (base_width, arrow_width) = accent_over(&font, &base, "\u{2192}");
            assert!(
                arrow_width <= base_width + 1.0,
                "{name}: an arrow over {what} sticks out: {arrow_width} for a base of {base_width}"
            );
            // (the largest variant that fits is not much narrower than the base in these fonts,
            // and an assembly is as wide as the base)
            assert!(
                arrow_width >= 0.5 * base_width,
                "{name}: an arrow over {what} is much narrower than its base: {arrow_width} for {base_width}"
            );
        }
    }
}

/// The rule that a bar is has the thickness that the font says its rules have, like the fraction
/// bars and the radical rules (`OverbarRuleThickness` over the base, `UnderbarRuleThickness` under
/// it), not the one of the bar glyph, which the font draws thinner than that (STIX Two Math:
/// 47 to 55 units for a rule thickness of 68).
#[test]
fn a_bar_has_the_rule_thickness_of_the_font() {
    for (name, data) in [("STIX Two Math", STIX), ("New Computer Modern Math", NEW_CM)] {
        let font = Shaper::from_static(data, 0).unwrap();
        for (accent, under, constant) in [
            ("\u{AF}", false, MathConstant::OverbarRuleThickness),
            ("\u{305}", false, MathConstant::OverbarRuleThickness),
            ("\u{332}", true, MathConstant::UnderbarRuleThickness),
        ] {
            let thickness = font.constant(constant) as f32;
            assert!(thickness > 0.0, "{name} has a rule thickness");
            for (what, base) in bases() {
                let (_, _, height) = accent_box(&font, &base, accent, under);
                assert!(
                    (height - thickness).abs() <= 0.5,
                    "{name}: a bar ({accent:?}, under: {under}) over {what} is {height} thick, the rule thickness of the font is {thickness}"
                );
            }
        }
    }
}
