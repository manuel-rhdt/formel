//! Damaged font tables must give output or an error, never a panic: the shaper reads every table
//! through fallible accessors and treats what it cannot read as absent.
#![cfg(all(feature = "mathml_parser", feature = "svg"))]

use formel::host::{CornerPosition, MathConstant, MathFont, ShapeOptions};
use formel::mathmlparser;
use formel::shaper::Shaper;
use formel::standalone::StyleOptions;
use formel::svg_renderer::{self, Flags};

const FONT: &[u8] = include_bytes!("testfiles/latinmodern-math.otf");

const FORMULA: &str = r#"<math display="block">
  <mrow><mi>f</mi><mo>(</mo><mfrac><msup><mi>x</mi><mn>2</mn></msup><msqrt><mi>y</mi><mo>+</mo><mn>1</mn></msqrt></mfrac><mo>)</mo>
  <mo>=</mo><munderover><mo>&#x2211;</mo><mrow><mi>i</mi><mo>=</mo><mn>0</mn></mrow><mi>&#x221E;</mi></munderover>
  <mo>&#x222B;</mo><mover><mi>a</mi><mo>&#x2192;</mo></mover><mo stretchy="true">&#x23DE;</mo>
  <mo>{</mo><mtable><mtr><mtd><mi>a</mi></mtd></mtr><mtr><mtd><mi>b</mi></mtd></mtr></mtable><mo>}</mo></mrow>
</math>"#;

/// Where the table `tag` lives in the font file: (offset of its directory record, data offset, length).
fn table(data: &[u8], tag: &[u8; 4]) -> (usize, usize, usize) {
    let num_tables = u16::from_be_bytes([data[4], data[5]]) as usize;
    for i in 0..num_tables {
        let record = 12 + 16 * i;
        if &data[record..record + 4] == tag {
            let be = |at: usize| u32::from_be_bytes(data[at..at + 4].try_into().unwrap()) as usize;
            return (record, be(record + 8), be(record + 12));
        }
    }
    panic!("font has no {} table", String::from_utf8_lossy(tag));
}

/// A tiny deterministic generator, so that failures reproduce.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u8 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as u8
    }
}

/// Exercises everything the engine asks of a font, plus a complete layout and SVG rendering.
fn exercise(data: Vec<u8>) {
    let Some(font) = Shaper::from_vec(data, 0) else {
        return; // not recognisable as a math font any more: refusing it is fine
    };
    for options in [
        ShapeOptions::default(),
        ShapeOptions {
            script_level: 1,
            ..Default::default()
        },
    ] {
        let glyphs = font.shape("f(x)=∑∫{−}→√", options);
        for glyph in glyphs
            .iter()
            .map(|g| g.glyph_code)
            .chain([0, 1, 40, 100, 3000, 70000])
        {
            font.glyph(glyph, options);
            for horizontal in [false, true] {
                font.is_stretchable(glyph, horizontal);
                for target in [0, 500, 5000, 100_000] {
                    font.stretch(glyph, horizontal, target, options);
                }
            }
            for corner in [
                CornerPosition::TopRight,
                CornerPosition::TopLeft,
                CornerPosition::BottomRight,
                CornerPosition::BottomLeft,
            ] {
                font.math_kerning(glyph, corner, 300);
            }
        }
    }
    font.math_constant(MathConstant::AxisHeight);
    font.math_constant(MathConstant::DisplayOperatorMinHeight);
    font.math_constant(MathConstant::RadicalDegreeBottomRaisePercent);
    let _ = font.take_shape_error();

    let document = mathmlparser::parse(FORMULA.as_bytes()).expect("valid MathML");
    let upem = font.units_per_em().max(1) as f32;
    let typeset = formel::layout(
        &document,
        &font,
        StyleOptions {
            font_size: upem,
            ..Default::default()
        },
    );
    let _ =
        svg_renderer::render_to_string(&document, &typeset.layouts, &font, upem, Flags::default());
}

#[test]
fn the_undamaged_font_works() {
    exercise(FONT.to_vec());
}

#[test]
fn truncated_tables() {
    for tag in [
        b"MATH", b"GSUB", b"GDEF", b"cmap", b"hmtx", b"CFF ", b"head",
    ] {
        let (record, _, length) = table(FONT, tag);
        for new_length in [0, 1, 4, 10, 12, 30, length / 3, length / 2, length - 1] {
            let mut data = FONT.to_vec();
            data[record + 12..record + 16].copy_from_slice(&(new_length as u32).to_be_bytes());
            exercise(data);
        }
    }
}

#[test]
fn garbage_tables() {
    for tag in [b"MATH", b"GSUB", b"GDEF", b"cmap", b"hmtx", b"CFF "] {
        let (_, offset, length) = table(FONT, tag);
        for seed in 0..6u64 {
            let mut random = Lcg(seed + 1);
            let mut data = FONT.to_vec();
            for byte in &mut data[offset..offset + length] {
                *byte = random.next();
            }
            exercise(data);
        }
    }
}

/// Mostly intact tables with a few flipped bytes: offsets and counts that point nowhere or are
/// huge, which is what real corruption looks like.
#[test]
fn corrupted_tables() {
    for tag in [b"MATH", b"GSUB", b"GDEF", b"CFF "] {
        let (_, offset, length) = table(FONT, tag);
        for seed in 0..40u64 {
            let mut random = Lcg(seed * 7919 + 3);
            let mut data = FONT.to_vec();
            for _ in 0..8 {
                // the header and the first records hold the offsets and counts
                let at = offset
                    + (random.next() as usize * 4 + random.next() as usize) % length.min(1200);
                data[at] = random.next();
            }
            exercise(data);
        }
    }
}

/// Attribute values outside their range are ignored, like values that do not parse: they must
/// not allocate gigabytes, overflow or turn sizes into NaN.
mod attribute_ranges {
    use super::*;
    use std::time::{Duration, Instant};

    fn render(mathml: &str) -> String {
        let font = Shaper::from_slice(FONT, 0).unwrap();
        let doc = mathmlparser::parse(mathml.as_bytes()).unwrap();
        let upem = formel::host::MathFont::units_per_em(&font) as f32;
        let options = StyleOptions {
            font_size: upem,
            ..Default::default()
        };
        let typeset = formel::layout(&doc, &font, options);
        let flags = Flags {
            font_size: Some(upem),
            ..Default::default()
        };
        svg_renderer::render_to_string(&doc, &typeset.layouts, &font, upem, flags)
    }

    fn assert_clean(svg: &str) {
        assert!(!svg.contains("NaN") && !svg.contains("inf"), "{svg}");
    }

    #[test]
    fn huge_spans_are_ignored() {
        let table = |cell: &str| {
            format!(
                "<math><mtable><mtr><mtd {cell}><mi>x</mi></mtd><mtd><mi>y</mi></mtd></mtr></mtable></math>"
            )
        };
        let plain = render(&table(""));
        let started = Instant::now();
        for cell in [
            "columnspan=\"4294967296\"",
            "columnspan=\"1001\"",
            "columnspan=\"18446744073709551615\"",
            "rowspan=\"65535\"",
            "rowspan=\"18446744073709551615\" columnspan=\"1001\"",
        ] {
            assert_eq!(render(&table(cell)), plain, "{cell}");
        }
        assert!(started.elapsed() < Duration::from_secs(5));
        // the largest spans are still accepted
        assert_ne!(render(&table("columnspan=\"1000\"")), plain);
    }

    #[test]
    fn spans_that_claim_too_much_are_ignored() {
        // 2000 cells that each span 1000 columns and every row would claim 4 billion slots
        let rows = "<mtr>".to_owned()
            + &"<mtd rowspan=\"0\" columnspan=\"1000\"><mi>x</mi></mtd>".repeat(2000)
            + "</mtr>";
        let table = format!("<math><mtable>{}</mtable></math>", rows.repeat(3));
        let started = Instant::now();
        assert_clean(&render(&table));
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "{:?}",
            started.elapsed()
        );
    }

    #[test]
    fn script_levels_out_of_range_are_ignored() {
        let nested = |level: &str| {
            format!(
                "<math><mstyle scriptlevel=\"{level}\"><msup><mi>x</mi><msup><mi>y</mi><mi>z</mi></msup></msup></mstyle></math>"
            )
        };
        let plain = render(&nested("0"));
        for level in [
            "+2147483647",
            "-2147483648",
            "2147483647",
            "+101",
            "-101",
            "101",
            "99999999999",
        ] {
            let svg = render(&nested(level));
            assert_clean(&svg);
            assert_eq!(svg, plain, "{level}");
        }
        assert_ne!(render(&nested("+2")), plain);
        // math-depth in an inline style, and the depth that scripts add on top of the largest
        for style in [
            "math-depth: 2147483647",
            "math-depth: add(2147483647)",
            "math-depth: add(-99999)",
        ] {
            let svg = render(&format!(
                "<math style=\"{style}\"><msup><mi>x</mi><mi>y</mi></msup></math>"
            ));
            assert_clean(&svg);
        }
        let deep = format!(
            "<math style=\"math-depth: 100\">{}<mi>x</mi>{}</math>",
            "<msup><mi>a</mi>".repeat(40),
            "</msup>".repeat(40)
        );
        assert_clean(&render(&deep));
    }

    #[test]
    fn sizes_are_finite_and_not_negative() {
        let plain = render("<math><mi>x</mi></math>");
        for size in ["NaN%", "inf%", "-50%", "-2em", "-1px"] {
            let svg = render(&format!("<math><mi mathsize=\"{size}\">x</mi></math>"));
            assert_clean(&svg);
            assert_eq!(svg, plain, "{size}");
        }
        // a number with hundreds of digits is not a length
        let digits = "9".repeat(400);
        for attribute in ["lspace", "rspace"] {
            let svg = render(&format!(
                "<math><mo {attribute}=\"{digits}em\">+</mo></math>"
            ));
            assert_clean(&svg);
        }
    }

    /// A flat accent lays its overscript out a second time. Nested, that was 2^depth: 22 levels
    /// took seconds, and the 50 that the parser allows would take years.
    #[test]
    fn nested_accents_lay_out_in_polynomial_time() {
        let n = 48;
        let nested = format!(
            "<math>{}<mi>x</mi>{}</math>",
            "<mover><mo>&#x23DE;</mo>".repeat(n),
            "</mover>".repeat(n)
        );
        let started = Instant::now();
        assert_clean(&render(&nested));
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "{:?}",
            started.elapsed()
        );
    }
}
