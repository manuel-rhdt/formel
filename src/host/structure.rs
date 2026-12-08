//! Helpers for the decisions a host's style system takes from the MathML markup, not from CSS.
//!
//! A few rules of the user agent stylesheet depend on more than a selector can express.
//! The main one is whether an under- or overscript is an accent, which decides its `math-depth`
//! and whether the base is cramped. The engine takes the same decision during layout. A host
//! that writes the rule as a selector (`mover:not([accent="true"]) > :nth-child(2)`) gets a
//! script size that disagrees with the placement whenever the accent comes from the operator.
//! So hosts resolve the accents with [`accents`] (or [`script_is_accent`]) and give the result
//! to their stylesheet. That happens before a [`MathTree`](super::MathTree) exists, so these
//! helpers read the document through the smaller [`MathStructure`].

use std::borrow::Cow;

use super::tree::{MathElement, MathTree, NodeKind};
use crate::typesetting::engine::fallback::is_default_accent;
use crate::unicode_math::{Family, convert_character_to_family};

/// Read access to the markup of the document, without style or fonts.
pub trait MathStructure {
    type NodeId: Copy;

    /// The MathML element of `node`, or `None` for anything else (an HTML element, foreign
    /// content).
    fn element(&self, node: Self::NodeId) -> Option<MathElement>;

    /// The child elements of `node`, in order: the elements that `:nth-child()` counts. Text
    /// and comments are not children.
    fn children(&self, node: Self::NodeId) -> impl Iterator<Item = Self::NodeId>;

    /// The value of the attribute `name` (no namespace) of `node`.
    fn attribute(&self, node: Self::NodeId, name: &str) -> Option<Cow<'_, str>>;

    /// The text content of a token element. Whether it is before or after `text-transform`
    /// makes no difference here.
    fn text(&self, node: Self::NodeId) -> Option<Cow<'_, str>>;
}

/// Every [`MathTree`] is a [`MathStructure`]. A [`NodeKind::Foreign`] node has no element.
impl<T: MathTree + ?Sized> MathStructure for T {
    type NodeId = T::NodeId;

    fn element(&self, node: Self::NodeId) -> Option<MathElement> {
        match self.kind(node) {
            NodeKind::Math(element) => Some(element),
            NodeKind::Foreign => None,
        }
    }

    fn children(&self, node: Self::NodeId) -> impl Iterator<Item = Self::NodeId> {
        MathTree::children(self, node)
    }

    fn attribute(&self, node: Self::NodeId, name: &str) -> Option<Cow<'_, str>> {
        MathTree::attribute(self, node, name)
    }

    fn text(&self, node: Self::NodeId) -> Option<Cow<'_, str>> {
        MathTree::text(self, node)
    }
}

/// The most columns, and the most rows, that a table cell may span. A `columnspan` or `rowspan`
/// beyond is ignored like one that is not a number. A formula is not a general table: without
/// a bound, `columnspan="4294967296"` allocates gigabytes.
pub(crate) const MAX_COLUMN_SPAN: usize = 100;
pub(crate) const MAX_ROW_SPAN: usize = 100;
/// The most grid slots that the spanning cells of one table claim together (a 100 by 100 grid);
/// a cell that would claim more spans one slot. Otherwise cells that all span everything take
/// time and memory quadratic in the size of the table.
pub(crate) const MAX_SPANNED_SLOTS: usize = MAX_COLUMN_SPAN * MAX_ROW_SPAN;

/// Whether the child at `index` of `parent` is an accent: the overscript of `<mover>` or
/// `<munderover>` (`accent`), or the underscript of `<munder>` or `<munderover>`
/// (`accentunder`). `false` for any other child, and for a script that is missing.
///
/// The `accent`/`accentunder` attribute of `parent` decides. Without it, as in MathML 3, the
/// `accent` attribute of the script's core operator decides. Without that, the operator
/// dictionary's default does. MathML Core reads only the attribute of `parent`. formel also
/// reads the other two, because converters rely on them: pandoc writes `<mo accent="true">`, and
/// Temml marks no accent at all.
///
/// An accent keeps the `math-depth` of its parent, while an ordinary script adds 1. The base
/// under an over-accent gets `math-shift: compact`. A host's stylesheet must make the same
/// decision as the layout, so the rule cannot be a plain attribute selector.
pub fn script_is_accent<S: MathStructure + ?Sized>(
    structure: &S,
    parent: S::NodeId,
    index: usize,
) -> bool {
    use MathElement::*;
    let attribute = match (structure.element(parent), index) {
        (Some(Mover), 1) | (Some(Munderover), 2) => "accent",
        (Some(Munder | Munderover), 1) => "accentunder",
        _ => return false,
    };
    let script = structure.children(parent).nth(index);
    accent_decision(structure, parent, attribute, script)
}

/// Which scripts of an under/over element are accents.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Accents {
    /// The underscript of `<munder>` or `<munderover>` is an accent: the effective
    /// `accentunder`.
    pub under: bool,
    /// The overscript of `<mover>` or `<munderover>` is an accent: the effective `accent`.
    pub over: bool,
}

/// The effective `accentunder` and `accent` of `element`, resolved as in [`script_is_accent`].
/// Both are `false` for an element that is not `<munder>`, `<mover>` or `<munderover>`.
///
/// A host computes these once per element, before the cascade, and exposes them to its user
/// agent stylesheet as two flags only that stylesheet can see, e.g. the pseudo-classes
/// `:-host-accent` and `:-host-accentunder`. MathML Core's rules for under- and overscripts
/// then apply unchanged, with the flags in place of `[accent="true" i]` and
/// `[accentunder="true" i]` (see [the guide](super::guide)).
pub fn accents<S: MathStructure + ?Sized>(structure: &S, element: S::NodeId) -> Accents {
    use MathElement::*;
    let (under, over) = match structure.element(element) {
        Some(Munder) => (Some(1), None),
        Some(Mover) => (None, Some(1)),
        Some(Munderover) => (Some(1), Some(2)),
        _ => (None, None),
    };
    let is_accent = |index: Option<usize>| {
        index.is_some_and(|index| script_is_accent(structure, element, index))
    };
    Accents {
        under: is_accent(under),
        over: is_accent(over),
    }
}

/// [`script_is_accent`] for a `script` already found, with the attribute of `parent` that
/// applies to it.
pub(crate) fn accent_decision<S: MathStructure + ?Sized>(
    structure: &S,
    parent: S::NodeId,
    attribute: &str,
    script: Option<S::NodeId>,
) -> bool {
    // Without the script there is nothing to place as an accent, whatever the attribute says
    // (as for the engine, which lays out such an element as invalid markup).
    let Some(script) = script else {
        return false;
    };
    let is_true = |value: &str| value.trim().eq_ignore_ascii_case("true");
    if let Some(value) = structure.attribute(parent, attribute) {
        return is_true(&value);
    }
    let Some(op) = core_operator(structure, script) else {
        return false;
    };
    match structure.attribute(op, "accent") {
        Some(value) => is_true(&value),
        None => is_default_accent(structure.text(op).unwrap_or_default().trim()),
    }
}

/// The `<mo>` at the core of `node` if it is an embellished operator (MathML Core 3.2.4.1).
pub fn core_operator<S: MathStructure + ?Sized>(
    structure: &S,
    node: S::NodeId,
) -> Option<S::NodeId> {
    use MathElement::*;
    match structure.element(node)? {
        Mo => Some(node),
        Msub | Msup | Msubsup | Munder | Mover | Munderover | Mmultiscripts | Mfrac | Semantics => {
            structure
                .children(node)
                .next()
                .and_then(|first| core_operator(structure, first))
        }
        Mrow | Mstyle | Mphantom | Mpadded => {
            let mut candidates = structure
                .children(node)
                .filter(|&child| !is_space_like(structure, child));
            let only = candidates.next()?;
            if candidates.next().is_some() {
                return None;
            }
            core_operator(structure, only)
        }
        _ => None,
    }
}

/// Whether `node` is space-like (MathML Core 3.2.5.1). Space-like elements don't count when
/// deciding whether a row is an embellished operator, or an operator's form.
pub fn is_space_like<S: MathStructure + ?Sized>(structure: &S, node: S::NodeId) -> bool {
    use MathElement::*;
    match structure.element(node) {
        Some(Mtext | Mspace | Maligngroup | Malignmark) => true,
        Some(Mrow | Mstyle | Mphantom | Mpadded) => structure
            .children(node)
            .all(|child| is_space_like(structure, child)),
        _ => false,
    }
}

/// The text of a token element after `text-transform`, as [`MathTree::text`] returns it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenText {
    pub text: String,
    /// The text has a dotless ı or ȷ mapped into a family without dotless letters (bold, script,
    /// ...). The mapping uses the dotted letter of the family, so the host must also turn on the
    /// font feature `dtls` for the token: add `dtls` = 1 to
    /// [`MathComputedStyle::font_features`](super::MathComputedStyle::font_features) unless the
    /// computed `font-feature-settings` of the token already sets `dtls`.
    pub dotless: bool,
}

/// The text of the token element `element` with the raw content `text`, after the
/// `text-transform` that its `mathvariant` maps to.
///
/// `variant` is the family of `mathvariant` ([`Family::from_mathvariant`]), or `None` without
/// one. `None` on an `<mi>` is `text-transform: math-auto`: a single character becomes italic.
/// The function also replaces ASCII stand-ins: `-` becomes a minus sign in `<mo>` and a
/// hyphen elsewhere, and `'` becomes a prime.
pub fn token_text(element: MathElement, text: &str, variant: Option<Family>) -> TokenText {
    // One string: the text is mapped to its family, and the ASCII stand-ins are replaced in place.
    let mut chars = text.chars();
    let mut text = match (element, variant) {
        (MathElement::Mi, None) => match (chars.next(), chars.next()) {
            (Some(c), None) => convert_character_to_family(c, Family::Italics).to_string(),
            _ => text.to_owned(),
        },
        (_, None) => text.to_owned(),
        (_, Some(family)) => text
            .chars()
            .map(|c| convert_character_to_family(c, family))
            .collect(),
    };
    let dotless = variant
        .and_then(|family| crate::typesetting::unicode_math::dotless_in_family(&text, family));
    let dotless = match dotless {
        Some(mapped) => {
            text = mapped;
            true
        }
        None => false,
    };
    if text.contains(['-', '\'']) {
        let is_operator = element == MathElement::Mo;
        text = text
            .chars()
            .map(|c| match c {
                '-' if is_operator => '\u{2212}', // minus sign
                '-' => '\u{2010}',                // hyphen
                '\'' => '\u{2032}',               // prime
                c => c,
            })
            .collect();
    }
    TokenText { text, dotless }
}
