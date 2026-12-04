//! The few pieces the SVG renderer needs to write markup straight into a `String`: numbers with a
//! fixed precision and no trailing zeros, and escaped text. There is no document tree; the renderer
//! knows exactly which elements it writes.

/// Decimals kept for coordinates and lengths. The renderer works in font units (1000 or 2048 to
/// the em), so a thousandth of a unit is far below anything a display or a printer can show.
pub(crate) const COORD: u32 = 3;

/// Decimals kept for scale factors, which are small (a font unit in px) and need more.
pub(crate) const SCALE: u32 = 6;

/// Appends `value` rounded to `decimals` places, without trailing zeros, without `-0` and without
/// an exponent. A value that is not finite is written as `0`, which keeps the markup valid.
pub(crate) fn num(out: &mut String, value: f32, decimals: u32) {
    let factor = 10u64.pow(decimals);
    let scaled = (f64::from(value) * factor as f64).round();
    if !scaled.is_finite() || scaled.abs() >= 9.0e15 {
        out.push('0');
        return;
    }
    let digits = scaled.abs() as u64;
    if scaled < 0.0 && digits != 0 {
        out.push('-');
    }
    push_u64(out, digits / factor);
    let mut fraction = digits % factor;
    if fraction == 0 {
        return;
    }
    // the fraction's digits with leading zeros, minus the zeros at the end
    let mut buffer = [b'0'; 9];
    let width = decimals as usize;
    for slot in buffer[..width].iter_mut().rev() {
        *slot = b'0' + (fraction % 10) as u8;
        fraction /= 10;
    }
    let mut end = width;
    while buffer[end - 1] == b'0' {
        end -= 1;
    }
    out.push('.');
    out.push_str(std::str::from_utf8(&buffer[..end]).expect("ASCII digits"));
}

fn push_u64(out: &mut String, mut value: u64) {
    let mut buffer = [0u8; 20];
    let mut start = buffer.len();
    loop {
        start -= 1;
        buffer[start] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    out.push_str(std::str::from_utf8(&buffer[start..]).expect("ASCII digits"));
}

/// Appends `text` escaped for element content and for a double-quoted attribute value. Characters
/// XML 1.0 does not allow at all (most control characters, U+FFFE and U+FFFF) are left out.
pub(crate) fn escape(out: &mut String, text: &str) {
    let mut plain_from = 0;
    for (i, c) in text.char_indices() {
        let replacement = match c {
            '&' => "&amp;",
            '<' => "&lt;",
            '>' => "&gt;",
            '"' => "&quot;",
            '\'' => "&apos;",
            '\t' | '\n' | '\r' => continue,
            c if c < ' ' || c == '\u{FFFE}' || c == '\u{FFFF}' => "",
            _ => continue,
        };
        out.push_str(&text[plain_from..i]);
        out.push_str(replacement);
        plain_from = i + c.len_utf8();
    }
    out.push_str(&text[plain_from..]);
}

/// Appends ` name="value"` with the value escaped.
pub(crate) fn attr(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    escape(out, value);
    out.push('"');
}

/// Appends ` name="value"` for a number.
pub(crate) fn attr_num(out: &mut String, name: &str, value: f32) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    num(out, value, COORD);
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(value: f32, decimals: u32) -> String {
        let mut out = String::new();
        num(&mut out, value, decimals);
        out
    }

    #[test]
    fn numbers_are_short() {
        assert_eq!(n(0.0, 3), "0");
        assert_eq!(n(-0.0, 3), "0");
        assert_eq!(n(-0.0004, 3), "0");
        assert_eq!(n(12.0, 3), "12");
        assert_eq!(n(827.8, 3), "827.8");
        assert_eq!(n(-1248.5222, 3), "-1248.522");
        assert_eq!(n(0.05, 3), "0.05");
        assert_eq!(n(0.0005, 3), "0.001");
        assert_eq!(n(0.001, 3), "0.001");
        assert_eq!(n(0.7, 6), "0.7");
        assert_eq!(n(0.016, 6), "0.016");
        assert_eq!(n(1.0, 6), "1");
        assert_eq!(n(-0.016, 6), "-0.016");
    }

    #[test]
    fn numbers_that_are_not_finite_stay_valid() {
        assert_eq!(n(f32::NAN, 3), "0");
        assert_eq!(n(f32::INFINITY, 3), "0");
        assert_eq!(n(f32::NEG_INFINITY, 3), "0");
        assert_eq!(n(3.0e38, 3), "0");
    }

    #[test]
    fn escaping() {
        let mut out = String::new();
        escape(&mut out, "a<b & \"c\" > 'd'\u{1}\u{FFFF}ok\té");
        assert_eq!(out, "a&lt;b &amp; &quot;c&quot; &gt; &apos;d&apos;ok\té");
    }
}
