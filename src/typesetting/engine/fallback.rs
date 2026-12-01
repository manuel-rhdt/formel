//! Best-effort substitutes for characters a font cannot draw, or cannot stretch.
//!
//! Math fonts differ a lot in coverage: Fira Math has no script, fraktur or sans-serif
//! alphabets, and many fonts have either the spacing or the combining form of an accent, but
//! not both. Instead of drawing `.notdef`, we fall back to the closest character the font has,
//! and draw bars the font cannot stretch as rules.

use crate::host::{MathFont, ShapeOptions};
use crate::typesetting::unicode_math::{Family, convert_character_to_family, split_family};

/// Characters that draw the same accent (spacing and combining forms), in order of
/// preference when standing in for `c`. Empty if `c` is not an accent.
fn equivalent_accents(c: char) -> &'static [char] {
    match c {
        '\u{2D9}' | '\u{307}' => &['\u{2D9}', '\u{307}'], // dot above
        '\u{A8}' | '\u{308}' => &['\u{A8}', '\u{308}'],   // diaeresis
        '\u{2C6}' | '\u{302}' | '^' => &['\u{2C6}', '\u{302}', '^'], // circumflex
        '\u{2DC}' | '\u{303}' | '~' => &['\u{2DC}', '\u{303}', '~'], // tilde
        '\u{2C7}' | '\u{30C}' => &['\u{2C7}', '\u{30C}'], // caron
        '\u{2D8}' | '\u{306}' => &['\u{2D8}', '\u{306}'], // breve
        '\u{2DA}' | '\u{30A}' => &['\u{2DA}', '\u{30A}'], // ring above
        '\u{B4}' | '\u{2CA}' | '\u{301}' => &['\u{B4}', '\u{2CA}', '\u{301}'], // acute
        '`' | '\u{2CB}' | '\u{300}' => &['\u{2CB}', '`', '\u{300}'], // grave
        // macron: the short bar
        '\u{AF}' | '\u{2C9}' | '\u{304}' => {
            &['\u{AF}', '\u{2C9}', '\u{304}', '\u{305}', '\u{203E}']
        }
        // overline: the long bar
        '\u{203E}' | '\u{305}' => &['\u{203E}', '\u{305}', '\u{AF}', '\u{304}', '\u{2C9}'],
        '_' | '\u{332}' => &['_', '\u{332}'], // low line
        _ => &[],
    }
}

/// The families to try, in order, when the font lacks the characters of `family`: drop the
/// most unusual property first.
fn family_fallbacks(family: Family) -> &'static [Family] {
    use Family::*;
    match family {
        Normal => &[],
        Italics | Bold | Fraktur | SansSerif | Monospace => &[Normal],
        BoldItalics => &[Italics, Bold, Normal],
        Script => &[Italics, Normal],
        BoldScript => &[Script, BoldItalics, Italics, Normal],
        DoubleStruck => &[Bold, Normal],
        BoldFraktur => &[Fraktur, Bold, Normal],
        SansSerifBold => &[SansSerif, Bold, Normal],
        SansSerifItalics => &[SansSerif, Italics, Normal],
        SansSerifBoldItalics => &[
            SansSerifItalics,
            SansSerifBold,
            SansSerif,
            BoldItalics,
            Italics,
            Normal,
        ],
    }
}

/// The characters to try, in order, in place of `c`.
fn fallbacks(c: char) -> impl Iterator<Item = char> {
    let accents = equivalent_accents(c)
        .iter()
        .copied()
        .filter(move |&e| e != c);
    let (base, family) = split_family(c);
    let letters = family_fallbacks(family)
        .iter()
        .map(move |&f| convert_character_to_family(base, f));
    accents.chain(letters)
}

fn has_glyph<F: MathFont + ?Sized>(font: &F, c: char, options: ShapeOptions) -> bool {
    let glyphs = font.shape(c.encode_utf8(&mut [0; 4]), options);
    !glyphs.is_empty() && glyphs.iter().all(|g| g.glyph_code != 0)
}

/// `text` with each character the font has no glyph for replaced by the first fallback it has.
/// `None` if nothing could be replaced.
pub(crate) fn substitute_missing<F: MathFont + ?Sized>(
    font: &F,
    text: &str,
    options: ShapeOptions,
) -> Option<String> {
    let mut changed = false;
    let substituted = text
        .chars()
        .map(|c| {
            if has_glyph(font, c, options) {
                return c;
            }
            match fallbacks(c).find(|&f| has_glyph(font, f, options)) {
                Some(f) => {
                    changed = true;
                    f
                }
                None => c,
            }
        })
        .collect();
    changed.then_some(substituted)
}

/// Whether `text` is a horizontal bar, which can be drawn as a rule of any width when
/// the font cannot stretch it.
pub(crate) fn is_bar(text: &str) -> bool {
    matches!(
        single_char(text),
        Some(
            '\u{AF}'
                | '\u{2C9}'
                | '\u{304}'
                | '\u{305}'
                | '\u{203E}'
                | '_'
                | '\u{332}'
                | '\u{2015}'
        )
    )
}

/// Whether `text` is an accent by default: a script made of it is an accent when neither the
/// under/over element (`accent`, `accentunder`) nor the operator (`accent`) says otherwise. This
/// is MathML 3's `accent` property of the operator dictionary, curated: its diacritics, arrows and
/// over/under brackets (quotation marks, primes, ordinal indicators and superscript digits, which
/// MathML 3 also marks, are left out, and so are the curved arrows U+21B6 and U+21B7, which
/// are relations over a base rather than accents), and the combining accents of TeX's `\mathaccent` (see
/// `is_tex_top_accent`), of which MathML 3 has only four, and the combining diacritics, lines,
/// arrows and harpoons below and the double overline, which exist only to be accents. MathML
/// Core has no such property.
pub(crate) fn is_default_accent(text: &str) -> bool {
    matches!(
        single_char(text),
        Some(
            '\u{5E}'..='\u{60}'
            | '\u{7E}'
            | '\u{A8}'
            | '\u{AF}'
            | '\u{B4}'
            | '\u{B8}'
            | '\u{2C6}'..='\u{2C7}'
            | '\u{2C9}'..='\u{2CB}'
            | '\u{2CD}'
            | '\u{2D8}'..='\u{2DA}'
            | '\u{2DC}'..='\u{2DD}'
            | '\u{2F7}'
            | '\u{300}'..='\u{30A}'
            | '\u{30C}'
            | '\u{310}'..='\u{312}'
            | '\u{315}'..='\u{317}'
            | '\u{31A}'
            | '\u{323}'..='\u{325}'
            | '\u{32C}'..='\u{333}'
            | '\u{33F}'
            | '\u{34D}'
            | '\u{203E}'
            | '\u{20D0}'..='\u{20D2}'
            | '\u{20D6}'..='\u{20D7}'
            | '\u{20DB}'..='\u{20DC}'
            | '\u{20E1}'
            | '\u{20E7}'
            | '\u{20E9}'
            | '\u{20EC}'..='\u{20EF}'
            | '\u{20F0}'
            | '\u{2190}'
            | '\u{2192}'
            | '\u{2194}'
            | '\u{219A}'..='\u{21A0}'
            | '\u{21A2}'..='\u{21A4}'
            | '\u{21A6}'
            | '\u{21A9}'..='\u{21AE}'
            | '\u{21B9}'
            | '\u{21BC}'..='\u{21BD}'
            | '\u{21C0}'..='\u{21C1}'
            | '\u{21C4}'
            | '\u{21C6}'..='\u{21C7}'
            | '\u{21C9}'
            | '\u{21CB}'..='\u{21D0}'
            | '\u{21D2}'
            | '\u{21D4}'
            | '\u{21DA}'..='\u{21DD}'
            | '\u{21E0}'
            | '\u{21E2}'
            | '\u{21E4}'..='\u{21E6}'
            | '\u{21E8}'
            | '\u{21F0}'
            | '\u{21F4}'
            | '\u{21F6}'..='\u{21FF}'
            | '\u{23B4}'..='\u{23B5}'
            | '\u{23DC}'..='\u{23E1}'
            | '\u{27F5}'..='\u{27FF}'
            | '\u{2900}'..='\u{2907}'
            | '\u{290C}'..='\u{2911}'
            | '\u{2914}'..='\u{2920}'
            | '\u{2933}'
            | '\u{293A}'..='\u{293D}'
            | '\u{2942}'..='\u{2948}'
            | '\u{294A}'..='\u{294B}'
            | '\u{294E}'
            | '\u{2950}'
            | '\u{2952}'..='\u{2953}'
            | '\u{295A}'..='\u{295B}'
            | '\u{295E}'..='\u{295F}'
            | '\u{2962}'
            | '\u{2964}'
            | '\u{2966}'..='\u{296D}'
            | '\u{2970}'..='\u{297D}',
        )
    )
}

fn single_char(text: &str) -> Option<char> {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Some(c),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_falls_back_to_italic_then_normal() {
        let script_l = convert_character_to_family('L', Family::Script);
        let chain: Vec<char> = fallbacks(script_l).collect();
        assert_eq!(
            chain,
            [convert_character_to_family('L', Family::Italics), 'L']
        );
    }

    #[test]
    fn accents_fall_back_to_equivalent_forms() {
        assert_eq!(fallbacks('\u{2D9}').collect::<Vec<_>>(), ['\u{307}']);
        assert_eq!(fallbacks('\u{307}').collect::<Vec<_>>(), ['\u{2D9}']);
        assert_eq!(fallbacks('+').count(), 0);
    }
}
