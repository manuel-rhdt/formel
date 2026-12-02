#![cfg(feature = "mathml_parser")]

use formel::host::{Fragment, MathElement, MathFont, NodeLayout, Rect};
use formel::mathmlparser;
use formel::standalone::{MathDocument, StyleOptions};

mod util;
use crate::util::TEST_FONT;

/// Lays out `xml` at a font size equal to the font's units per em, so that px are font units.
fn layout_xml(xml: &str, f: impl FnOnce(&MathDocument, &dyn Fn(usize) -> NodeLayout)) {
    TEST_FONT.with(|font| {
        let doc = mathmlparser::parse(xml.as_bytes()).expect("valid MathML");
        let options = StyleOptions {
            font_size: font.units_per_em() as f32,
            ..Default::default()
        };
        let result = formel::layout(&doc, font, options);
        f(&doc, &|id| result.layouts[&id].clone());
    })
}

#[test]
fn mathml_test() {
    let bytes = include_bytes!("testfiles/simple.xml");
    mathmlparser::parse(&bytes[..]).expect("invalid parse");
}

#[test]
fn all_test_files_lay_out() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/testfiles");
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "xml") {
            continue;
        }
        let xml = std::fs::read_to_string(&path).unwrap();
        layout_xml(&xml, |doc, layout| {
            let root = doc.root().unwrap();
            let root_layout = layout(root);
            assert!(
                root_layout.size.width > 0.0 && root_layout.size.height > 0.0,
                "{:?} has an empty layout",
                path
            );
            // Every node reachable from the root has a layout, except the markers `<none/>` and
            // `<mprescripts/>` of `<mmultiscripts>`, which take no space.
            let mut stack = vec![root];
            while let Some(node) = stack.pop() {
                if !matches!(
                    doc.node(node).element,
                    MathElement::NoneElement | MathElement::Mprescripts
                ) {
                    let _ = layout(node);
                }
                stack.extend(&doc.node(node).children);
            }
        });
    }
}

#[test]
fn no_scale_division_test() {
    layout_xml("<mi>ab</mi>", |doc, layout| {
        let mi = doc.node(doc.root().unwrap()).children[0];
        let mi_layout = layout(mi);
        let glyphs = match &mi_layout.fragments[..] {
            [Fragment::Glyphs { glyphs, .. }] => glyphs.clone(),
            other => panic!("unexpected fragments {:?}", other),
        };
        assert_eq!(glyphs.len(), 2);
        // the second glyph starts after most of the first one
        assert!(glyphs[1].offset.x > mi_layout.size.width / 2.0 * 0.8);
    })
}

#[test]
fn fraction_centering_test() {
    layout_xml("<mfrac><mn>1</mn><mn>2</mn></mfrac>", |doc, layout| {
        let frac = doc.node(doc.root().unwrap()).children[0];
        let frac_layout = layout(frac);
        let rule: Rect = frac_layout
            .fragments
            .iter()
            .find_map(|f| match f {
                Fragment::Rule(rect) => Some(*rect),
                _ => None,
            })
            .expect("fraction bar");

        for &part in &doc.node(frac).children {
            let part_layout = layout(part);
            let left_space = part_layout.location.x - rule.origin.x;
            let right_space = rule.right() - (part_layout.location.x + part_layout.size.width);
            // allow for differences in side bearings
            assert!(
                (left_space - right_space).abs() <= 30.0,
                "(left, right) = {:?}",
                (left_space, right_space)
            );
        }
    })
}

#[test]
fn single_cell_table_has_default_row_strut_and_no_horizontal_padding() {
    layout_xml(
        "<mtable><mtr><mtd><mn>1</mn></mtd></mtr></mtable>",
        |doc, layout| {
            let find = |element| {
                (0..doc.len())
                    .find(|&id| doc.node(id).element == element)
                    .expect("element exists")
            };
            let (cell, number) = (
                layout(find(MathElement::Mtd)),
                layout(find(MathElement::Mn)),
            );
            let em = TEST_FONT.with(|font| font.units_per_em() as f32);
            assert!((cell.size.width - number.size.width).abs() < 1e-2);
            assert!((cell.baseline - 0.84 * em).abs() < 1e-2);
            assert!((cell.size.height - cell.baseline - 0.36 * em).abs() < 1e-2);
        },
    );
}

#[test]
fn table_retains_column_spacing_and_uses_a_strut_per_row() {
    layout_xml(
        "<mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>1</mn></mtd></mtr>\
         <mtr><mtd><mn>1</mn></mtd><mtd><mn>1</mn></mtd></mtr></mtable>",
        |doc, layout| {
            let find_all = |element| {
                (0..doc.len())
                    .filter(|&id| doc.node(id).element == element)
                    .collect::<Vec<_>>()
            };
            let table = layout(find_all(MathElement::Mtable)[0]);
            let rows: Vec<_> = find_all(MathElement::Mtr)
                .into_iter()
                .map(&layout)
                .collect();
            let number = layout(find_all(MathElement::Mn)[0]);
            let em = TEST_FONT.with(|font| font.units_per_em() as f32);
            assert!((table.size.width - 2.0 * number.size.width - 0.8 * em).abs() < 1e-2);
            let first_baseline = rows[0].location.y + rows[0].baseline;
            let second_baseline = rows[1].location.y + rows[1].baseline;
            assert!((second_baseline - first_baseline - 1.2 * em).abs() < 1e-2);
            assert!((table.size.height - 2.4 * em).abs() < 1e-2);
        },
    );
}

#[test]
fn display_style_table_puts_space_between_rows() {
    // 0.4em between the struts of adjacent rows of an alignment, a little more than amsmath's
    // \jot (0.3em); none above the first row or below the last.
    layout_xml(
        "<mtable displaystyle=\"true\"><mtr><mtd><mn>1</mn></mtd></mtr>\
         <mtr><mtd><mn>1</mn></mtd></mtr></mtable>",
        |doc, layout| {
            let find_all = |element| {
                (0..doc.len())
                    .filter(|&id| doc.node(id).element == element)
                    .collect::<Vec<_>>()
            };
            let table = layout(find_all(MathElement::Mtable)[0]);
            let rows: Vec<_> = find_all(MathElement::Mtr)
                .into_iter()
                .map(&layout)
                .collect();
            let em = TEST_FONT.with(|font| font.units_per_em() as f32);
            let first_baseline = rows[0].location.y + rows[0].baseline;
            let second_baseline = rows[1].location.y + rows[1].baseline;
            assert!((second_baseline - first_baseline - 1.6 * em).abs() < 1e-2);
            assert!((table.size.height - 2.8 * em).abs() < 1e-2);
        },
    );
}

#[test]
fn cell_padding_adds_to_the_strut() {
    // The strut is inside the cell, as TeX puts one into every cell, so vertical padding is
    // added to it rather than absorbed by it.
    layout_xml(
        "<mtable><mtr><mtd style=\"padding-top: 0.2em; padding-bottom: 0.1em\">\
         <mn>1</mn></mtd></mtr></mtable>",
        |doc, layout| {
            let row = (0..doc.len())
                .find(|&id| doc.node(id).element == MathElement::Mtr)
                .unwrap();
            let row = layout(row);
            let em = TEST_FONT.with(|font| font.units_per_em() as f32);
            assert!((row.baseline - 1.04 * em).abs() < 1e-2);
            assert!((row.size.height - row.baseline - 0.46 * em).abs() < 1e-2);
        },
    );
}

#[test]
fn table_row_grows_to_fit_tall_content_and_inline_padding() {
    layout_xml(
        "<mtable><mtr><mtd style=\"padding-top: 0.2em\">\
         <mspace width=\"1em\" height=\"0.9em\" depth=\"0.5em\"/>\
         </mtd></mtr></mtable>",
        |doc, layout| {
            let row = (0..doc.len())
                .find(|&id| doc.node(id).element == MathElement::Mtr)
                .unwrap();
            let row = layout(row);
            let em = TEST_FONT.with(|font| font.units_per_em() as f32);
            assert!((row.baseline - 1.1 * em).abs() < 1e-2);
            assert!((row.size.height - row.baseline - 0.5 * em).abs() < 1e-2);
        },
    );
}

/// An inline `math-depth` overrides the automatic one (MathML Core 3.1.2), as Temml uses
/// `math-depth:0` to keep a stretched overscript at the size of the base.
#[test]
fn inline_math_depth_sets_the_script_size() {
    let height_of_y = |style: &str| {
        let xml = format!("<msup><mi>x</mi><mi style=\"{style}\">y</mi></msup>");
        let mut height = 0.0;
        layout_xml(&xml, |doc, layout| {
            let y = (0..doc.len())
                .rev()
                .find(|&id| doc.node(id).element == MathElement::Mi)
                .unwrap();
            height = layout(y).size.height;
        });
        height
    };
    let base = height_of_y("math-depth: 0");
    let script = height_of_y("");
    assert!(script < 0.9 * base, "{script} is smaller than {base}");
    // relative to the inherited depth 0 of `<msup>`
    assert_eq!(height_of_y("math-depth: add(1)"), script);
    assert_eq!(height_of_y("math-depth: 1"), script);
    // invalid: the automatic depth stays
    assert_eq!(height_of_y("math-depth: big"), script);
}

/// An `accent` on the script's operator (MathML 3, as pandoc writes it) makes an accent in the
/// standalone styles too: the accent stays at the size of the base instead of the script size.
#[test]
fn accent_on_the_operator_keeps_the_accent_at_full_size() {
    let accent_height = |xml: &str| {
        let mut height = 0.0;
        layout_xml(xml, |doc, layout| {
            let mo = (0..doc.len())
                .find(|&id| doc.node(id).element == MathElement::Mo)
                .unwrap();
            height = layout(mo).size.height;
        });
        height
    };
    let on_mover = accent_height("<mover accent=\"true\"><mi>x</mi><mo>\u{302}</mo></mover>");
    let on_mo = accent_height("<mover><mi>x</mi><mo accent=\"true\">\u{302}</mo></mover>");
    // (U+0302 is an accent by default: the operator has to say it is not one)
    let neither = accent_height("<mover><mi>x</mi><mo accent=\"false\">\u{302}</mo></mover>");
    assert_eq!(on_mo, on_mover);
    assert!(neither < on_mover, "{neither} is at script size");
}

/// The SVG's `viewBox` covers the ink even where it reaches past the advance width, and keeps the
/// margin on every side.
#[cfg(feature = "svg")]
#[test]
fn view_box_covers_ink_overflow_and_margin() {
    use formel::host::{Point, Size};

    let root = NodeLayout {
        size: Size::new(100.0, 40.0),
        ink_left: -8.0,   // the hook of an integral
        ink_width: 120.0, // and an overhang on the right
        baseline: 30.0,
        ..Default::default()
    };
    let view = formel::svg_renderer::view_box(&root, 5.0);
    assert_eq!(view.origin, Point::new(-13.0, -5.0));
    assert_eq!(view.size, Size::new(130.0, 50.0));

    // a formula whose ink stays inside its advance is only padded
    let inside = NodeLayout {
        size: Size::new(100.0, 40.0),
        ink_left: 2.0,
        ink_width: 60.0,
        ..Default::default()
    };
    let view = formel::svg_renderer::view_box(&inside, 5.0);
    assert_eq!(view.origin, Point::new(-5.0, -5.0));
    assert_eq!(view.size, Size::new(110.0, 50.0));

    // fitted to the box, the overhanging ink is left out of the viewBox (it is drawn through
    // `overflow="visible"` instead)
    use formel::svg_renderer::Fit;
    let view = Fit::Box.view_box(&root, 0.0);
    assert_eq!(view.origin, Point::new(0.0, 0.0));
    assert_eq!(view.size, Size::new(100.0, 40.0));
}

/// An SVG fitted to the formula's box has exactly that box as its viewBox, draws what overhangs
/// it, and is sized in em by the box alone.
#[cfg(feature = "svg")]
#[test]
fn svg_fitted_to_the_box_has_no_margin() {
    use formel::svg_renderer::{self, A11y, Fit, Flags};

    TEST_FONT.with(|font| {
        let upem = font.units_per_em() as f32;
        let doc = mathmlparser::parse("<math><mi>f</mi></math>".as_bytes()).unwrap();
        let typeset = formel::layout(
            &doc,
            font,
            StyleOptions {
                font_size: upem,
                ..Default::default()
            },
        );
        let root = &typeset.layouts[&doc.root().unwrap()];
        // italic f overhangs its box, so fitting to the ink would differ
        assert!(root.ink_left < 0.0 || root.ink_left + root.ink_width > root.size.width);

        let svg = svg_renderer::render_to_string_with(
            &doc,
            &typeset.layouts,
            font,
            upem,
            Flags {
                fit: Fit::Box,
                font_size: Some(upem),
                ..Default::default()
            },
            A11y::NONE,
        );
        let expected = format!("viewBox=\"0 0 {} {}\"", root.size.width, root.size.height);
        assert!(svg.contains(&expected), "{svg}");
        assert!(svg.contains("overflow=\"visible\""), "{svg}");
        let width = format!("width=\"{:.3}em\"", root.size.width / upem);
        assert!(svg.contains(&width), "{svg}");
    })
}

/// `mathcolor` paints its subtree: one group carries the colour, everything outside it keeps the
/// renderer's own paint.
#[cfg(feature = "svg")]
#[test]
fn mathcolor_paints_the_subtree() {
    use formel::svg_renderer::{self, A11y, Flags};

    TEST_FONT.with(|font| {
        let upem = font.units_per_em() as f32;
        let doc = mathmlparser::parse(
            br#"<math><mi>a</mi><mrow mathcolor="#c00"><mi>b</mi><mo>+</mo></mrow><mi>c</mi></math>"#,
        )
        .unwrap();
        let typeset = formel::layout(
            &doc,
            font,
            StyleOptions {
                font_size: upem,
                ..Default::default()
            },
        );
        let svg = svg_renderer::render_to_string_with(
            &doc,
            &typeset.layouts,
            font,
            upem,
            Flags::default(),
            A11y::NONE,
        );
        assert_eq!(
            svg.matches("fill=\"#c00\"").count(),
            1,
            "one group paints the coloured subtree: {svg}"
        );
        assert!(
            svg.matches("fill=\"currentColor\"").count() >= 1,
            "the rest keeps the default paint: {svg}"
        );
    })
}

/// An invalid `mathcolor` is ignored rather than copied into the `fill` attribute.
#[cfg(feature = "svg")]
#[test]
fn mathcolor_must_be_a_colour() {
    use formel::svg_renderer::{self, A11y, Flags};

    TEST_FONT.with(|font| {
        let upem = font.units_per_em() as f32;
        let doc = mathmlparser::parse(
            br#"<math><mi mathcolor="url(https://example.com/x.svg#y)">a</mi></math>"#,
        )
        .unwrap();
        let typeset = formel::layout(
            &doc,
            font,
            StyleOptions {
                font_size: upem,
                ..Default::default()
            },
        );
        let svg = svg_renderer::render_to_string_with(
            &doc,
            &typeset.layouts,
            font,
            upem,
            Flags::default(),
            A11y::NONE,
        );
        assert!(!svg.contains("example.com"), "{svg}");
        assert!(!svg.contains("url("), "{svg}");
    })
}

/// MathML Core (layout of `<mtext>`, shared by `<mi>`, `<mn>` and `<ms>`): only text made of a
/// single glyph has an italic correction. The `n` of `sin` has an entry in the MATH table, but
/// `sin` as a whole must not be treated as slanted.
#[test]
fn only_a_single_glyph_has_an_italic_correction() {
    let width = |xml: &str| {
        let mut width = 0.0;
        layout_xml(xml, |doc, layout| {
            width = layout(doc.root().unwrap()).size.width
        });
        width
    };
    // An empty `<mspace/>` is not slanted, so it receives the italic correction of what precedes
    // it in the row: appending one shows how much correction a token carries.
    let correction = |token: &str| {
        width(&format!("<mrow>{token}<mspace/></mrow>")) - width(&format!("<mrow>{token}</mrow>"))
    };
    // a lone upright `n` has a correction of 7 units in Latin Modern Math
    assert!((correction("<mi mathvariant=\"normal\">n</mi>") - 7.0).abs() < 1e-2);
    // the same letter at the end of a longer text does not
    assert!(correction("<mi>sin</mi>").abs() < 1e-2);
    assert!(correction("<mi mathvariant=\"normal\">in</mi>").abs() < 1e-2);
    assert!(correction("<mtext>sin</mtext>").abs() < 1e-2);
}

/// Fonts draw the spacing forms of accents (`¯`, `˙`, `´`, ...) lower than the combining accents,
/// which are made to sit over a base. TeX uses the combining ones, so an accent over a base is the
/// combining accent whichever form the MathML names.
#[test]
fn spacing_accents_are_drawn_as_combining_accents() {
    let size = |accent: char| {
        // not stretchy, as LaTeX converters write them: only the glyph is compared
        let xml = format!(
            "<mover accent=\"true\"><mi>x</mi><mo stretchy=\"false\">{accent}</mo></mover>"
        );
        let mut size = None;
        layout_xml(&xml, |doc, layout| {
            let layout = layout(doc.root().unwrap());
            size = Some((layout.size.width, layout.size.height));
        });
        size.unwrap()
    };
    for (spacing, combining) in [
        ('`', '\u{300}'),
        ('\u{B4}', '\u{301}'),
        ('\u{AF}', '\u{304}'),
        ('\u{2D8}', '\u{306}'),
        ('\u{2D9}', '\u{307}'),
        ('\u{A8}', '\u{308}'),
        ('\u{2DA}', '\u{30A}'),
        ('\u{2C7}', '\u{30C}'),
    ] {
        assert_eq!(
            size(spacing),
            size(combining),
            "{spacing:?} vs {combining:?}"
        );
    }
}

/// Horizontal lines over or under a base are drawn as the combining line of that side, which math
/// fonts can stretch: U+0305 COMBINING OVERLINE above, U+0332 COMBINING LOW LINE below. math-core
/// writes `\overline` with U+0332, which would otherwise sit below the baseline, through the base.
#[test]
fn lines_over_and_under_a_base_are_the_combining_lines() {
    let layout_of = |element: &str, attribute: &str, line: char, stretchy: bool| {
        let xml = format!(
            "<{element} {attribute}=\"true\"><mrow><mi>A</mi><mi>B</mi></mrow>\
             <mo stretchy=\"{stretchy}\">{line}</mo></{element}>"
        );
        let mut size = None;
        layout_xml(&xml, |doc, layout| {
            let layout = layout(doc.root().unwrap());
            size = Some((layout.size.width, layout.size.height, layout.baseline));
        });
        size.unwrap()
    };
    let over = |line, stretchy| layout_of("mover", "accent", line, stretchy);
    let under = |line, stretchy| layout_of("munder", "accentunder", line, stretchy);
    for line in ['\u{332}', '\u{203E}', '_', '\u{AF}'] {
        assert_eq!(over(line, true), over('\u{305}', true), "{line:?} over");
    }
    for line in ['\u{305}', '\u{203E}', '_', '\u{AF}'] {
        assert_eq!(under(line, true), under('\u{332}', true), "{line:?} under");
    }
    // a non-stretchy macron is `\bar`, the short accent, not an overline
    assert_ne!(over('\u{AF}', false), over('\u{305}', false));
}

/// MathML Core 3.3.1.2: a child of a row is slanted if it is not an embellished operator and has
/// an italic correction. A large operator has a big one (for its scripts), but it must neither
/// push the next child away nor be spared the correction of the letter before it.
#[test]
fn operators_are_never_slanted_in_a_row() {
    let width = |xml: &str| {
        let mut width = 0.0;
        layout_xml(xml, |doc, layout| {
            width = layout(doc.root().unwrap()).size.width
        });
        width
    };
    let integral = r#"<mo lspace="0" rspace="0">&#x222B;</mo>"#;
    let alone = width(integral);
    // the integral sign has an italic correction of 332 units in Latin Modern Math, but nothing
    // after it receives it
    assert!((width(&format!("<mrow>{integral}<mspace/></mrow>")) - alone).abs() < 1e-2);
    let paren = r#"<mo stretchy="false" lspace="0" rspace="0">(</mo>"#;
    assert!(
        (width(&format!("<mrow>{integral}{paren}</mrow>")) - alone - width(paren)).abs() < 1e-2
    );
    // while the italic correction of the `f` before it (90 units) is applied
    let f = width("<mi>f</mi>");
    assert!((width(&format!("<mrow><mi>f</mi>{integral}</mrow>")) - f - alone - 90.0).abs() < 1e-2);
}

/// MathML Core 3.3.2 (and TeX): the numerator and the denominator are centred by their margin
/// boxes, and the bar is as wide as the wider one. Not by their ink: that would shift the narrower
/// part by the difference of the side bearings and the italic overhang of the two.
#[test]
fn fractions_centre_their_parts_by_advance() {
    layout_xml("<mfrac><mi>a</mi><mi>b</mi></mfrac>", |doc, layout| {
        let frac = doc.node(doc.root().unwrap()).children[0];
        let parts = &doc.node(frac).children;
        let (numerator, denominator) = (layout(parts[0]), layout(parts[1]));
        // in Latin Modern Math the italic `a` is 529 units wide and `b` 429
        assert!((numerator.size.width - 529.0).abs() < 1e-2);
        assert!((denominator.size.width - 429.0).abs() < 1e-2);
        // all of it inside the null delimiter space of 120 units on each side
        assert!(
            (numerator.location.x - 120.0).abs() < 1e-2,
            "{:?}",
            numerator.location
        );
        assert!(
            (denominator.location.x - 170.0).abs() < 1e-2,
            "{:?}",
            denominator.location
        );
        let bar = layout(frac)
            .fragments
            .iter()
            .find_map(|f| match f {
                Fragment::Rule(rect) => Some(*rect),
                _ => None,
            })
            .expect("fraction bar");
        assert!(
            (bar.origin.x - 120.0).abs() < 1e-2 && (bar.size.width - 529.0).abs() < 1e-2,
            "{bar:?}"
        );
    })
}

/// In `<munderover>` the limits are centred on the base and shifted by half of the italic
/// correction of the base, the one above to the right and the one below to the left (MathML Core
/// 3.4.2.5, and TeX). The scripts are attached one after the other, and the second must not see
/// the first one's box instead of the base: where a script is is the same as with the other
/// script alone.
#[test]
fn limits_of_munderover_are_placed_as_with_one_script() {
    let offsets = |xml: &str| {
        let mut offsets = vec![];
        layout_xml(xml, |doc, layout| {
            let construct = doc.node(doc.root().unwrap()).children[0];
            let children = &doc.node(construct).children;
            offsets = children
                .iter()
                .map(|&c| layout(c).location.x)
                .collect::<Vec<_>>();
        });
        offsets
    };
    let integral = "<mo>&#x222B;</mo>";
    let [base, sub] = offsets(&format!("<munder>{integral}<mn>0</mn></munder>"))[..] else {
        panic!()
    };
    let [_, sup] = offsets(&format!("<mover>{integral}<mn>1</mn></mover>"))[..] else {
        panic!()
    };
    let both = offsets(&format!(
        "<munderover>{integral}<mn>0</mn><mn>1</mn></munderover>"
    ));
    // the integral sign has a big italic correction, so the two limits are far apart
    assert!(sup - sub > 100.0, "{sub} {sup}");
    assert_eq!(both.len(), 3);
    assert!((both[0] - base).abs() < 1e-2, "{both:?}");
    assert!(
        (both[1] - sub).abs() < 1e-2,
        "{both:?} against the subscript alone at {sub}"
    );
    assert!(
        (both[2] - sup).abs() < 1e-2,
        "{both:?} against the superscript alone at {sup}"
    );
}

/// TeX puts `\nulldelimiterspace` (1.2pt, 0.12em at 10pt) on each side of a fraction, as the
/// fraction is `\left. … \right.` with empty delimiters. The size in font units here is that of
/// the 1000-unit em of the test font.
const NULL_DELIMITER_SPACE: f32 = 120.0;

/// Checks the width of the `<mfrac>` of `xml` (the first child of the root) and where its numerator
/// and denominator are, relative to the fraction.
fn check_null_delimiter_space(xml: &str) {
    layout_xml(xml, |doc, layout| {
        let root = doc.root().unwrap();
        let frac = doc.node(root).children[0];
        assert!(matches!(doc.node(frac).element, MathElement::Mfrac));
        let parts = &doc.node(frac).children;
        let widths: Vec<f32> = parts.iter().map(|&p| layout(p).size.width).collect();
        let bar = widths.iter().cloned().fold(0.0, f32::max);

        let frac_layout = layout(frac);
        assert!(
            (frac_layout.size.width - (bar + 2.0 * NULL_DELIMITER_SPACE)).abs() < 0.5,
            "fraction is {} wide, TeX has the bar ({bar}) plus 2 * {NULL_DELIMITER_SPACE}",
            frac_layout.size.width
        );
        // the numerator and the denominator are centred between the null delimiters
        for (&part, width) in parts.iter().zip(widths) {
            let expected = NULL_DELIMITER_SPACE + (bar - width) / 2.0;
            let x = layout(part).location.x;
            assert!(
                (x - expected).abs() < 0.5,
                "part at x = {x}, expected {expected}"
            );
        }
    });
}

#[test]
fn fraction_has_null_delimiter_space_text() {
    check_null_delimiter_space("<math><mfrac><mi>a</mi><mi>bcd</mi></mfrac></math>");
}

#[test]
fn fraction_has_null_delimiter_space_display() {
    check_null_delimiter_space(
        r#"<math display="block"><mfrac><mi>abc</mi><mi>d</mi></mfrac></math>"#,
    );
}

#[test]
fn fraction_without_bar_has_null_delimiter_space() {
    // \genfrac{}{}{0pt}{}{a}{b} (and \atop) are generalized fractions as well
    check_null_delimiter_space(
        r#"<math><mfrac linethickness="0"><mi>a</mi><mi>bcd</mi></mfrac></math>"#,
    );
}

#[test]
fn fraction_in_a_row_is_spaced_from_its_neighbours() {
    // x\frac{a}{b}: the row is as wide as its children, and the fraction is 2 * 0.12em wider than
    // its bar, so the gap between the `x` and the numerator or denominator is at least 0.12em.
    layout_xml(
        "<math><mrow><mi>x</mi><mfrac><mi>a</mi><mi>b</mi></mfrac><mi>y</mi></mrow></math>",
        |doc, layout| {
            let row = doc.node(doc.root().unwrap()).children[0];
            let kids = &doc.node(row).children;
            let (x, frac, y) = (layout(kids[0]), layout(kids[1]), layout(kids[2]));
            let numerator = doc.node(kids[1]).children[0];
            let denominator = doc.node(kids[1]).children[1];
            let ink_left = frac.location.x
                + layout(numerator)
                    .location
                    .x
                    .min(layout(denominator).location.x);
            let gap_left = ink_left - (x.location.x + x.size.width);
            assert!(
                gap_left >= NULL_DELIMITER_SPACE - 0.5,
                "gap before the fraction: {gap_left}"
            );
            let ink_right = frac.location.x
                + (layout(numerator).location.x + layout(numerator).size.width)
                    .max(layout(denominator).location.x + layout(denominator).size.width);
            let gap_right = y.location.x - ink_right;
            assert!(
                gap_right >= NULL_DELIMITER_SPACE - 0.5,
                "gap after the fraction: {gap_right}"
            );
        },
    );
}

/// The glyph codes of the first glyph run of the root's first `<mi>` child, laid out with New
/// Computer Modern, where `ss03` selects the NewCM-based doublestruck letters.
fn newcm_glyph(xml: &str, features: formel::host::FontFeatures) -> u32 {
    let font = formel::shaper::Shaper::from_slice(
        include_bytes!("testfiles/newcomputermodern-math.otf"),
        0,
    )
    .expect("NewCM has a MATH table");
    let doc = mathmlparser::parse(xml.as_bytes()).expect("valid MathML");
    let options = StyleOptions {
        font_size: font.units_per_em() as f32,
        font_features: features,
        ..Default::default()
    };
    let result = formel::layout(&doc, &font, options);
    result
        .layouts
        .values()
        .flat_map(|layout| layout.fragments.iter())
        .find_map(|fragment| match fragment {
            Fragment::Glyphs { glyphs, .. } => glyphs.first().map(|g| g.glyph),
            _ => None,
        })
        .expect("a glyph run")
}

#[test]
fn font_feature_settings_select_stylistic_sets() {
    let plain = "<math><mi>\u{211D}</mi></math>";
    let inline = "<math><mi style=\"font-feature-settings: 'ss03'\">\u{211D}</mi></math>";
    let inherited = "<math style=\"font-feature-settings: &quot;ss03&quot;\"><mrow><mi>\u{211D}</mi></mrow></math>";
    let reset = "<math style=\"font-feature-settings: 'ss03'\"><mi style=\"font-feature-settings: normal\">\u{211D}</mi></math>";
    let none = formel::host::FontFeatures::default();
    let default_glyph = newcm_glyph(plain, none);
    let ss03_glyph = newcm_glyph(inline, none);
    assert_ne!(default_glyph, ss03_glyph);
    assert_eq!(
        newcm_glyph(inherited, none),
        ss03_glyph,
        "the property is inherited"
    );
    assert_eq!(
        newcm_glyph(reset, none),
        default_glyph,
        "`normal` resets it"
    );
    // the same through the root options
    let mut root = formel::host::FontFeatures::new();
    root.set(*b"ss03", 1);
    assert_eq!(newcm_glyph(plain, root), ss03_glyph);
}

/// The inline SVG is ready for an HTML document: fitted to the formula's box, painted in the text
/// colour, and lowered onto the baseline by the part of the box below it.
#[cfg(feature = "svg")]
#[test]
fn inline_svg_sits_on_the_baseline_in_the_text_colour() {
    use formel::svg_renderer::{self, A11y, Inline};

    TEST_FONT.with(|font| {
        let upem = font.units_per_em() as f32;
        let doc =
            mathmlparser::parse("<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>".as_bytes())
                .unwrap();
        let typeset = formel::layout(
            &doc,
            font,
            StyleOptions {
                font_size: upem,
                ..Default::default()
            },
        );
        let root = &typeset.layouts[&doc.root().unwrap()];
        let render = |inline| {
            svg_renderer::render_inline_to_string(
                &doc,
                &typeset.layouts,
                font,
                upem,
                inline,
                A11y::titled("a over b"),
            )
        };

        let svg = render(Inline::new(upem));
        let open = &svg[..svg.find('>').unwrap()];
        let view_box = format!("viewBox=\"0 0 {} {}\"", root.size.width, root.size.height);
        assert!(open.contains(&view_box), "{open}");
        assert!(open.contains("overflow=\"visible\""), "{open}");
        let depth = (root.size.height - root.baseline) / upem;
        assert!(depth > 0.0);
        let lowered = format!(
            "style=\"vertical-align:-{}em\"",
            (depth * 1000.0).round() / 1000.0
        );
        assert!(open.contains(&lowered), "{open}");
        assert!(svg.contains("fill=\"currentColor\""), "{svg}");
        assert!(!svg.contains("\"black\""), "{svg}");
        assert!(svg.contains("<title>a over b</title>"), "{svg}");
        assert!(open.contains("role=\"math\""), "{open}");

        let block = render(Inline {
            display: true,
            color: "#336699",
            ..Inline::new(upem)
        });
        let open = &block[..block.find('>').unwrap()];
        assert!(open.contains("class=\"formel-display\""), "{open}");
        assert!(!open.contains("style="), "placed by the page: {open}");
        assert!(block.contains("fill=\"#336699\""), "{block}");
    })
}

/// The source MathML follows the picture, hidden from sight and from screen readers.
#[cfg(feature = "svg")]
#[test]
fn inline_svg_keeps_the_source() {
    use formel::svg_renderer::{self, A11y, Inline};

    TEST_FONT.with(|font| {
        let upem = font.units_per_em() as f32;
        let source = "<math><msup><mi>x</mi><mn>2</mn></msup></math>";
        let doc = mathmlparser::parse(source.as_bytes()).unwrap();
        let typeset = formel::layout(
            &doc,
            font,
            StyleOptions {
                font_size: upem,
                ..Default::default()
            },
        );
        let html = svg_renderer::render_inline_to_string(
            &doc,
            &typeset.layouts,
            font,
            upem,
            Inline {
                source: Some(source),
                ..Inline::new(upem)
            },
            A11y::titled("x squared"),
        );
        assert!(html.starts_with("<span class=\"formel\"><svg "), "{html}");
        let hidden = html.split("</svg>").nth(1).unwrap();
        assert!(
            hidden.starts_with("<span class=\"formel-source\" aria-hidden=\"true\" style=\""),
            "{hidden}"
        );
        assert!(hidden.contains("clip-path:inset(50%)"), "{hidden}");
        assert!(
            hidden.ends_with(&format!("\">{source}</span></span>")),
            "{hidden}"
        );
    })
}
