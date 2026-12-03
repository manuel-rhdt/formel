//! The bits of CSS the built-in styling engine reads from inline `style` attributes.

use crate::host::{Edges, FontFeatures, MathComputedStyle, MathStyle};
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

/// The computed value of a CSS `math-depth` declaration; `None` if it is invalid.
pub(super) fn parse_math_depth(value: &str, parent_style: &MathComputedStyle) -> Option<i32> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("auto-add") {
        let compact = parent_style.math_style == MathStyle::Compact;
        return Some(parent_style.math_depth + i32::from(compact));
    }
    let lower = value.to_ascii_lowercase();
    if let Some(argument) = lower
        .strip_prefix("add(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return argument
            .trim()
            .parse::<i32>()
            .ok()
            .map(|n| parent_style.math_depth + n);
    }
    value.parse::<i32>().ok()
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

/// Applies the `padding` shorthand and the `padding-*` longhands of an inline style attribute.
pub(super) fn apply_inline_padding(style: &mut MathComputedStyle, inline: &str, ex_in_em: f32) {
    let length = |value: &str| parse_length(value, style, || ex_in_em);
    let mut padding = style.padding;
    // declarations apply in order, so a later longhand overrides an earlier shorthand
    for declaration in inline.split(';') {
        let Some((name, value)) = declaration.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match name.trim().to_ascii_lowercase().as_str() {
            "padding" => {
                let values: Vec<f32> = value.split_whitespace().filter_map(length).collect();
                padding = match values.as_slice() {
                    [all] => Edges {
                        top: *all,
                        right: *all,
                        bottom: *all,
                        left: *all,
                    },
                    [v, h] => Edges {
                        top: *v,
                        right: *h,
                        bottom: *v,
                        left: *h,
                    },
                    [t, h, b] => Edges {
                        top: *t,
                        right: *h,
                        bottom: *b,
                        left: *h,
                    },
                    [t, r, b, l] => Edges {
                        top: *t,
                        right: *r,
                        bottom: *b,
                        left: *l,
                    },
                    _ => padding,
                };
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
    fn padding_takes_css_lengths_only() {
        let mut style = MathComputedStyle {
            font_size: 18.0,
            ..Default::default()
        };
        apply_inline_padding(
            &mut style,
            "padding: 0 1em; padding-left: thinmathspace",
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
