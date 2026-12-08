//! Absolute values and other vertical bars next to other math, on Latin Modern Math at one em per
//! font unit. Written flat, as in `a+|x|+b`, the first bar of a pair is infix and has space on
//! both sides, the last one is postfix and has none. An `mrow` around the pair makes them prefix and postfix: no space, as in pandoc's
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
    assert!(before > 50.0 && before == after, "{before} {after}");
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

/// The spacing of an operator is applied once, whatever wraps it: MathJax writes every ordinary
/// `|` as `<mrow><mo>|</mo></mrow>`, and an operator under an `msup` or in two nested rows is the
/// same operator.
#[test]
fn wrapping_an_operator_in_an_mrow_does_not_change_its_spacing() {
    let bare = tokens("<math><mi>a</mi><mo>+</mo><mi>b</mi></math>");
    for wrapped in [
        "<math><mi>a</mi><mrow><mo>+</mo></mrow><mi>b</mi></math>",
        "<math><mi>a</mi><mrow><mrow><mo>+</mo></mrow></mrow><mi>b</mi></math>",
    ] {
        let t = tokens(wrapped);
        close(t[2].0, bare[2].0);
    }
    let bare = tokens("<math><mi>a</mi><msup><mo>+</mo><mn>2</mn></msup><mi>b</mi></math>");
    let t =
        tokens("<math><mi>a</mi><msup><mrow><mo>+</mo></mrow><mn>2</mn></msup><mi>b</mi></math>");
    close(t.last().unwrap().0, bare.last().unwrap().0);
}

/// A norm written as pandoc writes `\|x\|`: the same sign twice, both marked `form="postfix"`.
/// TeX has no space inside the bars.
#[test]
fn a_pair_of_parallel_signs_has_no_space_inside() {
    let t = tokens(
        "<math><mrow><mo stretchy=\"false\" form=\"postfix\">\u{2225}</mo><mn>3</mn>\
         <mo stretchy=\"false\" form=\"postfix\">\u{2225}</mo></mrow></math>",
    );
    close(gaps(&t, 1).0, 0.0);
    close(gaps(&t, 1).1, 0.0);
}
