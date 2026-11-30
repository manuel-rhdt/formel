#![cfg(feature = "mathml_parser")]
//! The helpers for a host's stylesheet: `script_is_accent` and `token_text`.

use formel::host::{
    Accents, MathElement, MathStructure, TokenText, accents as resolve, script_is_accent,
    token_text,
};
use formel::mathmlparser::parse;
use formel::standalone::MathDocument;
use formel::unicode_math::Family;

fn doc(mathml: &str) -> (MathDocument, usize) {
    let xml = format!(r#"<math xmlns="http://www.w3.org/1998/Math/MathML">{mathml}</math>"#);
    let doc = parse(xml.as_bytes()).expect("valid MathML");
    let root = doc.root().unwrap();
    let element = MathStructure::children(&doc, root).next().unwrap();
    (doc, element)
}

fn accents(mathml: &str) -> Vec<bool> {
    let (doc, parent) = doc(mathml);
    (0..4)
        .map(|index| script_is_accent(&doc, parent, index))
        .collect()
}

#[test]
fn the_attribute_of_the_element_decides_first() {
    assert!(accents(r#"<mover accent="true"><mi>x</mi><mi>y</mi></mover>"#)[1]);
    assert!(!accents(r#"<mover accent="false"><mi>x</mi><mo>^</mo></mover>"#)[1]);
    assert!(!accents(r#"<mover accent="false"><mi>x</mi><mo accent="true">^</mo></mover>"#)[1]);
}

#[test]
fn then_the_operator_and_its_default() {
    // Temml's \hat{x}, \vec{x}, \overbrace
    assert_eq!(
        accents("<mover><mi>x</mi><mo>^</mo></mover>"),
        [false, true, false, false]
    );
    assert!(accents("<mover><mi>x</mi><mo>\u{20D7}</mo></mover>")[1]);
    assert!(accents("<mover><mi>x</mi><mo>\u{23DE}</mo></mover>")[1]);
    assert!(accents("<munder><mi>x</mi><mo>\u{23DF}</mo></munder>")[1]);
    // pandoc
    assert!(accents(r#"<mover><mi>x</mi><mo accent="true">*</mo></mover>"#)[1]);
    assert!(!accents(r#"<mover><mi>x</mi><mo accent="false">^</mo></mover>"#)[1]);
    // an embellished operator
    assert!(accents("<mover><mi>x</mi><mrow><mo>~</mo></mrow></mover>")[1]);
    // not operators, or not accents
    assert!(!accents("<mover><mi>x</mi><mi>^</mi></mover>")[1]);
    assert!(!accents("<mover><mi>x</mi><mo>\u{2033}</mo></mover>")[1]);
    assert!(!accents("<mover><mi>x</mi><mn>2</mn></mover>")[1]);
}

#[test]
fn only_scripts_of_under_over_elements_are_accents() {
    assert_eq!(
        accents(
            r#"<munderover accent="true" accentunder="false"><mo>∑</mo><mi>a</mi><mi>b</mi></munderover>"#
        ),
        [false, false, true, false]
    );
    assert_eq!(
        accents(r#"<munderover><mo>∑</mo><mo>‾</mo><mi>b</mi></munderover>"#),
        [false, true, false, false]
    );
    assert_eq!(accents("<msup><mi>x</mi><mo>^</mo></msup>"), [false; 4]);
}

#[test]
fn token_text_applies_text_transform() {
    let text = |element, raw, variant| token_text(element, raw, variant).text;
    assert_eq!(text(MathElement::Mi, "x", None), "𝑥");
    assert_eq!(text(MathElement::Mi, "sin", None), "sin");
    assert_eq!(text(MathElement::Mn, "x", None), "x");
    assert_eq!(text(MathElement::Mi, "x", Some(Family::Bold)), "𝐱");
    assert_eq!(text(MathElement::Mi, "x", Some(Family::Normal)), "x");
    assert_eq!(text(MathElement::Mo, "-", None), "\u{2212}");
    assert_eq!(text(MathElement::Mtext, "-'", None), "\u{2010}\u{2032}");
}

#[test]
fn styled_dotless_letters_ask_for_dtls() {
    assert_eq!(
        token_text(MathElement::Mi, "ı", Some(Family::Bold)),
        TokenText {
            text: "𝐢".into(),
            dotless: true
        }
    );
    assert_eq!(
        token_text(MathElement::Mi, "ȷ", Some(Family::DoubleStruck)),
        TokenText {
            text: "𝕛".into(),
            dotless: true
        }
    );
    // italic has its own dotless letters
    assert_eq!(
        token_text(MathElement::Mi, "ı", None),
        TokenText {
            text: "𝚤".into(),
            dotless: false
        }
    );
    assert!(!token_text(MathElement::Mi, "i", Some(Family::Bold)).dotless);
    // dtls would also take the dot off the i
    assert!(!token_text(MathElement::Mi, "ıi", Some(Family::Bold)).dotless);
}

#[test]
fn accents_of_an_element() {
    let flags = |mathml: &str| {
        let (doc, element) = doc(mathml);
        resolve(&doc, element)
    };
    let both = |under, over| Accents { under, over };
    assert_eq!(
        flags("<mover><mi>x</mi><mo>^</mo></mover>"),
        both(false, true)
    );
    assert_eq!(
        flags("<munder><mi>x</mi><mo>\u{23DF}</mo></munder>"),
        both(true, false)
    );
    assert_eq!(
        flags(r#"<munderover accentunder="true"><mo>∑</mo><mi>a</mi><mo>^</mo></munderover>"#),
        both(true, true)
    );
    assert_eq!(
        flags("<munderover><mo>∑</mo><mi>a</mi><mi>b</mi></munderover>"),
        both(false, false)
    );
    assert_eq!(
        flags(r#"<mover accent="false"><mi>x</mi><mo>^</mo></mover>"#),
        both(false, false)
    );
    // other elements, and an under/over element without its scripts
    assert_eq!(
        flags("<msup><mi>x</mi><mo>^</mo></msup>"),
        both(false, false)
    );
    assert_eq!(
        flags(r#"<mover accent="true"><mi>x</mi></mover>"#),
        both(false, false)
    );
}
