//! What kind of mark a character is when it is drawn over or under a base.
//!
//! The rules for accents, marks and stretching over and under a base are written down in the
//! host guide, `host::guide`, section 4. This module is the table behind them: for each character
//! that is a mark, its kind, its combining forms above and below a base, and whether it
//! stretches by default.
//!
//! The glyph of a script in the role of a mark depends on what the mark is, not on how it is
//! encoded: `~`, U+02DC and U+0303 are one tilde. Three kinds of mark are told apart:
//!
//! - A diacritic marks its base, and is drawn in its combining form.
//! - A line is a rule as wide as the base when it stretches.
//! - A spanning mark (an arrow, a brace, a bracket) is drawn as written, except that an arrow
//!   that is an accent and does not stretch is the vector accent, its combining form, and a
//!   stretched arrow is the combining arrow if the font can stretch that.
//!
//! Whether a mark stretches when the markup does not say comes from here too, not from the
//! operator dictionary: the dictionary lists some encodings of a mark and not others (U+0302 is
//! stretchy there, U+0303 is missing), and which of its entries applies depends on the form of the
//! operator, which means nothing for a script.

/// The kind of a mark: what is drawn for it, and whether it is a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MarkKind {
    Diacritic,
    Line,
    Spanning,
}

/// A character drawn over or under a base, as a mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Mark {
    pub kind: MarkKind,
    /// The form that is drawn over a base: the combining form, which math fonts draw at the
    /// height of an accent, with an attachment point and the variants for stretching.
    pub over: char,
    /// The form that is drawn under a base, if it has one of its own.
    pub under: Option<char>,
    /// Whether the mark stretches when the markup does not say. `None` leaves it to the
    /// operator dictionary.
    pub stretchy: Option<bool>,
}

const fn mark(kind: MarkKind, over: char, under: Option<char>, stretchy: Option<bool>) -> Mark {
    Mark {
        kind,
        over,
        under,
        stretchy,
    }
}

/// The mark that `text` is, if it is a single character that is one.
pub(crate) fn mark_of(text: &str) -> Option<Mark> {
    use MarkKind::*;
    let mut chars = text.trim().chars();
    let c = match (chars.next(), chars.next()) {
        (Some(c), None) => c,
        _ => return None,
    };
    let mark = match c {
        // Diacritics, in their spacing, combining-above and combining-below encodings, which
        // are one mark each: over a base it is drawn in the form above, under it in the form
        // below if it has one. The wide ones of TeX (\widehat, \widetilde, \widecheck) stretch by default,
        // as the operator dictionary has it for their spacing forms; the others do not.
        '`' | '\u{2CB}' | '\u{300}' | '\u{316}' => {
            mark(Diacritic, '\u{300}', Some('\u{316}'), Some(false))
        }
        '\u{B4}' | '\u{2CA}' | '\u{301}' | '\u{317}' => {
            mark(Diacritic, '\u{301}', Some('\u{317}'), Some(false))
        }
        '^' | '\u{2C6}' | '\u{302}' | '\u{32D}' => {
            mark(Diacritic, '\u{302}', Some('\u{32D}'), Some(true))
        }
        '~' | '\u{2DC}' | '\u{303}' | '\u{330}' => {
            mark(Diacritic, '\u{303}', Some('\u{330}'), Some(true))
        }
        // A macron is `\bar`, not an overline (U+203E, U+0305): it does not stretch by default.
        // Asked to stretch, it can only mean a line (see `is_line`).
        '\u{AF}' | '\u{2C9}' | '\u{304}' | '\u{331}' => {
            mark(Diacritic, '\u{304}', Some('\u{331}'), Some(false))
        }
        '\u{2D8}' | '\u{306}' | '\u{32E}' => {
            mark(Diacritic, '\u{306}', Some('\u{32E}'), Some(false))
        }
        '\u{2D9}' | '\u{307}' | '\u{323}' => {
            mark(Diacritic, '\u{307}', Some('\u{323}'), Some(false))
        }
        '\u{A8}' | '\u{308}' | '\u{324}' => {
            mark(Diacritic, '\u{308}', Some('\u{324}'), Some(false))
        }
        '\u{2DA}' | '\u{30A}' | '\u{325}' => {
            mark(Diacritic, '\u{30A}', Some('\u{325}'), Some(false))
        }
        '\u{2C7}' | '\u{30C}' | '\u{32C}' => {
            mark(Diacritic, '\u{30C}', Some('\u{32C}'), Some(true))
        }
        '\u{309}' | '\u{30B}' | '\u{310}' | '\u{311}' | '\u{312}' | '\u{315}' | '\u{31A}'
        | '\u{20DB}' | '\u{20DC}' | '\u{20E7}' | '\u{20E9}' | '\u{20F0}' => {
            mark(Diacritic, c, None, Some(false))
        }
        // Lines.
        '\u{203E}' | '\u{305}' | '_' | '\u{332}' | '\u{2015}' => {
            mark(Line, '\u{305}', Some('\u{332}'), Some(true))
        }
        // Arrows. As an accent that does not stretch, an arrow is the vector accent, its combining
        // form (MathJax writes `\vec` with U+2192). The combining arrows themselves are `\vec`
        // and its kin: they stretch only when asked to.
        '\u{2192}' => mark(Spanning, '\u{20D7}', Some('\u{20EF}'), Some(true)),
        '\u{2190}' => mark(Spanning, '\u{20D6}', Some('\u{20EE}'), Some(true)),
        '\u{2194}' => mark(Spanning, '\u{20E1}', Some('\u{34D}'), Some(true)),
        '\u{21BC}' => mark(Spanning, '\u{20D0}', None, Some(true)),
        '\u{21C0}' => mark(Spanning, '\u{20D1}', None, Some(true)),
        '\u{20D0}' | '\u{20D1}' | '\u{20D6}' | '\u{20D7}' | '\u{20E1}' => {
            mark(Spanning, c, None, Some(false))
        }
        '\u{20EE}' | '\u{20EF}' | '\u{34D}' => mark(Spanning, c, None, Some(false)),
        '\u{2190}'..='\u{21FF}' | '\u{27F0}'..='\u{27FF}' | '\u{2900}'..='\u{297F}' => {
            mark(Spanning, c, None, None)
        }
        // Braces, brackets, parentheses and tortoise shell brackets over and under a base.
        '\u{23B4}' | '\u{23B5}' | '\u{23DC}'..='\u{23E1}' => mark(Spanning, c, None, Some(true)),
        _ => return None,
    };
    Some(mark)
}

/// Whether `text`, stretched or not, is drawn as a line (a rule as wide as the base): a line
/// character, or a macron that the markup stretches.
pub(crate) fn is_line(text: &str, stretchy: bool) -> bool {
    match mark_of(text) {
        Some(Mark {
            kind: MarkKind::Line,
            ..
        }) => true,
        Some(Mark {
            over: '\u{304}', ..
        }) => stretchy,
        _ => false,
    }
}
