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
fn negative_mspace_margin_moves_the_following_glyph_left() {
    let positions = |space_style: &str| {
        let xml = format!(
            r#"<math display="block"><semantics>
                <mrow><mi>f</mi><mspace style="{space_style}"/><mi>x</mi></mrow>
                <annotation encoding="application/x-tex">f\!x</annotation>
            </semantics></math>"#
        );
        let mut positions = (0.0, 0.0);
        layout_xml(&xml, |doc, layout| {
            let root = doc.root().unwrap();
            let semantics = doc.node(root).children[0];
            let row = doc.node(semantics).children[0];
            let x = doc.node(row).children[2];
            positions = (layout(x).location.x, layout(root).size.width);
        });
        positions
    };
    let (normal_x, normal_width) = positions("");
    let (tight_x, tight_width) = positions("margin-left:-0.16666667em;");
    let expected = TEST_FONT.with(|font| font.units_per_em() as f32 / 6.0);
    assert!((normal_x - tight_x - expected).abs() < 0.001);
    assert!((normal_width - tight_width - expected).abs() < 0.001);
}

#[test]
fn inline_padding_applies_to_the_math_root_and_tokens() {
    let mut unpadded_width = 0.0;
    layout_xml(
        r#"<math><mi mathvariant="normal">A</mi></math>"#,
        |doc, layout| {
            unpadded_width = layout(doc.root().unwrap()).size.width;
        },
    );
    layout_xml(
        r#"<math style="padding-left: 10px"><mi mathvariant="normal" style="padding: 0 4px">A</mi></math>"#,
        |doc, layout| {
            let root = doc.root().unwrap();
            let token = doc.node(root).children[0];
            assert!((layout(token).location.x - 10.0).abs() < 0.001);
            assert!((layout(token).size.width - unpadded_width - 8.0).abs() < 0.001);
            assert!((layout(root).size.width - unpadded_width - 18.0).abs() < 0.001);
        },
    );
}

/// Inline `border` widths count only for sides whose style paints a line, are part of the border
/// box, and are reported on the layout.
#[test]
fn inline_border_widths_inflate_the_border_box() {
    let mut plain = 0.0;
    layout_xml(
        r#"<math><mi mathvariant="normal">A</mi></math>"#,
        |doc, layout| {
            plain = layout(doc.node(doc.root().unwrap()).children[0]).size.width;
        },
    );
    let width_of = |style: &str| {
        let xml = format!(r#"<math><mi mathvariant="normal" style="{style}">A</mi></math>"#);
        let mut result = None;
        layout_xml(&xml, |doc, layout| {
            let token = layout(doc.node(doc.root().unwrap()).children[0]);
            result = Some((token.size.width, token.border));
        });
        result.unwrap()
    };
    // a width alone does not draw a border: the style is `none`
    assert_eq!(width_of("border-width: 4px").0, plain);
    let (w, border) = width_of("border: 2px solid red");
    assert!((w - plain - 4.0).abs() < 1e-3);
    assert_eq!(border.left, 2.0);
    assert_eq!(border.top, 2.0);
    // longhands and shorthands in declaration order; `medium` is 3px
    let (w, border) =
        width_of("border-style: solid; border-left-width: 5px; border-right: medium dashed");
    assert!((w - plain - 8.0).abs() < 1e-3, "{w} {plain}");
    assert_eq!((border.left, border.right, border.top), (5.0, 3.0, 3.0));
    // hidden sides take no room, and invalid declarations are ignored
    let (_, border) =
        width_of("border: 2px solid; border-top-style: none; border-width: 1px bogus");
    assert_eq!((border.top, border.bottom), (0.0, 2.0));
    // a colour with spaces is one token and does not become a width
    let (_, border) = width_of("border: 1px solid rgb(0 0 0 / 50%)");
    assert_eq!(border.left, 1.0);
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

/// The padding (top, right, bottom, left) in em of every `<mtd>`, in document order.
fn cell_paddings(xml: &str) -> Vec<[f32; 4]> {
    use formel::host::MathTree;

    let doc = mathmlparser::parse(xml.as_bytes()).unwrap();
    TEST_FONT.with(|font| {
        let em = font.units_per_em() as f32;
        let options = StyleOptions {
            font_size: em,
            ..Default::default()
        };
        let styled = doc.style(font, options);
        (0..doc.len())
            .filter(|&id| doc.node(id).element == MathElement::Mtd)
            .map(|id| {
                let p = styled.style(id).padding;
                [p.top, p.right, p.bottom, p.left].map(|v| (v / em * 1000.0).round() / 1000.0)
            })
            .collect()
    })
}

#[test]
fn table_spacing_is_only_between_cells() {
    assert_eq!(
        cell_paddings(
            "<mtable><mtr><mtd/><mtd/></mtr><mtr><mtd/><mtd/></mtr><mtr><mtd/><mtd/></mtr></mtable>"
        ),
        [
            [0.0, 0.5, 0.05, 0.0],
            [0.0, 0.0, 0.05, 0.5],
            [0.05, 0.5, 0.05, 0.0],
            [0.05, 0.0, 0.05, 0.5],
            [0.05, 0.5, 0.0, 0.0],
            [0.05, 0.0, 0.0, 0.5],
        ]
    );
}

#[test]
fn rowspacing_and_columnspacing_replace_the_default_gaps() {
    // the last value repeats
    assert_eq!(
        cell_paddings(
            r#"<mtable rowspacing="0.4em" columnspacing="1em 0em">
            <mtr><mtd/><mtd/><mtd/><mtd/></mtr><mtr><mtd/></mtr></mtable>"#
        ),
        [
            [0.0, 0.5, 0.2, 0.0],
            [0.0, 0.0, 0.2, 0.5],
            [0.0, 0.0, 0.2, 0.0],
            [0.0, 0.0, 0.2, 0.0],
            [0.2, 0.0, 0.0, 0.0],
        ]
    );
}

#[test]
fn spanning_and_labeled_cells_are_spaced_by_their_grid_position() {
    assert_eq!(
        cell_paddings(
            r#"<mtable rowspacing="0.2em 0.6em" columnspacing="0.2em 0.6em">
            <mtr><mtd columnspan="2"/><mtd rowspan="2"/></mtr>
            <mlabeledtr><mtd/><mtd/><mtd/></mlabeledtr>
            <mtr><mtd/></mtr></mtable>"#
        ),
        [
            [0.0, 0.3, 0.1, 0.0],
            [0.0, 0.0, 0.3, 0.3],
            // the label
            [0.0, 0.0, 0.0, 0.0],
            [0.1, 0.1, 0.3, 0.0],
            [0.1, 0.0, 0.3, 0.1],
            [0.3, 0.0, 0.0, 0.0],
        ]
    );
}

#[test]
fn table_rows_have_a_strut_and_a_gap() {
    layout_xml(
        "<mtable><mtr><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>1</mn></mtd></mtr></mtable>",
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
            assert!((second_baseline - first_baseline - 1.3 * em).abs() < 1e-2);
            assert!((table.size.height - 2.5 * em).abs() < 1e-2);
        },
    );
}

/// The strut and the padding both wrap the content of a cell.
#[test]
fn alignment_groups_work_with_the_default_strut_and_padding() {
    let row = |lhs: &str| {
        format!(
            "<mtr><mtd><maligngroup groupalign=\"right\"/><mn>{lhs}</mn>\
             <maligngroup groupalign=\"left\"/><mo>=</mo></mtd><mtd/></mtr>"
        )
    };
    let xml = format!("<mtable>{}{}</mtable>", row("1"), row("1000"));
    layout_xml(&xml, |doc, layout| {
        let find_all = |element| {
            (0..doc.len())
                .filter(|&id| doc.node(id).element == element)
                .collect::<Vec<_>>()
        };
        let operators: Vec<_> = find_all(MathElement::Mo).into_iter().map(&layout).collect();
        assert!((operators[0].location.x - operators[1].location.x).abs() < 1e-2);
        let cells: Vec<_> = find_all(MathElement::Mtd)
            .into_iter()
            .map(&layout)
            .collect();
        assert!((cells[0].size.width - cells[2].size.width).abs() < 1e-2);
    });
}

/// The strut of a cell is 0.7 and 0.3 of its line height, which is inherited.
#[test]
fn line_height_sets_the_strut_of_table_cells() {
    // (height of the first row in em, its baseline in em)
    let row = |table: &str, row: &str, cell: &str| {
        let xml = format!(
            "<mtable {table}><mtr {row}><mtd {cell}><mspace width=\"1em\"/></mtd></mtr></mtable>"
        );
        let mut result = (0.0, 0.0);
        layout_xml(&xml, |doc, layout| {
            let row = (0..doc.len())
                .find(|&id| doc.node(id).element == MathElement::Mtr)
                .unwrap();
            let row = layout(row);
            let em = TEST_FONT.with(|font| font.units_per_em() as f32);
            let round = |v: f32| (v / em * 1000.0).round() / 1000.0;
            result = (round(row.size.height), round(row.baseline));
        });
        result
    };
    let style = |value: &str| format!("style=\"line-height: {value}\"");
    assert_eq!(row("", "", ""), (1.2, 0.84));
    assert_eq!(row(&style("normal"), "", ""), (1.2, 0.84));
    assert_eq!(row(&style("1.44"), "", ""), (1.44, 1.008));
    assert_eq!(row("", &style("2em"), ""), (2.0, 1.4));
    assert_eq!(row("", "", &style("150%")), (1.5, 1.05));
    assert_eq!(row(&style("2"), "", &style("0")), (0.0, 0.0));
    // invalid values are ignored
    assert_eq!(row(&style("-1"), "", ""), (1.2, 0.84));
}

#[test]
fn display_style_tables_have_a_wider_row_gap() {
    let table = |attributes: &str| {
        cell_paddings(&format!(
            "<mtable {attributes}><mtr><mtd/></mtr><mtr><mtd/></mtr></mtable>"
        ))
    };
    assert_eq!(
        table(r#"displaystyle="true""#),
        [[0.0, 0.0, 0.175, 0.0], [0.175, 0.0, 0.0, 0.0]]
    );
    assert_eq!(table(r#"displaystyle="false""#), table(""));
    assert_eq!(
        table(r#"displaystyle="true" rowspacing="0.1em""#),
        table("")
    );
}

#[test]
fn inline_cell_padding_adds_to_an_explicit_strut() {
    layout_xml(
        "<mtable><mtr><mtd style=\"padding-top: 0.2em; padding-bottom: 0.1em\">\
         <mspace width=\"0\" height=\"0.84em\" depth=\"0.36em\"/><mn>1</mn></mtd></mtr></mtable>",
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

#[test]
fn ex_lengths_use_the_fonts_x_height() {
    use formel::host::MathTree;
    use formel::shaper::Shaper;

    let font =
        Shaper::from_static(include_bytes!("testfiles/newcomputermodern-math.otf"), 0).unwrap();
    let ex = font
        .x_height()
        .expect("New Computer Modern has an x-height") as f32;
    let em = font.units_per_em() as f32;
    assert!(
        (ex - em / 2.0).abs() > 1.0,
        "font must distinguish ex from the fallback"
    );
    let xml = br#"
        <math>
          <mspace width="2ex"/>
          <mtext style="font-size: 2ex">A</mtext>
          <mtable><mtr><mtd style="padding: 0.5ex 0"> <mi>x</mi> </mtd></mtr></mtable>
        </math>
    "#;
    let doc = mathmlparser::parse(xml.as_slice()).unwrap();
    let options = StyleOptions {
        font_size: em,
        ..Default::default()
    };
    let styled = doc.style(&font, options);
    let find = |element| {
        (0..doc.len())
            .find(|&node| doc.node(node).element == element)
            .unwrap()
    };
    let result = formel::layout(&doc, &font, options);
    assert!((result.layouts[&find(MathElement::Mspace)].size.width - 2.0 * ex).abs() < 0.01);
    assert!((styled.style(find(MathElement::Mtext)).font_size - 2.0 * ex).abs() < 0.01);
    let padding = styled.style(find(MathElement::Mtd)).padding;
    assert!((padding.top - 0.5 * ex).abs() < 0.01);
    assert!((padding.bottom - 0.5 * ex).abs() < 0.01);
}

#[test]
fn inline_font_size_overrides_mathsize_and_script_scaling() {
    use formel::host::MathTree;

    TEST_FONT.with(|font| {
        let document = mathmlparser::parse(
            br#"
          <math><msup><mi>x</mi>
            <mrow mathsize="50%" style="font-size: 80%; FONT-SIZE: 1.25em; font-size: -1px">
              <mtext>A</mtext><mtext style="font-size: 9pt">B</mtext>
              <mtext style="font-size: 20px">C</mtext>
              <mtext style="font-size: 40%">D</mtext>
            </mrow>
          </msup></math>
        "#
            .as_slice(),
        )
        .unwrap();
        let styled = document.style(font, StyleOptions::default());
        let sizes: Vec<_> = (0..document.len())
            .filter(|&node| document.node(node).element == MathElement::Mtext)
            .map(|node| styled.style(node).font_size)
            .collect();
        assert_eq!(sizes, [20.0, 12.0, 20.0, 8.0]);
    });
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
        let doc = mathmlparser::parse(
            br#"<math><mpadded width="0.35em"><mi>f</mi></mpadded></math>"#.as_slice(),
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
        let root = &typeset.layouts[&doc.root().unwrap()];
        // The explicit width keeps the italic f's ink outside the box.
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
        // three decimals, without trailing zeros
        let em = format!("{:.3}", root.size.width / upem);
        let width = format!(
            "width=\"{}em\"",
            em.trim_end_matches('0').trim_end_matches('.')
        );
        assert!(svg.contains(&width), "{svg}");
    })
}

#[test]
fn equation_width_includes_italic_correction_for_identifiers() {
    let width = |xml: &str| {
        let mut width = 0.0;
        layout_xml(xml, |doc, layout| {
            width = layout(doc.root().unwrap()).size.width
        });
        width
    };
    TEST_FONT.with(|font| {
        for text in ["n", "sin"] {
            let glyphs = font.shape(text, Default::default());
            let advance = glyphs.iter().map(|glyph| glyph.advance_width).sum::<i32>();
            let correction = glyphs
                .iter()
                .map(|glyph| glyph.italic_correction)
                .sum::<i32>();
            assert!(correction > 0);
            let identifier = format!(r#"<mi mathvariant="normal">{text}</mi>"#);
            let expected = (advance + correction) as f32;
            assert!((width(&identifier) - expected).abs() < 1e-2);
            assert!(
                (width(&format!("<mrow>{identifier}<mspace/></mrow>")) - expected).abs() < 1e-2
            );
            if text == "sin" {
                assert!((width("<mtext>sin</mtext>") - advance as f32).abs() < 1e-2);
            }
        }
    });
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

/// A large operator reserves its own italic correction for scripts, while the letter before it
/// still contributes its correction to the row width.
#[test]
fn large_operator_italic_correction_is_reserved_for_scripts() {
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
    // The width of a standalone f already includes its trailing correction.
    let f = width("<mi>f</mi>");
    let grouped = width(&format!("<mrow><mi>f</mi>{integral}</mrow>"));
    assert!(
        (grouped - f - alone).abs() < 1e-2,
        "{grouped} != {f} + {alone}"
    );
}

/// A row around an operator is itself an embellished operator, and its parent spaces it once
/// (MathML Core 3.3.1.2).
#[test]
fn wrapping_an_operator_in_rows_does_not_add_spacing() {
    let width = |operator: &str| {
        let mut width = 0.0;
        let xml = format!("<mi>a</mi>{operator}<mi>b</mi>");
        layout_xml(&xml, |doc, layout| {
            width = layout(doc.root().unwrap()).size.width
        });
        width
    };
    let sum = "<munder><mo movablelimits=\"false\">&#x2211;</mo><mi>i</mi></munder>";
    for operator in ["<mo>=</mo>", sum] {
        let plain = width(operator);
        for wrapped in [
            format!("<mrow>{operator}</mrow>"),
            format!("<mrow><mstyle>{operator}</mstyle></mrow>"),
            format!("<mpadded>{operator}</mpadded>"),
        ] {
            let wrapped_width = width(&wrapped);
            assert!(
                (wrapped_width - plain).abs() < 1e-2,
                "{wrapped}: {wrapped_width} != {plain}"
            );
        }
    }
}

/// `<math>` and `<mtd>` are not embellished operators: they space a lone operator themselves.
#[test]
fn math_and_cells_space_a_lone_operator() {
    let width = |xml: &str| {
        let mut width = 0.0;
        layout_xml(xml, |doc, layout| {
            width = layout(doc.root().unwrap()).size.width
        });
        width
    };
    let tight = r#"<mo lspace="0" rspace="0">=</mo>"#;
    for (open, close) in [("", ""), ("<mtable><mtr><mtd>", "</mtd></mtr></mtable>")] {
        let spaced = width(&format!("{open}<mo>=</mo>{close}"));
        let unspaced = width(&format!("{open}{tight}{close}"));
        // a relation has 5/18 em on each side
        assert!(
            (spaced - unspaced - 10000.0 / 18.0).abs() < 1e-1,
            "{open}: {spaced} - {unspaced}"
        );
    }
}

/// Centre on the advance including the trailing italic correction, not the ink.
#[test]
fn fractions_centre_their_parts_with_italic_correction() {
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
            // The 14-unit correction of b shifts its origin left by 7.
            (denominator.location.x - 163.0).abs() < 1e-2,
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
fn check_null_delimiter_space(xml: &str, corrections: [f32; 2]) {
    layout_xml(xml, |doc, layout| {
        let root = doc.root().unwrap();
        let frac = doc.node(root).children[0];
        assert!(matches!(doc.node(frac).element, MathElement::Mfrac));
        let parts = &doc.node(frac).children;
        let widths: Vec<f32> = parts
            .iter()
            .zip(corrections)
            .map(|(&p, correction)| layout(p).size.width + correction)
            .collect();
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
    check_null_delimiter_space(
        "<math><mfrac><mi>a</mi><mi>bcd</mi></mfrac></math>",
        [0.0, 0.0],
    );
}

#[test]
fn fraction_has_null_delimiter_space_display() {
    check_null_delimiter_space(
        r#"<math display="block"><mfrac><mi>abc</mi><mi>d</mi></mfrac></math>"#,
        [0.0, 24.0], // italic d in Latin Modern Math
    );
}

#[test]
fn fraction_without_bar_has_null_delimiter_space() {
    check_null_delimiter_space(
        r#"<math><mfrac linethickness="0"><mi>a</mi><mi>bcd</mi></mfrac></math>"#,
        [0.0, 0.0],
    );
    check_null_delimiter_space(
        r#"<math display="block"><mfrac linethickness="0"><mi>d</mi><mi>abc</mi></mfrac></math>"#,
        [24.0, 0.0],
    );
}

#[test]
fn fraction_bar_includes_the_wider_parts_correction() {
    // Italic d advances 520 units, but its correction of 24 makes it wider than a (529).
    layout_xml("<mfrac><mi>d</mi><mi>a</mi></mfrac>", |doc, layout| {
        let frac = doc.node(doc.root().unwrap()).children[0];
        let bar = layout(frac)
            .fragments
            .iter()
            .find_map(|f| match f {
                Fragment::Rule(rect) => Some(*rect),
                _ => None,
            })
            .expect("fraction bar");
        assert!((bar.size.width - 544.0).abs() < 1e-2, "{bar:?}");
        assert!((layout(frac).size.width - (544.0 + 2.0 * NULL_DELIMITER_SPACE)).abs() < 1e-2);
    });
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

#[cfg(feature = "svg")]
mod svg_writer_tests {
    use super::*;
    use formel::svg_renderer::{self, A11y, Flags};

    fn render(xml: &str, flags: Flags, a11y: A11y<'_>) -> String {
        TEST_FONT.with(|font| {
            let upem = font.units_per_em() as f32;
            let doc = mathmlparser::parse(xml.as_bytes()).unwrap();
            let typeset = formel::layout(
                &doc,
                font,
                StyleOptions {
                    font_size: upem,
                    ..Default::default()
                },
            );
            svg_renderer::render_to_string_with(&doc, &typeset.layouts, font, upem, flags, a11y)
        })
    }

    #[test]
    fn borders_are_painted_per_side() {
        let svg = render(
            r#"<math><mi style="border: 2px solid; border-bottom: 1px dashed blue; border-left-color: red">x</mi></math>"#,
            Flags::default(),
            A11y::NONE,
        );
        // solid top and right in the text colour, a red left side, a dashed blue bottom
        assert_eq!(svg.matches("<polygon").count(), 3, "{svg}");
        assert!(svg.contains(r#"fill="rgb(255, 0, 0)""#), "{svg}");
        assert_eq!(svg.matches("<line").count(), 1, "{svg}");
        assert!(svg.contains(r#"stroke-dasharray="3 2""#), "{svg}");
        let none = render(
            r#"<math><mi style="border-width: 2px">x</mi></math>"#,
            Flags::default(),
            A11y::NONE,
        );
        assert!(!none.contains("<polygon"), "{none}");
    }

    /// The groups come in a fixed order whichever of them there are: backgrounds, ink boxes,
    /// logical boxes, the formula, the text layer. The first three are written after the formula
    /// has been, and put in front of it.
    #[test]
    fn groups_are_in_order() {
        let svg = render(
            r#"<math><mi mathbackground="red">x</mi></math>"#,
            Flags {
                show_ink_bounds: true,
                show_logical_bounds: true,
                ..Default::default()
            },
            A11y::NONE,
        );
        let at = |needle: &str| {
            svg.find(needle)
                .unwrap_or_else(|| panic!("{needle} missing: {svg}"))
        };
        let backgrounds = at(r#"<g stroke="none"><rect"#);
        let ink = at(r##"<g stroke="none" fill="#FFE6E6">"##);
        let logical = at(r##"<g stroke="#FF0000" stroke-width="2" fill="none">"##);
        let formula = at(r#"<g fill="black" stroke="none">"#);
        let text = at(r#"<g fill="transparent""#);
        assert!(
            backgrounds < ink && ink < logical && logical < formula && formula < text,
            "{svg}"
        );
        assert_eq!(svg.matches(r#"fill="rgb(255, 0, 0)""#).count(), 1, "{svg}");
        assert!(svg.ends_with("</g></svg>"), "{svg}");
        // balanced, in the order they were opened
        assert_eq!(
            svg.matches("<g").count(),
            svg.matches("</g>").count(),
            "{svg}"
        );
    }

    #[test]
    fn debug_groups_are_only_written_when_asked_for() {
        let svg = render("<math><mi>x</mi></math>", Flags::default(), A11y::NONE);
        assert!(!svg.contains("FFE6E6") && !svg.contains("FF0000"), "{svg}");
        assert!(
            svg.starts_with(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="#),
            "{svg}"
        );
    }

    /// A title is text from the document: nothing in it may end the element or the attribute.
    #[test]
    fn a_hostile_title_is_escaped() {
        let svg = render(
            "<math><mi>x</mi></math>",
            Flags::default(),
            A11y::titled("</title><script>alert(1)</script> \"q\" 'a' & \u{1}\u{FFFF}"),
        );
        assert!(!svg.contains("<script"), "{svg}");
        assert!(
            svg.contains(
                "<title>&lt;/title&gt;&lt;script&gt;alert(1)&lt;/script&gt; \
                 &quot;q&quot; &apos;a&apos; &amp; </title>"
            ),
            "{svg}"
        );
    }

    #[test]
    fn the_text_layer_is_escaped_and_can_be_left_out() {
        let xml = "<math><mtext>a &lt; b &amp; c</mtext></math>";
        let svg = render(xml, Flags::default(), A11y::NONE);
        assert!(svg.contains(">a &lt; b &amp; c</text>"), "{svg}");
        let svg = render(
            xml,
            Flags {
                text_layer: false,
                ..Default::default()
            },
            A11y::NONE,
        );
        assert!(
            !svg.contains("<text") && !svg.contains("transparent"),
            "{svg}"
        );
    }

    /// Spaces and tabs in the author's `alttext` are collapsed, with or without allocating.
    #[test]
    fn alttext_is_collapsed() {
        for (given, expected) in [("a b", "a b"), ("  a \t b\n", "a b"), ("a  b", "a b")] {
            let svg = render(
                &format!(r#"<math alttext="{given}"><mi>x</mi></math>"#),
                Flags::default(),
                A11y::SPOKEN,
            );
            assert!(svg.contains(&format!("<title>{expected}</title>")), "{svg}");
        }
    }

    const REUSE: Flags = Flags {
        reuse_glyphs: true,
        show_ink_bounds: false,
        show_logical_bounds: false,
        text_layer: true,
        margin: 0.0,
        font_size: None,
        fit: formel::svg_renderer::Fit::Ink,
    };

    fn count(haystack: &str, needle: &str) -> usize {
        haystack.matches(needle).count()
    }

    /// Without the flag there is no `<defs>` and no `<use>`, however much is repeated.
    #[test]
    fn glyphs_are_written_in_place_by_default() {
        let svg = render(
            "<math><mi>x</mi><mo>+</mo><mi>x</mi></math>",
            Flags::default(),
            A11y::NONE,
        );
        assert!(!svg.contains("<defs>") && !svg.contains("<use"), "{svg}");
        assert_eq!(count(&svg, "<path"), 3, "{svg}");
    }

    /// A glyph drawn twice is written once in `<defs>` and used twice; one drawn once stays in
    /// place, so the option never adds an element for a glyph that is not repeated.
    #[test]
    fn repeated_glyphs_are_defined_once() {
        let xml = "<math><mi>x</mi><mo>+</mo><mi>x</mi><mo>+</mo><mi>y</mi></math>";
        let svg = render(xml, REUSE, A11y::NONE);
        assert_eq!(count(&svg, "<defs>"), 1, "{svg}");
        // x and + are each defined once and used twice; y is drawn once, in place
        assert_eq!(count(&svg, "<use"), 4, "{svg}");
        assert_eq!(count(&svg, " id=\""), 2, "{svg}");
        let in_defs = svg.split("</defs>").next().unwrap();
        assert_eq!(count(in_defs, "<path"), 2, "{svg}");
        assert_eq!(count(&svg, "<path"), 2 + 1, "{svg}");
        // the defs come before the drawing, after the title
        assert!(
            svg.find("<defs>").unwrap() < svg.find("<g fill=").unwrap(),
            "{svg}"
        );
        // and the output is smaller than writing x's outline twice
        assert!(svg.len() < render(xml, Flags::default(), A11y::NONE).len());
    }

    /// Every `href` names an `id` of the document, and ids are the same for the same outline
    /// whichever formula it is written in: a page can hold several, and the first one wins.
    #[test]
    fn use_refers_to_a_definition_with_a_stable_id() {
        let ids = |svg: &str| {
            let mut ids: Vec<String> = svg
                .split(" id=\"")
                .skip(1)
                .map(|rest| rest.split('"').next().unwrap().to_owned())
                .collect();
            ids.sort();
            ids
        };
        let svg = render(
            "<math><mi>a</mi><mi>a</mi><mi>b</mi><mi>b</mi></math>",
            REUSE,
            A11y::NONE,
        );
        let defined = ids(&svg);
        assert_eq!(defined.len(), 2, "{svg}");
        for reference in svg.split("href=\"#").skip(1) {
            let id = reference.split('"').next().unwrap();
            assert!(defined.iter().any(|d| d == id), "{id} in {svg}");
        }
        let other = render(
            "<math><mi>b</mi><mi>b</mi><mi>c</mi><mi>c</mi></math>",
            REUSE,
            A11y::NONE,
        );
        let shared: Vec<_> = defined
            .iter()
            .filter(|id| ids(&other).contains(id))
            .collect();
        assert_eq!(shared.len(), 1, "{svg}\n{other}");
    }

    /// A formula that repeats nothing comes out as it does without the option.
    #[test]
    fn nothing_repeated_changes_nothing() {
        let xml = "<math><mi>x</mi><mo>+</mo><mi>y</mi></math>";
        assert_eq!(
            render(xml, REUSE, A11y::NONE),
            render(xml, Flags::default(), A11y::NONE)
        );
    }

    /// Where the glyph goes is the same with and without the definition: each `<use>` carries the
    /// transform that its `<path>` would have had.
    #[test]
    fn uses_carry_the_transform_of_the_path_they_replace() {
        let xml = "<math><mi>x</mi><mo>+</mo><mi>x</mi></math>";
        // the transforms of the elements of a kind, outside `<defs>`
        let transforms = |svg: &str, tag: &str| -> Vec<String> {
            let drawing = svg.split("</defs>").last().unwrap();
            drawing
                .split('<')
                .filter(|element| element.starts_with(tag))
                .filter_map(|element| {
                    let rest = element.split("transform=\"").nth(1)?;
                    Some(rest.split('"').next()?.to_owned())
                })
                .collect()
        };
        let plain = render(xml, Flags::default(), A11y::NONE);
        let reused = render(xml, REUSE, A11y::NONE);
        let mut inline_paths = transforms(&plain, "path");
        let mut after = transforms(&reused, "path");
        after.extend(transforms(&reused, "use"));
        inline_paths.sort();
        after.sort();
        assert_eq!(inline_paths, after);
    }
}
