//! The bits of CSS the built-in styling engine reads from inline `style` attributes.

use crate::host::{Edges, FontFeatures, LineHeight, MAX_MATH_DEPTH, MathComputedStyle, MathStyle};
use crate::mathmlparser::parse_length;

/// The value of `property` in an inline `style` attribute (the last declaration wins).
pub(super) fn inline_style_property<'a>(
    style_attribute: &'a str,
    property: &str,
) -> Option<&'a str> {
    inline_style_values(style_attribute, property).last()
}

/// Every value of `property` in an inline `style` attribute, in order. A caller that ignores
/// invalid values takes the last valid one, as CSS does.
pub(super) fn inline_style_values<'a>(
    style_attribute: &'a str,
    property: &str,
) -> impl Iterator<Item = &'a str> {
    style_attribute
        .split(';')
        .filter_map(|declaration| declaration.split_once(':'))
        .filter(|(name, _)| name.trim().eq_ignore_ascii_case(property))
        .map(|(_, value)| value.trim())
}

/// The computed value of a CSS `font-size` declaration in px; `None` if it is invalid.
/// Percentages, `em` and `ex` use the parent's font metrics; `math` is `math_size`, the size
/// that `font-size: math` gives.
pub(super) fn parse_font_size(
    value: &str,
    parent_style: &MathComputedStyle,
    math_size: f32,
    ex_in_em: f32,
) -> Option<f32> {
    let value = value.to_ascii_lowercase();
    if value == "math" {
        return Some(math_size);
    }
    let size = if let Some(percent) = value.strip_suffix('%') {
        percent.parse::<f32>().ok()? / 100.0 * parent_style.font_size
    } else {
        // CSS dimensions have no whitespace between the number and its unit.
        if value.bytes().any(|b| b.is_ascii_whitespace()) {
            return None;
        }
        parse_length(&value, parent_style, || ex_in_em)?
    };
    (size.is_finite() && size >= 0.0).then_some(size)
}

/// An integer of at most [`MAX_MATH_DEPTH`] in magnitude.
fn in_range(value: &str) -> Option<i32> {
    let n = value.trim().parse::<i32>().ok()?;
    (-MAX_MATH_DEPTH..=MAX_MATH_DEPTH).contains(&n).then_some(n)
}

/// The computed value of a CSS `math-depth` declaration; `None` if it is invalid or out of range.
pub(super) fn parse_math_depth(value: &str, parent_style: &MathComputedStyle) -> Option<i32> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("auto-add") {
        let compact = parent_style.math_style == MathStyle::Compact;
        return Some((parent_style.math_depth + i32::from(compact)).min(MAX_MATH_DEPTH));
    }
    let lower = value.to_ascii_lowercase();
    if let Some(argument) = lower
        .strip_prefix("add(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return in_range(argument).map(|n| parent_style.math_depth + n);
    }
    in_range(value)
}

/// Parses a CSS `font-feature-settings` value such as `"ss03"`, `"ss03" 1, "cv01" 2` or
/// `normal`. Returns `None` if the value is invalid, in which case CSS ignores the declaration.
///
/// Settings beyond [`FontFeatures::CAPACITY`] are dropped.
pub fn parse_font_feature_settings(value: &str) -> Option<FontFeatures> {
    let value = value.trim();
    let mut features = FontFeatures::new();
    if value.eq_ignore_ascii_case("normal") {
        return Some(features);
    }
    for setting in value.split(',') {
        let setting = setting.trim();
        let quote = setting.chars().next().filter(|&c| c == '"' || c == '\'')?;
        let rest = &setting[1..];
        let end = rest.find(quote)?;
        let tag: [u8; 4] = rest[..end].as_bytes().try_into().ok()?;
        if !tag.iter().all(|b| (0x20..=0x7e).contains(b)) {
            return None;
        }
        let number = rest[end + 1..].trim();
        let number = if number.is_empty() || number.eq_ignore_ascii_case("on") {
            1
        } else if number.eq_ignore_ascii_case("off") {
            0
        } else {
            number.parse::<u32>().ok()?
        };
        features.set(tag, number);
    }
    Some(features)
}

/// Applies `line-height`: `normal`, a number, a length or a percentage. Invalid and negative
/// values are ignored.
pub(super) fn apply_inline_line_height(style: &mut MathComputedStyle, inline: &str, ex_in_em: f32) {
    let parse = |value: &str| {
        let value = value.trim().to_ascii_lowercase();
        let valid = |number: &f32| number.is_finite() && *number >= 0.0;
        if value == "normal" {
            Some(LineHeight::Normal)
        } else if let Ok(number) = value.parse::<f32>() {
            Some(number).filter(valid).map(LineHeight::Number)
        } else if let Some(percent) = value.strip_suffix('%') {
            let percent = percent.parse::<f32>().ok().filter(valid)?;
            Some(LineHeight::Length(percent / 100.0 * style.font_size))
        } else {
            parse_length(&value, style, || ex_in_em)
                .filter(valid)
                .map(LineHeight::Length)
        }
    };
    if let Some(line_height) = inline_style_values(inline, "line-height")
        .filter_map(parse)
        .last()
    {
        style.line_height = line_height;
    }
}

/// Applies the `padding` shorthand and the `padding-*` longhands of an inline style attribute.
pub(super) fn apply_inline_padding(style: &mut MathComputedStyle, inline: &str, ex_in_em: f32) {
    let length = |value: &str| {
        parse_length(&value.to_ascii_lowercase(), style, || ex_in_em)
            .filter(|length| length.is_finite() && *length >= 0.0)
    };
    let mut padding = style.padding;
    // declarations apply in order, so a later longhand overrides an earlier shorthand
    for declaration in inline.split(';') {
        let Some((name, value)) = declaration.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match name.trim().to_ascii_lowercase().as_str() {
            "padding" => {
                if let Some(edges) = value
                    .split_whitespace()
                    .map(length)
                    .collect::<Option<Vec<_>>>()
                    .and_then(|values| expand_edges(&values))
                {
                    padding = edges;
                }
            }
            "padding-top" => padding.top = length(value).unwrap_or(padding.top),
            "padding-right" => padding.right = length(value).unwrap_or(padding.right),
            "padding-bottom" => padding.bottom = length(value).unwrap_or(padding.bottom),
            "padding-left" => padding.left = length(value).unwrap_or(padding.left),
            _ => {}
        }
    }
    style.padding = padding;
}

/// Applies inline physical margins. Standalone layout resolves `auto` to zero.
pub(super) fn apply_inline_margin(style: &mut MathComputedStyle, inline: &str, ex_in_em: f32) {
    let length = |value: &str| {
        let value = value.to_ascii_lowercase();
        if value == "auto" {
            return Some(0.0);
        }
        parse_length(&value, style, || ex_in_em).filter(|length| length.is_finite())
    };
    let mut margin = style.margin;
    for (name, value) in inline
        .split(';')
        .filter_map(|declaration| declaration.split_once(':'))
    {
        let value = value.trim();
        match name.trim().to_ascii_lowercase().as_str() {
            "margin" => {
                if let Some(edges) = value
                    .split_whitespace()
                    .map(length)
                    .collect::<Option<Vec<_>>>()
                    .and_then(|values| expand_edges(&values))
                {
                    margin = edges;
                }
            }
            "margin-top" => margin.top = length(value).unwrap_or(margin.top),
            "margin-right" => margin.right = length(value).unwrap_or(margin.right),
            "margin-bottom" => margin.bottom = length(value).unwrap_or(margin.bottom),
            "margin-left" => margin.left = length(value).unwrap_or(margin.left),
            _ => {}
        }
    }
    style.margin = margin;
}

/// What an inline style says about one side of a border: its specified width and whether its
/// style paints a line (`none` and `hidden` do not, and are the initial value).
#[derive(Clone, Copy)]
struct BorderSide {
    width: f32,
    visible: bool,
}

/// `medium`, the initial border width.
const MEDIUM_BORDER: f32 = 3.0;

const ALL_SIDES: &[usize] = &[0, 1, 2, 3];

/// The sides (0 top, 1 right, 2 bottom, 3 left) a physical `border*` property sets, and which
/// part of the border: `""` for the shorthands, else `"width"`, `"style"` or `"color"`.
pub(crate) fn border_property(name: &str) -> Option<(&'static [usize], &'static str)> {
    let rest = name.strip_prefix("border")?;
    if rest.is_empty() {
        return Some((ALL_SIDES, ""));
    }
    let rest = rest.strip_prefix('-')?;
    let part = |part: &str| match part {
        "" => Some(""),
        "-width" => Some("width"),
        "-style" => Some("style"),
        "-color" => Some("color"),
        _ => None,
    };
    match rest {
        "width" | "style" | "color" => Some((ALL_SIDES, part(&format!("-{rest}"))?)),
        _ => [("top", 0), ("right", 1), ("bottom", 2), ("left", 3)]
            .iter()
            .find_map(|&(side, i)| {
                let tail = rest.strip_prefix(side)?;
                let targets: &'static [usize] = &ALL_SIDES[i..=i];
                Some((targets, part(tail)?))
            }),
    }
}

/// Splits a CSS value at whitespace outside parentheses, so that `rgb(0 0 0 / 50%)` is one token.
pub(crate) fn split_value(value: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let (mut depth, mut start) = (0usize, None);
    for (i, c) in value.char_indices() {
        match c {
            '(' => {
                depth += 1;
                start.get_or_insert(i);
            }
            ')' => depth = depth.saturating_sub(1),
            c if c.is_whitespace() && depth == 0 => {
                if let Some(s) = start.take() {
                    tokens.push(&value[s..i]);
                }
            }
            _ => {
                start.get_or_insert(i);
            }
        }
    }
    if let Some(s) = start {
        tokens.push(&value[s..]);
    }
    tokens
}

/// Whether a `<line-style>` keyword paints a line; `None` if `token` is not one.
pub(crate) fn border_line_style(token: &str) -> Option<bool> {
    match token.to_ascii_lowercase().as_str() {
        "none" | "hidden" => Some(false),
        "dotted" | "dashed" | "solid" | "double" | "groove" | "ridge" | "inset" | "outset" => {
            Some(true)
        }
        _ => None,
    }
}

/// Applies the physical `border`, `border-width` and `border-style` properties (shorthands and
/// longhands) of an inline style attribute and sets the used border widths: 0 for a side whose
/// style is `none` or `hidden`, which is the initial style. Colours are not layout, see
/// the SVG renderer for those.
pub(super) fn apply_inline_border(style: &mut MathComputedStyle, inline: &str, ex_in_em: f32) {
    let width = |token: &str| -> Option<f32> {
        match token.to_ascii_lowercase().as_str() {
            "thin" => Some(1.0),
            "medium" => Some(MEDIUM_BORDER),
            "thick" => Some(5.0),
            lower => parse_length(lower, style, || ex_in_em)
                .filter(|length| length.is_finite() && *length >= 0.0),
        }
    };
    let initial = BorderSide {
        width: MEDIUM_BORDER,
        visible: false,
    };
    // top, right, bottom, left
    let mut sides = [initial; 4];
    let mut seen = false;
    for (name, value) in inline
        .split(';')
        .filter_map(|declaration| declaration.split_once(':'))
    {
        let tokens = split_value(value.trim());
        let Some((targets, part)) = border_property(&name.trim().to_ascii_lowercase()) else {
            continue;
        };
        match part {
            // `[<width> || <style> || <color>]`; what is neither width nor style must be the
            // one colour.
            "" => {
                let (mut w, mut s, mut other) = (None, None, 0);
                let mut valid = !tokens.is_empty();
                for token in &tokens {
                    if let (Some(v), None) = (width(token), w) {
                        w = Some(v);
                    } else if let (Some(v), None) = (border_line_style(token), s) {
                        s = Some(v);
                    } else {
                        other += 1;
                        valid &= other == 1;
                    }
                }
                if valid {
                    seen = true;
                    for &i in targets {
                        sides[i] = BorderSide {
                            width: w.unwrap_or(MEDIUM_BORDER),
                            visible: s.unwrap_or(false),
                        };
                    }
                }
            }
            "width" => {
                let widths = tokens.iter().map(|t| width(t)).collect::<Option<Vec<_>>>();
                if let Some(edges) = widths.as_deref().and_then(expand_edges) {
                    seen = true;
                    if targets.len() == 4 {
                        let e = [edges.top, edges.right, edges.bottom, edges.left];
                        for (side, w) in sides.iter_mut().zip(e) {
                            side.width = w;
                        }
                    } else if let [w] = widths.as_deref().unwrap_or(&[]) {
                        sides[targets[0]].width = *w;
                    }
                }
            }
            "style" => {
                let styles = tokens
                    .iter()
                    .map(|t| border_line_style(t))
                    .collect::<Option<Vec<_>>>();
                if let Some(edges) = styles.as_deref().and_then(expand_edges) {
                    seen = true;
                    if targets.len() == 4 {
                        let e = [edges.top, edges.right, edges.bottom, edges.left];
                        for (side, v) in sides.iter_mut().zip(e) {
                            side.visible = v;
                        }
                    } else if let [v] = styles.as_deref().unwrap_or(&[]) {
                        sides[targets[0]].visible = *v;
                    }
                }
            }
            _ => {}
        }
    }
    if seen {
        let used = |side: BorderSide| if side.visible { side.width } else { 0.0 };
        style.border = Edges {
            top: used(sides[0]),
            right: used(sides[1]),
            bottom: used(sides[2]),
            left: used(sides[3]),
        };
    }
}

fn expand_edges<T: Copy>(values: &[T]) -> Option<Edges<T>> {
    let (top, right, bottom, left) = match *values {
        [all] => (all, all, all, all),
        [vertical, horizontal] => (vertical, horizontal, vertical, horizontal),
        [top, horizontal, bottom] => (top, horizontal, bottom, horizontal),
        [top, right, bottom, left] => (top, right, bottom, left),
        _ => return None,
    };
    Some(Edges {
        top,
        right,
        bottom,
        left,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_feature_settings() {
        let parse = |s| parse_font_feature_settings(s).map(|f| f.iter().collect::<Vec<_>>());
        assert_eq!(parse("normal"), Some(vec![]));
        assert_eq!(parse("\"ss03\""), Some(vec![(*b"ss03", 1)]));
        assert_eq!(parse("'ss03' on"), Some(vec![(*b"ss03", 1)]));
        assert_eq!(
            parse("\"ss03\" off, \"cv01\" 2"),
            Some(vec![(*b"ss03", 0), (*b"cv01", 2)])
        );
        // a later setting of the same tag wins
        assert_eq!(parse("\"ss03\" 0, \"ss03\""), Some(vec![(*b"ss03", 1)]));
        assert_eq!(parse("ss03"), None);
        assert_eq!(parse("\"ss3\""), None);
        assert_eq!(parse("\"ss03\" -1"), None);
        assert_eq!(parse(""), None);
    }

    #[test]
    fn margin_shorthand_and_longhands_follow_declaration_order() {
        let mut style = MathComputedStyle {
            font_size: 18.0,
            ..Default::default()
        };
        apply_inline_margin(
            &mut style,
            "margin: 1em auto 2ex -1em; margin: invalid 2px; margin-right: 3px; margin-left: -0.5EM",
            0.5,
        );
        assert_eq!(
            style.margin,
            Edges {
                top: 18.0,
                right: 3.0,
                bottom: 18.0,
                left: -9.0,
            }
        );
    }

    #[test]
    fn padding_takes_css_lengths_only() {
        let mut style = MathComputedStyle {
            font_size: 18.0,
            ..Default::default()
        };
        apply_inline_padding(
            &mut style,
            "padding: 0 1EM; padding: 2px invalid; padding-right: -1em; padding-left: thinmathspace",
            0.5,
        );
        assert_eq!(
            style.padding,
            Edges {
                top: 0.0,
                right: 18.0,
                bottom: 0.0,
                left: 18.0,
            }
        );
    }
}
