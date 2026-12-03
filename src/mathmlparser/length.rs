//! MathML length values, as in `lspace`, `mathsize`, `linethickness` or `mspace`'s `width`.

use crate::host::MathComputedStyle;

/// Parses a MathML length such as `"0.5em"`, `"3px"` or `"thinmathspace"` into px.
///
/// Percentages and unitless numbers other than `0` return `None`: what they are relative to
/// depends on the attribute.
pub fn parse_math_length(value: &str, style: &MathComputedStyle) -> Option<f32> {
    let value = value.trim();
    let named = match value {
        "veryverythinmathspace" => 1.0,
        "verythinmathspace" => 2.0,
        "thinmathspace" => 3.0,
        "mediummathspace" => 4.0,
        "thickmathspace" => 5.0,
        "verythickmathspace" => 6.0,
        "veryverythickmathspace" => 7.0,
        "negativeveryverythinmathspace" => -1.0,
        "negativeverythinmathspace" => -2.0,
        "negativethinmathspace" => -3.0,
        "negativemediummathspace" => -4.0,
        "negativethickmathspace" => -5.0,
        "negativeverythickmathspace" => -6.0,
        "negativeveryverythickmathspace" => -7.0,
        _ => return parse_length(value, style),
    };
    Some(named / 18.0 * style.font_size)
}

/// Parses a CSS `<length>` such as `"0.5em"`, `"3px"` or `"0"` into px. Unlike
/// [`parse_math_length`], it has no named spaces.
pub(crate) fn parse_length(value: &str, style: &MathComputedStyle) -> Option<f32> {
    let value = value.trim();
    let em = style.font_size;
    let split = value
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+'))
        .unwrap_or(value.len());
    let (number, unit) = value.split_at(split);
    let number: f32 = number.parse().ok()?;
    let px = match unit.trim() {
        "px" => number,
        "em" => number * em,
        // Without access to the font's x-height, approximate 1ex as 0.5em.
        "ex" => number * em * 0.5,
        "in" => number * 96.0,
        "cm" => number * 96.0 / 2.54,
        "mm" => number * 96.0 / 25.4,
        "pt" => number * 96.0 / 72.0,
        "pc" => number * 16.0,
        "" if number == 0.0 => 0.0,
        _ => return None,
    };
    Some(px)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths() {
        let style = MathComputedStyle {
            font_size: 18.0,
            ..Default::default()
        };
        assert_eq!(parse_math_length("2em", &style), Some(36.0));
        assert_eq!(parse_math_length(" 3px ", &style), Some(3.0));
        assert_eq!(parse_math_length("thinmathspace", &style), Some(3.0));
        assert_eq!(parse_math_length("-1em", &style), Some(-18.0));
        assert_eq!(parse_math_length("0", &style), Some(0.0));
        assert_eq!(parse_math_length("50%", &style), None);
        assert_eq!(parse_math_length("2", &style), None);
    }

    #[test]
    fn css_lengths_have_no_named_spaces() {
        let style = MathComputedStyle::default();
        assert_eq!(parse_length("thinmathspace", &style), None);
        assert_eq!(parse_length("2px", &style), Some(2.0));
    }
}
