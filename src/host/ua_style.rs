//! The MathML user agent styling, for hosts without a CSS engine of their own.
//!
//! [`resolve_ua_styles`] computes, for every MathML element of a tree, the style that the MathML
//! Core user agent stylesheet and the MathML attributes give it: inheritance, the rules that
//! depend on the position in the parent (scripts, fractions, roots, accents), `display`,
//! `displaystyle`, `scriptlevel`, `font-size: math`, `mathsize`, the default table cell padding
//! (see [the guide](super::guide), section 4) and the token text after `mathvariant`. The host
//! adjusts the result through the hooks of [`UaStyleHost`].

use std::cell::OnceCell;

use super::font::MathFont;
use super::geometry::Edges;
use super::structure::{MathStructure, TokenText, script_is_accent, token_text};
use super::style::{MathComputedStyle, MathShift, MathStyle, script_scale_factor};
use super::tree::MathElement;
use crate::mathmlparser::{parse_math_length_with_ex, x_height_em};
use crate::unicode_math::Family;

/// Receives the styles from [`resolve_ua_styles`] and may change them.
///
/// The hooks run at three points because of what depends on what: the font size of an element
/// follows its `math-depth` (`font-size: math`), and the padding of a table cell follows its
/// font size.
pub trait UaStyleHost<N> {
    /// Called when inheritance, the user agent rules and the MathML attributes have set the
    /// math properties of `node`, before `font-size: math`. Changes to `math_depth`,
    /// `math_style`, `math_shift`, `direction` and `font_features` belong here, so that the font
    /// size follows them. `parent` is the computed style of the parent (or the root style).
    fn adjust_math_properties(
        &mut self,
        _node: N,
        _parent: &MathComputedStyle,
        _style: &mut MathComputedStyle,
    ) {
    }

    /// Called when `font-size: math` and then `mathsize` have set `style.font_size`, before the
    /// default table cell padding (which is relative to the font size). A host's own font size
    /// belongs here. `math_size` is the size that `font-size: math` gives, before `mathsize`;
    /// `parent` is the computed style of the parent.
    fn adjust_font_size(
        &mut self,
        _node: N,
        _parent: &MathComputedStyle,
        _math_size: f32,
        _style: &mut MathComputedStyle,
    ) {
    }

    /// Called when the font size and the default table cell padding are set. Changes to
    /// `padding`, `border` and `margin` belong here.
    fn adjust_box_properties(&mut self, _node: N, _style: &mut MathComputedStyle) {}

    /// The computed style of `node`, and for a token element its text after `mathvariant` (see
    /// [`token_text`]). A token whose text needs the font feature `dtls` already has it in
    /// `style.font_features`.
    fn set_style(&mut self, node: N, style: MathComputedStyle, text: Option<String>);
}

/// Computes the user agent style of `root` and every MathML element below it, top-down, and
/// hands each to `host` (see [`UaStyleHost`]).
///
/// `root_style` is the style `root` inherits from, e.g. the font size of the surrounding text
/// and [`MathStyle::Normal`] for a display formula. Nodes that are not MathML elements (see
/// [`MathStructure::element`]) and everything below them are left to the host.
pub fn resolve_ua_styles<S, F>(
    structure: &S,
    root: S::NodeId,
    font: &F,
    root_style: &MathComputedStyle,
    host: &mut impl UaStyleHost<S::NodeId>,
) where
    S: MathStructure + ?Sized,
    F: MathFont + ?Sized,
{
    let mut resolver = Resolver {
        structure,
        font,
        host,
        ex_in_em: OnceCell::new(),
    };
    resolver.resolve(root, None, root_style);
}

/// Where a node sits: its parent and its index among the parent's children, and the same for
/// the parent.
#[derive(Clone, Copy)]
struct Position<N> {
    parent: N,
    index: usize,
    grandparent: Option<(N, usize)>,
}

struct Resolver<'a, S: ?Sized, F: ?Sized, H> {
    structure: &'a S,
    font: &'a F,
    host: &'a mut H,
    ex_in_em: OnceCell<f32>,
}

impl<S, F, H> Resolver<'_, S, F, H>
where
    S: MathStructure + ?Sized,
    F: MathFont + ?Sized,
    H: UaStyleHost<S::NodeId>,
{
    fn ex_in_em(&self) -> f32 {
        *self.ex_in_em.get_or_init(|| x_height_em(self.font))
    }

    fn resolve(
        &mut self,
        node: S::NodeId,
        position: Option<Position<S::NodeId>>,
        parent_style: &MathComputedStyle,
    ) {
        let structure = self.structure;
        let Some(element) = structure.element(node) else {
            return;
        };
        let attribute = |name| structure.attribute(node, name);
        // inherited properties
        let mut style = MathComputedStyle {
            font_size: parent_style.font_size,
            math_depth: parent_style.math_depth,
            math_style: parent_style.math_style,
            math_shift: parent_style.math_shift,
            direction: parent_style.direction,
            font_features: parent_style.font_features,
            ..MathComputedStyle::default()
        };
        if let Some(position) = position {
            self.apply_ua_rules(&mut style, position.parent, position.index, parent_style);
        }

        // presentational attributes
        if element == MathElement::Math {
            match attribute("display").as_deref().map(str::trim) {
                Some("block") => style.math_style = MathStyle::Normal,
                Some("inline") => style.math_style = MathStyle::Compact,
                _ => {}
            }
        }
        // Table content is laid out in inline style (MathML Core: `mtable { math-style:
        // compact }`); a `displaystyle` attribute on the table still wins.
        if element == MathElement::Mtable {
            style.math_style = MathStyle::Compact;
        }
        match attribute("displaystyle").as_deref().map(str::trim) {
            Some("true") => style.math_style = MathStyle::Normal,
            Some("false") => style.math_style = MathStyle::Compact,
            _ => {}
        }
        if let Some(level) = attribute("scriptlevel") {
            let level = level.trim();
            if let Some(delta) = level.strip_prefix('+') {
                style.math_depth += delta.parse::<i32>().unwrap_or(0);
            } else if level.starts_with('-') {
                style.math_depth += level.parse::<i32>().unwrap_or(0);
            } else if let Ok(absolute) = level.parse::<i32>() {
                style.math_depth = absolute;
            }
        }

        self.host
            .adjust_math_properties(node, parent_style, &mut style);

        // font-size: math
        style.font_size *=
            script_scale_factor(self.font, parent_style.math_depth, style.math_depth);
        let math_size = style.font_size;
        if let Some(size) = attribute("mathsize") {
            let size = size.trim();
            if let Some(percent) = size.strip_suffix('%') {
                if let Ok(percent) = percent.trim().parse::<f32>() {
                    style.font_size *= percent / 100.0;
                }
            } else if let Some(px) = parse_math_length_with_ex(size, &style, || self.ex_in_em()) {
                style.font_size = px;
            }
        }
        self.host
            .adjust_font_size(node, parent_style, math_size, &mut style);

        if element == MathElement::Mtd {
            self.apply_cell_padding(&mut style, position);
        }

        self.host.adjust_box_properties(node, &mut style);

        let mut text = None;
        if element.is_token() {
            let variant = attribute("mathvariant")
                .as_deref()
                .and_then(Family::from_mathvariant);
            if let Some(content) = structure.text(node) {
                let TokenText {
                    text: transformed,
                    dotless,
                } = token_text(element, &content, variant);
                // Unicode has a dotless i and j only in italic: in any other family (bold, say)
                // ı and ȷ become the family's i and j with the font's `dtls` turned on for the
                // token, unless its `font-feature-settings` say otherwise
                if dotless && !style.font_features.iter().any(|(tag, _)| tag == *b"dtls") {
                    style.font_features.set(*b"dtls", 1);
                }
                text = Some(transformed);
            }
        }

        self.host.set_style(node, style, text);
        let grandparent = position.map(|p| (p.parent, p.index));
        for (index, child) in structure.children(node).enumerate() {
            let position = Position {
                parent: node,
                index,
                grandparent,
            };
            self.resolve(child, Some(position), &style);
        }
    }

    /// The rules of the MathML Core user agent stylesheet that depend on the parent.
    fn apply_ua_rules(
        &self,
        style: &mut MathComputedStyle,
        parent: S::NodeId,
        index: usize,
        parent_style: &MathComputedStyle,
    ) {
        use MathElement::*;
        let Some(parent_element) = self.structure.element(parent) else {
            return;
        };
        match parent_element {
            Mfrac => {
                // math-depth: auto-add
                if parent_style.math_style == MathStyle::Compact {
                    style.math_depth += 1;
                }
                style.math_style = MathStyle::Compact;
                if index == 1 {
                    style.math_shift = MathShift::Compact;
                }
            }
            Msub | Msup | Msubsup | Mmultiscripts if index > 0 => {
                style.math_depth += 1;
                style.math_style = MathStyle::Compact;
                if self.is_subscript(parent, parent_element, index) {
                    style.math_shift = MathShift::Compact;
                }
            }
            Munder | Mover | Munderover if index > 0 => {
                style.math_style = MathStyle::Compact;
                // Accents are not scripts: they keep the base's math-depth.
                if !script_is_accent(self.structure, parent, index) {
                    style.math_depth += 1;
                }
            }
            Munder | Mover | Munderover => {
                // An accented base is cramped.
                let over = match parent_element {
                    Mover => Some(1),
                    Munderover => Some(2),
                    _ => None,
                };
                if over.is_some_and(|over| script_is_accent(self.structure, parent, over)) {
                    style.math_shift = MathShift::Compact;
                }
            }
            Mroot if index > 0 => {
                style.math_depth += 2;
                style.math_style = MathStyle::Compact;
            }
            Msqrt | Mroot => style.math_shift = MathShift::Compact,
            _ => {}
        }
    }

    fn is_subscript(&self, parent: S::NodeId, parent_element: MathElement, index: usize) -> bool {
        match parent_element {
            MathElement::Msub | MathElement::Msubsup => index == 1,
            MathElement::Mmultiscripts => {
                // Scripts come in (sub, sup) pairs, before and after <mprescripts/>.
                let prescripts = self
                    .structure
                    .children(parent)
                    .position(|c| self.structure.element(c) == Some(MathElement::Mprescripts));
                match prescripts {
                    Some(p) if index > p => (index - p) % 2 == 1,
                    _ => index % 2 == 1,
                }
            }
            _ => false,
        }
    }

    /// Uses [Gecko's table padding defaults]: `0.5ex` vertically and `0.4em` horizontally
    /// per cell side, trimmed at the left and right of the table. Unlike Gecko, and as MathML
    /// Core does, the first and last row keep their vertical padding, so that delimiters
    /// around a table are not too small. A framed table trims it too: the layout engine adds
    /// the frame spacing.
    ///
    /// This deliberately departs from LaTeX's environment-specific struts and gaps. A bare
    /// `<mtable>` does not tell us whether it came from a matrix, `cases`, or an alignment.
    /// Padding gives generic MathML an overridable default. Producers can set cell padding
    /// and add explicit struts to preserve their source environment's spacing.
    ///
    /// [Gecko's table padding defaults]: https://searchfox.org/firefox-main/source/layout/mathml/mathml.css#293
    fn apply_cell_padding(
        &self,
        style: &mut MathComputedStyle,
        position: Option<Position<S::NodeId>>,
    ) {
        let structure = self.structure;
        let half_row_gap = 0.5 * self.ex_in_em() * style.font_size;
        style.padding = Edges {
            top: half_row_gap,
            right: 0.4 * style.font_size,
            bottom: half_row_gap,
            left: 0.4 * style.font_size,
        };
        let Some(Position {
            parent: row,
            index: column,
            grandparent,
        }) = position
        else {
            return;
        };
        if !matches!(
            structure.element(row),
            Some(MathElement::Mtr | MathElement::Mlabeledtr)
        ) {
            return;
        }
        if column == 0 {
            style.padding.left = 0.0;
        }
        if column + 1 == structure.children(row).count() {
            style.padding.right = 0.0;
        }
        if let Some((table, row_index)) = grandparent
            && structure.element(table) == Some(MathElement::Mtable)
            && structure
                .attribute(table, "frame")
                .is_some_and(|frame| matches!(frame.trim(), "solid" | "dashed"))
        {
            if row_index == 0 {
                style.padding.top = 0.0;
            }
            if row_index + 1 == structure.children(table).count() {
                style.padding.bottom = 0.0;
            }
        }
    }
}
