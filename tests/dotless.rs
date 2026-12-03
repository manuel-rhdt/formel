//! A soft-dotted letter under an accent loses its dot through the font's `dtls` feature
//! (`<mover accent="true"><mi>𝐢</mi><mo>^</mo></mover>`). Unicode encodes a dotless form only for
//! the italic i and j, so for the other styles the dotless glyph is reachable only through the font.
#![cfg(feature = "mathml_parser")]

use formel::host::{Fragment, GlyphCode, MathFont, ShapeOptions};
use formel::mathmlparser;
use formel::shaper::Shaper;
use formel::standalone::StyleOptions;

/// Latin Modern Math maps i, j and their bold, italic, bold italic, sans and monospace forms in
/// `dtls`.
const FONT: &[u8] = include_bytes!("testfiles/latinmodern-math.otf");

fn font() -> Shaper {
    Shaper::from_static(FONT, 0).unwrap()
}

/// The glyph of the first child of the first child of `<math>`, laid out from `body`.
fn base_glyph(font: &Shaper, body: &str) -> GlyphCode {
    let xml = format!("<math>{body}</math>");
    let document = mathmlparser::parse(xml.as_bytes()).expect("valid MathML");
    let options = StyleOptions {
        font_size: font.units_per_em() as f32,
        ..Default::default()
    };
    let result = formel::layout(&document, font, options);
    let root = document.root().unwrap();
    let outer = document.node(root).children[0];
    let base = document.node(outer).children[0];
    result.layouts[&base]
        .fragments
        .iter()
        .find_map(|fragment| match fragment {
            Fragment::Glyphs { glyphs, .. } => glyphs.first().map(|g| g.glyph),
            _ => None,
        })
        .expect("the base is a glyph")
}

fn glyph_with(font: &Shaper, c: &str, dotless: bool) -> GlyphCode {
    let options = ShapeOptions {
        dotless,
        ..Default::default()
    };
    font.shape(c, options)[0].glyph_code
}

/// (letter as written, the character it is shaped as)
const LETTERS: &[(&str, &str)] = &[
    ("\u{1D422}", "\u{1D422}"), // MATHEMATICAL BOLD SMALL I
    ("\u{1D423}", "\u{1D423}"), // MATHEMATICAL BOLD SMALL J
    ("i", "\u{1D456}"),         // single-letter <mi>: italic
    ("\u{1D48A}", "\u{1D48A}"), // MATHEMATICAL BOLD ITALIC SMALL I
];

#[test]
fn the_font_has_dotless_forms() {
    let font = font();
    for &(_, shaped) in LETTERS {
        assert_ne!(
            glyph_with(&font, shaped, false),
            glyph_with(&font, shaped, true),
            "{shaped:?}"
        );
    }
}

#[test]
fn an_accent_removes_the_dot() {
    let font = font();
    for &(letter, shaped) in LETTERS {
        // (a macron that does not stretch is the short accent of `\bar`, not a rule)
        for accent in [
            "<mo>^</mo>",
            "<mo>\u{2192}</mo>",
            "<mo>\u{2DC}</mo>",
            "<mo>\u{B4}</mo>",
            "<mo>\u{2D9}</mo>",
            "<mo>\u{307}</mo>",
            "<mo>\u{A8}</mo>",
            r#"<mo stretchy="false">\u{AF}</mo>"#,
        ] {
            let glyph = base_glyph(
                &font,
                &format!(r#"<mover accent="true"><mi>{letter}</mi>{accent}</mover>"#),
            );
            assert_eq!(
                glyph,
                glyph_with(&font, shaped, true),
                "{letter:?} under {accent:?}"
            );
        }
        // also in an munderover, and with `accent` on the operator (MathML 3)
        let glyph = base_glyph(
            &font,
            &format!(
                r#"<munderover><mi>{letter}</mi><mi>a</mi><mo accent="true">^</mo></munderover>"#
            ),
        );
        assert_eq!(
            glyph,
            glyph_with(&font, shaped, true),
            "{letter:?} in munderover"
        );
    }
    // an upright i (mathvariant="normal")
    let glyph = base_glyph(
        &font,
        r#"<mover accent="true"><mi mathvariant="normal">i</mi><mo>^</mo></mover>"#,
    );
    assert_eq!(glyph, glyph_with(&font, "i", true));
}

#[test]
fn the_dot_stays_without_an_accent_over_the_base() {
    let font = font();
    let bold_i = "\u{1D422}";
    let dotted = glyph_with(&font, bold_i, false);
    for body in [
        // not an accent
        format!(r#"<mover accent="false"><mi>{bold_i}</mi><mo>^</mo></mover>"#),
        // an accent under the base
        format!(r#"<munder accentunder="true"><mi>{bold_i}</mi><mo>^</mo></munder>"#),
        // a rule over the base (`\overline`), as in TeX
        format!(
            r#"<mover accent="true"><mi>{bold_i}</mi><mo stretchy="true">&#x203E;</mo></mover>"#
        ),
        format!(r#"<mover accent="true"><mi>{bold_i}</mi><mo>&#x2015;</mo></mover>"#),
        // (a macron that the markup stretches is a line, and a line is a rule)
        format!(r#"<mover accent="true"><mi>{bold_i}</mi><mo stretchy="true">&#xAF;</mo></mover>"#),
        // a superscript
        format!("<msup><mi>{bold_i}</mi><mo>^</mo></msup>"),
    ] {
        assert_eq!(base_glyph(&font, &body), dotted, "{body}");
    }
}

/// The dot goes only when the accent sits on the letter: a base of several letters keeps its dots
/// (`\widehat{ij}`, a hat over `<mi>min</mi>`), as in TeX.
#[test]
fn the_dot_stays_in_a_longer_base() {
    let font = font();
    // (the first glyph of a multi-letter `<mi>`, which is upright)
    let dotted_i = glyph_with(&font, "i", false);
    for text in ["ij", "ii"] {
        let body = format!(r#"<mover accent="true"><mi>{text}</mi><mo>^</mo></mover>"#);
        assert_eq!(base_glyph(&font, &body), dotted_i, "{body}");
    }
    let dotted_bold_i = glyph_with(&font, "\u{1D422}", false);
    let body = "<mover accent=\"true\"><mi>\u{1D422}\u{1D423}</mi><mo>^</mo></mover>";
    assert_eq!(base_glyph(&font, body), dotted_bold_i, "{body}");
    // a letter that is not soft-dotted is unchanged anyway
    let body = r#"<mover accent="true"><mi>x</mi><mo>^</mo></mover>"#;
    assert_eq!(
        base_glyph(&font, body),
        glyph_with(&font, "\u{1D465}", false)
    );
}

#[test]
fn font_feature_settings_can_turn_dtls_off() {
    let font = font();
    let options = ShapeOptions {
        dotless: true,
        font_features: formel::standalone::parse_font_feature_settings("\"dtls\" 0").unwrap(),
        ..Default::default()
    };
    assert_eq!(
        font.shape("\u{1D422}", options)[0].glyph_code,
        glyph_with(&font, "\u{1D422}", false)
    );
}

/// A dot accent replaces the dot of the letter like any other accent, so an accent over it sits
/// over the dot: `\hat{\dot{𝐢}}` is the bold i with a hat over its dot (there is no bold ı to
/// write it with).
#[test]
fn a_dot_accent_under_another_accent_replaces_the_dot() {
    let font = font();
    let bold_i = "\u{1D422}";
    let dotless = glyph_with(&font, bold_i, true);
    for dot in ["&#x2D9;", "&#x307;"] {
        let xml = format!(
            r#"<math><mover accent="true"><mover accent="true"><mi>{bold_i}</mi><mo>{dot}</mo></mover><mo>^</mo></mover></math>"#
        );
        let document = mathmlparser::parse(xml.as_bytes()).expect("valid MathML");
        let options = StyleOptions {
            font_size: font.units_per_em() as f32,
            ..Default::default()
        };
        let result = formel::layout(&document, &font, options);
        let outer = document.node(document.root().unwrap()).children[0];
        let inner = document.node(outer).children[0];
        let letter = document.node(inner).children[0];
        let glyph = result.layouts[&letter]
            .fragments
            .iter()
            .find_map(|fragment| match fragment {
                Fragment::Glyphs { glyphs, .. } => glyphs.first().map(|g| g.glyph),
                _ => None,
            })
            .expect("the letter is a glyph");
        assert_eq!(glyph, dotless, "{xml}");
    }
}

/// Unicode has a dotless i and j only in italic. In any other `mathvariant` (bold, say) ı and ȷ
/// become that family's i and j, shaped with the font's `dtls`.
#[test]
fn dotless_letters_in_other_families_use_dtls() {
    let font = font();
    for (variant, text, shaped) in [
        ("bold", "\u{131}", "\u{1D422}"),
        ("bold", "\u{237}", "\u{1D423}"),
        ("bold-italic", "\u{131}", "\u{1D48A}"),
        ("sans-serif", "\u{131}", "\u{1D5C2}"),
    ] {
        let body = format!(r#"<mrow><mi mathvariant="{variant}">{text}</mi></mrow>"#);
        assert_eq!(
            base_glyph(&font, &body),
            glyph_with(&font, shaped, true),
            "{body}"
        );
    }
    // italic has its own dotless letter, which needs no feature
    let body = "<mrow><mi>\u{131}</mi></mrow>";
    assert_eq!(
        base_glyph(&font, body),
        glyph_with(&font, "\u{1D6A4}", false)
    );
    // an explicit setting of `dtls` wins
    let body =
        r#"<mrow><mi mathvariant="bold" style="font-feature-settings: 'dtls' 0">ı</mi></mrow>"#;
    assert_eq!(
        base_glyph(&font, body),
        glyph_with(&font, "\u{1D422}", false)
    );
    // with a dotted i in the same token, `dtls` would take its dot too: the ı is left as it is
    let body = r#"<mrow><mi mathvariant="bold">iı</mi></mrow>"#;
    assert_eq!(
        base_glyph(&font, body),
        glyph_with(&font, "\u{1D422}", false)
    );
}
