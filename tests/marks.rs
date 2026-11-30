//! What a mark over or under a base looks like depends on what kind of mark it is, not on how
//! it is encoded and not only on whether it is an accent:
//!
//! - A diacritic (hat, tilde, caron, macron, ...) marks its base. Stretched, it takes the largest
//!   variant no wider than the base, as in TeX, so it never sticks out beyond a base it could fit.
//!   (Every stretched over- and underscript does, whatever its kind.)
//! - A line (overline, underline) is a rule as wide as the base.
//! - A spanning mark (an arrow, a brace or bracket) stretches by the same rule as a diacritic
//!   (fonts design their ladders of variants for TeX's rule); as an accent that does not stretch,
//!   an arrow is the vector accent.
//!
//! The encodings of one mark (`~`, U+02DC and U+0303; `^`, U+02C6 and U+0302) are the same mark:
//! they stretch alike by default, and as an accent or stretched they draw the same glyph over a
//! base. A script that is neither is drawn as written. A macron is a diacritic,
//! not a line, unless the markup asks to stretch it.
#![cfg(feature = "mathml_parser")]

use formel::host::{Fragment, MathFont, NodeLayout};
use formel::mathmlparser;
use formel::shaper::Shaper;
use formel::standalone::StyleOptions;

const LATIN_MODERN: &[u8] = include_bytes!("testfiles/latinmodern-math.otf");
const NEW_CM: &[u8] = include_bytes!("testfiles/newcomputermodern-math.otf");
const STIX: &[u8] = include_bytes!("testfiles/stixtwo-math-subset-accents.otf");

fn fonts() -> Vec<(&'static str, Shaper)> {
    [
        ("Latin Modern Math", LATIN_MODERN),
        ("New Computer Modern Math", NEW_CM),
        ("STIX Two Math", STIX),
    ]
    .into_iter()
    .map(|(name, data)| (name, Shaper::from_static(data, 0).unwrap()))
    .collect()
}

/// The layouts of the children of the first element of `<math>`, laid out at one px per font
/// unit.
fn children(font: &Shaper, body: &str) -> Vec<NodeLayout> {
    let xml = format!("<math>{body}</math>");
    let document = mathmlparser::parse(xml.as_bytes()).expect("valid MathML");
    let options = StyleOptions {
        font_size: font.units_per_em() as f32,
        ..Default::default()
    };
    let result = formel::layout(&document, font, options);
    let element = document.node(document.root().unwrap()).children[0];
    document
        .node(element)
        .children
        .iter()
        .map(|child| result.layouts[child].clone())
        .collect()
}

/// The glyphs a layout paints.
fn glyphs(layout: &NodeLayout) -> Vec<u32> {
    layout
        .fragments
        .iter()
        .flat_map(|fragment| match fragment {
            Fragment::Glyphs { glyphs, .. } => glyphs.iter().map(|g| g.glyph).collect(),
            _ => vec![],
        })
        .collect()
}

/// Whether the font has a glyph for `c` (the STIX Two Math subset has only some of the marks).
fn has_glyph(font: &Shaper, c: &str) -> bool {
    let layouts = children(font, &format!("<mrow><mo>{c}</mo></mrow>"));
    !glyphs(&layouts[0]).contains(&0)
}

fn is_rule(layout: &NodeLayout) -> bool {
    layout
        .fragments
        .iter()
        .any(|fragment| matches!(fragment, Fragment::Rule(_)))
}

fn row(letters: &str) -> String {
    let letters: String = letters.chars().map(|c| format!("<mi>{c}</mi>")).collect();
    format!("<mrow>{letters}</mrow>")
}

fn bases() -> Vec<String> {
    vec![
        "<mi>A</mi>".into(),
        row("AB"),
        row("ABC"),
        "<mrow><mi>a</mi><mo>+</mo><mi>b</mi><mo>+</mo><mi>c</mi></mrow>".into(),
        row(&"AB".repeat(8)),
    ]
}

/// The markup a mark comes in: Temml's (no `accent`), an accent, and an explicit non-accent.
const ACCENT_ATTRIBUTES: [&str; 3] = ["", r#" accent="true""#, r#" accent="false""#];

/// Braces and arrows stretch by TeX's rule like the diacritics: the largest variant that fits the
/// base, or an assembly as wide as a base wider than every variant. They neither stick out
/// beyond a base they could fit nor fall far short of it.
#[test]
fn braces_and_arrows_fit_their_base() {
    for (name, font) in fonts() {
        let em = font.units_per_em() as f32;
        for base in bases().into_iter().skip(2) {
            for attribute in ACCENT_ATTRIBUTES {
                for (element, mark) in [
                    ("mover", "⏞"),
                    ("munder", "⏟"),
                    ("mover", "→"),
                    ("mover", "←"),
                    ("mover", "↔"),
                    // combining arrows and harpoons
                    ("mover", "\u{20D0}"),
                    ("mover", "\u{20D1}"),
                    ("mover", "\u{20D6}"),
                    ("mover", "\u{20D7}"),
                    ("munder", "\u{20EC}"),
                    ("munder", "\u{20ED}"),
                    ("mover", "\u{33F}"),
                    ("munder", "\u{333}"),
                    ("mover", "\u{20E1}"),
                    ("munder", "\u{20EE}"),
                    ("munder", "\u{20EF}"),
                    ("munder", "\u{34D}"),
                ] {
                    if !has_glyph(&font, mark) {
                        continue;
                    }
                    let accent = attribute.replace(
                        "accent",
                        if element == "munder" {
                            "accentunder"
                        } else {
                            "accent"
                        },
                    );
                    let layouts = children(
                        &font,
                        &format!("<{element}{accent}>{base}<mo>{mark}</mo></{element}>"),
                    );
                    let (base_width, mark_width) = (layouts[0].size.width, layouts[1].ink_width);
                    // (a top accent may use the base's trailing italic correction)
                    assert!(
                        mark_width <= base_width + 0.15 * em,
                        "{name}: {mark} in <{element}{accent}> over {base} sticks out: {mark_width} for a base of {base_width}"
                    );
                    assert!(
                        mark_width >= 0.5 * base_width,
                        "{name}: {mark} in <{element}{accent}> over {base} falls short: {mark_width} for a base of {base_width}"
                    );
                }
            }
        }
    }
}

/// A stretchy diacritic never sticks out beyond a base it could fit (TeX's rule), however it is
/// encoded and whether or not the markup calls it an accent.
#[test]
fn stretched_diacritics_do_not_stick_out() {
    for (name, font) in fonts() {
        for base in bases().into_iter().skip(1) {
            for mark in [
                "^", "\u{2C6}", "\u{302}", "~", "\u{2DC}", "\u{303}", "\u{2C7}", "\u{30C}",
            ] {
                for attribute in ACCENT_ATTRIBUTES {
                    let layouts = children(
                        &font,
                        &format!(
                            r#"<mover{attribute}>{base}<mo stretchy="true">{mark}</mo></mover>"#
                        ),
                    );
                    let (base_width, mark_width) = (layouts[0].size.width, layouts[1].ink_width);
                    // (a top accent may use the base's trailing italic correction)
                    assert!(
                        mark_width <= base_width + 0.15 * font.units_per_em() as f32,
                        "{name}: {mark:?} in <mover{attribute}> over {base}: {mark_width} for a base of {base_width}"
                    );
                }
            }
        }
    }
}

/// The spacing and combining forms of a mark are one mark: by default they stretch alike, and
/// they draw the same glyphs over the same base.
#[test]
fn the_encodings_of_a_mark_draw_alike() {
    let classes: [&[&str]; 3] = [
        &["^", "\u{2C6}", "\u{302}"],
        &["~", "\u{2DC}", "\u{303}"],
        &["\u{2C7}", "\u{30C}"],
    ];
    for (name, font) in fonts() {
        for base in bases() {
            for attribute in ACCENT_ATTRIBUTES {
                for stretchy in ["", r#" stretchy="true""#, r#" stretchy="false""#] {
                    for class in classes {
                        // (a script that is neither an accent nor stretched is drawn as written)
                        if attribute.contains("false") && stretchy.contains("false") {
                            continue;
                        }
                        let drawn: Vec<Vec<u32>> = class
                            .iter()
                            .map(|mark| {
                                let layouts = children(
                                    &font,
                                    &format!(
                                        "<mover{attribute}>{base}<mo{stretchy}>{mark}</mo></mover>"
                                    ),
                                );
                                glyphs(&layouts[1])
                            })
                            .collect();
                        assert!(
                            drawn.windows(2).all(|pair| pair[0] == pair[1]),
                            "{name}: {class:?} in <mover{attribute}> with <mo{stretchy}> over {base}: {drawn:?}"
                        );
                    }
                }
            }
        }
    }
}

/// `\bar` is a macron, a diacritic: by default it is not stretched into an overline, which is
/// what U+203E OVERLINE and U+0305 are for. Asked to stretch, a macron is a line. The spacing
/// macron U+00AF is the exception: it stretches by default, as texmath (pandoc) writes
/// `\overline` with it, and is a macron only with `stretchy="false"`, as MathJax and math-core
/// write `\bar`.
#[test]
fn a_macron_is_a_diacritic_unless_stretched() {
    for (name, font) in fonts() {
        for base in bases().into_iter().skip(1) {
            for attribute in ACCENT_ATTRIBUTES {
                for (macron, default) in [
                    ("\u{AF}", r#" stretchy="false""#),
                    ("\u{2C9}", ""),
                    ("\u{304}", ""),
                ] {
                    let plain = children(
                        &font,
                        &format!("<mover{attribute}>{base}<mo{default}>{macron}</mo></mover>"),
                    );
                    assert!(
                        !is_rule(&plain[1]) && plain[1].ink_width < plain[0].size.width,
                        "{name}: {macron:?} in <mover{attribute}> over {base} is drawn as an overline"
                    );
                    let stretched = children(
                        &font,
                        &format!(
                            r#"<mover{attribute}>{base}<mo stretchy="true">{macron}</mo></mover>"#
                        ),
                    );
                    assert!(
                        is_rule(&stretched[1])
                            && (stretched[1].ink_width - stretched[0].size.width).abs() <= 1.0,
                        "{name}: a stretchy {macron:?} in <mover{attribute}> over {base} is not an overline"
                    );
                }
            }
        }
    }
}

/// texmath (pandoc) writes `\overline` as a spacing macron with no `stretchy`: an overline.
#[test]
fn a_bare_spacing_macron_is_an_overline() {
    for (name, font) in fonts() {
        for base in bases() {
            for attribute in ACCENT_ATTRIBUTES {
                let layouts = children(
                    &font,
                    &format!("<mover{attribute}>{base}<mo>\u{AF}</mo></mover>"),
                );
                assert!(
                    is_rule(&layouts[1])
                        && (layouts[1].ink_width - layouts[0].size.width).abs() <= 1.0,
                    "{name}: U+00AF in <mover{attribute}> over {base} is not an overline"
                );
            }
        }
    }
}

/// Two, three or four dots above, written as repeated U+02D9 or U+0307 (LaTeXML's `\dddot` and
/// `\ddddot`), are the diaeresis and the combining three and four dots above.
#[test]
fn a_run_of_dots_is_one_mark() {
    for (name, font) in fonts() {
        for (dots, mark) in [(2, "\u{308}"), (3, "\u{20DB}"), (4, "\u{20DC}")] {
            if !has_glyph(&font, mark) {
                continue;
            }
            let expected = glyphs(
                &children(
                    &font,
                    &format!(r#"<mover accent="true"><mi>x</mi><mo>{mark}</mo></mover>"#),
                )[1],
            );
            for dot in ["\u{2D9}", "\u{307}"] {
                let run = dot.repeat(dots);
                let drawn = glyphs(
                    &children(
                        &font,
                        &format!(r#"<mover accent="true"><mi>x</mi><mo>{run}</mo></mover>"#),
                    )[1],
                );
                assert_eq!(drawn, expected, "{name}: {dots} × {dot:?} over x");
            }
        }
    }
}

/// The diacritics that math fonts can stretch (hat, tilde, caron, breve, inverted breve, wide
/// bridge) stretch by default, in every encoding.
#[test]
fn diacritics_with_wide_accents_stretch_by_default() {
    for (name, font) in fonts() {
        for mark in [
            "\u{302}", "\u{2C6}", "\u{303}", "\u{2DC}", "\u{30C}", "\u{2C7}", "\u{306}", "\u{2D8}",
            "\u{311}", "\u{20E9}",
        ] {
            if !has_glyph(&font, mark) {
                continue;
            }
            let script = |stretchy: &str| {
                glyphs(
                    &children(
                        &font,
                        &format!(
                            r#"<mover accent="true">{}<mo{stretchy}>{mark}</mo></mover>"#,
                            row("ABCD")
                        ),
                    )[1],
                )
            };
            assert_eq!(
                script(""),
                script(r#" stretchy="true""#),
                "{name}: {mark:?} does not stretch by default"
            );
            assert_ne!(
                script(""),
                script(r#" stretchy="false""#),
                "{name}: {mark:?} is not stretched over ABCD"
            );
        }
    }
}

/// The curved arrows stretch by default over a wide base, in the fonts that have wide variants
/// of them (New Computer Modern; Latin Modern and STIX Two have none).
#[test]
fn curved_arrows_stretch_by_default() {
    let font = Shaper::from_static(NEW_CM, 0).unwrap();
    for mark in ["\u{21B6}", "\u{21B7}"] {
        let script = |stretchy: &str| {
            glyphs(
                &children(
                    &font,
                    &format!(r#"<mover>{}<mo{stretchy}>{mark}</mo></mover>"#, row("ABCD")),
                )[1],
            )
        };
        assert_eq!(
            script(""),
            script(r#" stretchy="true""#),
            "{mark:?} does not stretch by default"
        );
        assert_ne!(
            script(""),
            script(r#" stretchy="false""#),
            "{mark:?} is not stretched over ABCD"
        );
    }
}

/// An accent below that is not a combining mark below (an arrow without one, such as U+21B7) has
/// its ink above its baseline; it goes below the base, not through it.
#[test]
fn an_arrow_accent_below_is_below_the_base() {
    for (name, font) in fonts() {
        for mark in ["\u{21B7}", "\u{21D2}"] {
            if !has_glyph(&font, mark) {
                continue;
            }
            let layouts = children(
                &font,
                &format!(
                    r#"<munder accentunder="true">{}<mo>{mark}</mo></munder>"#,
                    row("xy")
                ),
            );
            let (base, script) = (&layouts[0], &layouts[1]);
            assert!(
                script.location.y >= base.location.y + base.size.height - 0.01,
                "{name}: {mark:?} under xy overlaps the base"
            );
        }
    }
}

/// Lines are rules as wide as their base, accents or not, unless the markup says they do not
/// stretch.
#[test]
fn lines_are_rules_as_wide_as_the_base() {
    for (name, font) in fonts() {
        for base in bases() {
            for attribute in ACCENT_ATTRIBUTES {
                for line in ["\u{203E}", "\u{305}", "\u{2015}"] {
                    for stretchy in ["", r#" stretchy="true""#] {
                        let layouts = children(
                            &font,
                            &format!("<mover{attribute}>{base}<mo{stretchy}>{line}</mo></mover>"),
                        );
                        assert!(
                            is_rule(&layouts[1])
                                && (layouts[1].ink_width - layouts[0].size.width).abs() <= 1.0,
                            "{name}: {line:?} in <mover{attribute}> with <mo{stretchy}> over {base}"
                        );
                    }
                }
            }
        }
    }
}

/// An accent belongs to its base: a stretchy accent takes its width from the base, not from a
/// wider underscript.
#[test]
fn an_accent_is_as_wide_as_its_base_not_its_underscript() {
    for (name, font) in fonts() {
        let base = "<mi>x</mi>";
        let under = row("ABCDEFGH");
        for mark in ["^", "~", "→", "⏞"] {
            let alone = children(
                &font,
                &format!(r#"<mover accent="true">{base}<mo stretchy="true">{mark}</mo></mover>"#),
            );
            let with_under = children(
                &font,
                &format!(
                    r#"<munderover accent="true">{base}{under}<mo stretchy="true">{mark}</mo></munderover>"#
                ),
            );
            assert_eq!(
                glyphs(&alone[1]),
                glyphs(&with_under[2]),
                "{name}: {mark} over x grows with the underscript"
            );
        }
    }
}

/// A script that is neither an accent nor stretched is ordinary material set small over its base,
/// drawn as written: `^` is the caret, `~` the tilde on the axis, `→` the arrow of a relation.
#[test]
fn a_plain_script_is_drawn_as_written() {
    for (name, font) in fonts() {
        for (plain, mark) in [("^", "\u{302}"), ("~", "\u{303}"), ("→", "\u{20D7}")] {
            if !has_glyph(&font, plain) {
                continue;
            }
            let drawn = |text: &str, accent: &str| {
                let layouts = children(
                    &font,
                    &format!(
                        r#"<mover accent="{accent}"><mi>x</mi><mo stretchy="false">{text}</mo></mover>"#
                    ),
                );
                glyphs(&layouts[1])
            };
            assert_ne!(
                drawn(plain, "false"),
                drawn(mark, "false"),
                "{name}: {plain}"
            );
            assert_eq!(
                drawn(plain, "true"),
                drawn(mark, "true"),
                "{name}: {plain} as an accent"
            );
        }
    }
}
