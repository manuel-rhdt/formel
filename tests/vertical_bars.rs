//! Absolute values and other vertical bars next to other math, on Latin Modern Math at one em per
//! font unit. The dictionary rows for `|` and `‖` are those of MathML 3 (see
//! `resources/generate_operator_dict.py`): written flat, as in `a+|x|+b`, the first bar of a
//! pair is infix and has thin space (2/18 em) on both sides, the last one is postfix and has
//! none. An `mrow` around the pair makes them prefix and postfix: no space, as in pandoc's
//! output. Explicit `lspace` and `rspace` (as math-core writes them) win over the dictionary.
#![cfg(feature = "mathml_parser")]

use formel::host::MathFont;
use formel::mathmlparser;
use formel::shaper::Shaper;
use formel::standalone::StyleOptions;

const FONT: &[u8] = include_bytes!("testfiles/latinmodern-math.otf");

/// (x, width) of every token, in document order.
fn tokens(xml: &str) -> Vec<(f32, f32)> {
    let font = Shaper::from_static(FONT, 0).expect("a MATH table");
    let document = mathmlparser::parse(xml.as_bytes()).expect("valid MathML");
    let options = StyleOptions {
        font_size: font.units_per_em() as f32,
        ..Default::default()
    };
    let result = formel::layout(&document, &font, options);
    let mut out = vec![];
    let mut stack = vec![(document.root().expect("a root"), 0.0f32)];
    while let Some((node, parent_x)) = stack.pop() {
        let layout = &result.layouts[&node];
        let x = parent_x + layout.location.x;
        let data = document.node(node);
        if data.children.is_empty() {
            out.push((x, layout.size.width));
        }
        for &child in data.children.iter().rev() {
            stack.push((child, x));
        }
    }
    out
}

/// Space before and after token `i`: its gap to the previous and to the next token.
fn gaps(tokens: &[(f32, f32)], i: usize) -> (f32, f32) {
    let before = tokens[i].0 - (tokens[i - 1].0 + tokens[i - 1].1);
    let after = tokens[i + 1].0 - (tokens[i].0 + tokens[i].1);
    (before, after)
}

const THIN: f32 = 1000.0 * 2.0 / 18.0;

fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 0.5, "{a} != {b}");
}

/// The equation of the report: `√(U″(x_a) | U″(x_b) |)`, bars written flat. Upright digits and
/// no italic letters before the bars keep the italic correction out of the numbers.
#[test]
fn flat_bars_have_thin_space_on_the_infix_side_only() {
    let t = tokens("<math><mn>2</mn><mo>)</mo><mo>|</mo><mn>3</mn><mo>)</mo><mo>|</mo></math>");
    // tokens: 2 ) | 3 ) |
    let (before, after) = gaps(&t, 2);
    close(before, THIN);
    close(after, THIN);
    // the last bar is postfix: no space
    let last = t.len() - 1;
    close(t[last].0 - (t[last - 1].0 + t[last - 1].1), 0.0);
}

#[test]
fn bars_in_an_mrow_have_no_space() {
    let t = tokens(
        "<math><mn>2</mn><mo>+</mo><mrow><mo>|</mo><mn>3</mn><mo>|</mo></mrow><mo>+</mo><mn>4</mn></math>",
    );
    // tokens: 2 + | 3 | + 4
    close(gaps(&t, 2).1, 0.0);
    close(gaps(&t, 4).0, 0.0);
    // the plus signs keep their own space, which is the same for both
    let plain = tokens("<math><mn>2</mn><mo>+</mo><mn>3</mn></math>");
    let around_plus_plain = gaps(&plain, 1);
    let around_plus = gaps(&t, 1);
    close(around_plus.0, around_plus_plain.0);
}

#[test]
fn explicit_spacing_wins_over_the_dictionary() {
    let bar = "<mo stretchy=\"false\" lspace=\"0\" rspace=\"0\">|</mo>";
    let t = tokens(&format!(
        "<math><mn>2</mn><mo>)</mo>{bar}<mn>3</mn>{bar}</math>"
    ));
    close(gaps(&t, 2).0, 0.0);
    close(gaps(&t, 2).1, 0.0);
}

/// A flat pair of double bars: the first is infix, for which there is no row, so the postfix row
/// is used (infix, postfix, prefix is the order of fallback): no space either way.
#[test]
fn flat_double_bars_have_no_space() {
    let t = tokens("<math><mn>2</mn><mo>)</mo><mo>\u{2016}</mo><mn>3</mn><mo>\u{2016}</mo></math>");
    close(gaps(&t, 2).0, 0.0);
    close(gaps(&t, 2).1, 0.0);
}
