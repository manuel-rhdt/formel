//! Characters that are accents by default (MathML 3's `accent` property of the operator
//! dictionary, curated): a script made of one is an accent without `accent="true"`, as Temml
//! writes `\hat`, `\vec`, `\bar` or `\overbrace`. The characters MathML 3 marks but that are not
//! accents (quotation marks, primes, ordinal indicators, superscript digits, curved arrows) stay
//! ordinary scripts.
#![cfg(feature = "mathml_parser")]

use formel::host::{MathFont, NodeLayout};
use formel::mathmlparser;
use formel::shaper::Shaper;
use formel::standalone::StyleOptions;

const FONT: &[u8] = include_bytes!("testfiles/latinmodern-math.otf");

/// The layouts of the base and the script of the first child of `<math>`.
fn layouts(font: &Shaper, body: &str) -> (NodeLayout, NodeLayout) {
    let xml = format!("<math>{body}</math>");
    let document = mathmlparser::parse(xml.as_bytes()).expect("valid MathML");
    let options = StyleOptions {
        font_size: font.units_per_em() as f32,
        ..Default::default()
    };
    let result = formel::layout(&document, font, options);
    let element = document.node(document.root().unwrap()).children[0];
    let [base, script] = document.node(element).children[..] else {
        panic!("two children")
    };
    (
        result.layouts[&base].clone(),
        result.layouts[&script].clone(),
    )
}

/// `<mover>` (or `<munder>`) of `base` and `script`, with `attribute` on it.
fn element(under: bool, base: &str, script: &str, attribute: &str) -> String {
    if under {
        format!("<munder{attribute}>{base}{script}</munder>")
    } else {
        format!("<mover{attribute}>{base}{script}</mover>")
    }
}

/// Without an attribute the script is placed as with `accent="true"` (or `accentunder`), and not
/// as with `"false"`.
fn assert_accent(font: &Shaper, under: bool, base: &str, script: &str) {
    let name = if under { " accentunder" } else { " accent" };
    let default = layouts(font, &element(under, base, script, ""));
    let accent = layouts(
        font,
        &element(under, base, script, &format!(r#"{name}="true""#)),
    );
    let not = layouts(
        font,
        &element(under, base, script, &format!(r#"{name}="false""#)),
    );
    let placement =
        |(base, script): &(NodeLayout, NodeLayout)| (base.location, script.location, script.size);
    assert_eq!(
        placement(&default),
        placement(&accent),
        "{script} is an accent"
    );
    assert_ne!(
        placement(&default),
        placement(&not),
        "{script}: accent or not makes a difference"
    );
}

#[test]
fn temml_accents_are_accents() {
    let font = Shaper::from_static(FONT, 0).unwrap();
    let x = "<mi>x</mi>";
    let ab = "<mrow><mi>a</mi><mi>b</mi></mrow>";
    // Temml's markup (0.14), which never writes `accent`
    for (base, script) in [
        (x, r#"<mo stretchy="false">ˆ</mo>"#), // \hat
        (x, r#"<mo stretchy="false">→</mo>"#), // \vec
        (x, r#"<mo stretchy="false">‾</mo>"#), // \bar
        (x, r#"<mo stretchy="false">¨</mo>"#), // \ddot
        (x, r#"<mo stretchy="false">˚</mo>"#), // \mathring
        (ab, r#"<mo stretchy="true">→</mo>"#), // \overrightarrow
        (ab, r#"<mo stretchy="true">⏞</mo>"#), // \overbrace
        (x, "<mo>\u{20D7}</mo>"),              // a combining accent MathML 3 does not list
    ] {
        assert_accent(&font, false, base, script);
    }
    for (base, script) in [
        (x, r#"<mo stretchy="true">~</mo>"#),  // \utilde
        (ab, r#"<mo stretchy="true">⏟</mo>"#), // \underbrace
    ] {
        assert_accent(&font, true, base, script);
    }
}

/// The combining marks below exist only to be accents: under a base they are accents without
/// `accentunder`, like the combining marks above.
#[test]
fn combining_marks_below_are_accents() {
    let font = Shaper::from_static(FONT, 0).unwrap();
    let ab = "<mrow><mi>a</mi><mi>b</mi></mrow>";
    for c in [
        '\u{316}', '\u{317}', '\u{323}', '\u{324}', '\u{325}', '\u{32C}', '\u{32D}', '\u{32E}',
        '\u{32F}', '\u{330}', '\u{331}', '\u{332}', '\u{333}', '\u{20EC}', '\u{20ED}', '\u{20EE}',
        '\u{20EF}', '\u{34D}',
    ] {
        assert_accent(&font, true, ab, &format!("<mo>{c}</mo>"));
    }
}

#[test]
fn quotes_primes_superscripts_and_curved_arrows_are_not_accents() {
    let font = Shaper::from_static(FONT, 0).unwrap();
    for script in [
        "<mo>″</mo>",
        "<mo>\"</mo>",
        "<mo>²</mo>",
        "<mo>ª</mo>",
        "<mo>↶</mo>",
        "<mo>↷</mo>",
    ] {
        let default = layouts(&font, &element(false, "<mi>x</mi>", script, ""));
        let not = layouts(
            &font,
            &element(false, "<mi>x</mi>", script, r#" accent="false""#),
        );
        let placement = |(base, script): &(NodeLayout, NodeLayout)| {
            (base.location, script.location, script.size)
        };
        assert_eq!(
            placement(&default),
            placement(&not),
            "{script} is not an accent"
        );
    }
}
