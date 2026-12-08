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
use super::structure::{
    MAX_COLUMN_SPAN, MAX_ROW_SPAN, MathStructure, TokenText, script_is_accent, token_text,
};
use super::style::{
    LineHeight, MAX_MATH_DEPTH, MathComputedStyle, MathShift, MathStyle, script_scale_factor,
};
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
    /// `padding`, `border`, `margin` and `line_height` belong here.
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
            line_height: parent_style.line_height,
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
            // MathML Core: `math { line-height: normal }`, whatever the surrounding text has
            style.line_height = LineHeight::Normal;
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
            let in_range = |n: &i32| (-MAX_MATH_DEPTH..=MAX_MATH_DEPTH).contains(n);
            if let Some(delta) = level.strip_prefix('+') {
                let delta = delta.parse().ok().filter(in_range).unwrap_or(0);
                style.math_depth += delta;
            } else if level.starts_with('-') {
                let delta = level.parse().ok().filter(in_range).unwrap_or(0);
                style.math_depth += delta;
            } else if let Some(absolute) = level.parse().ok().filter(in_range) {
                style.math_depth = absolute;
            }
            style.math_depth = style.math_depth.clamp(-MAX_MATH_DEPTH, MAX_MATH_DEPTH);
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
                // `"NaN"` and `"inf"` parse as numbers, and a size can't be negative
                if let Some(percent) = percent
                    .trim()
                    .parse::<f32>()
                    .ok()
                    .filter(|p| p.is_finite() && *p >= 0.0)
                {
                    style.font_size *= percent / 100.0;
                }
            } else if let Some(px) =
                parse_math_length_with_ex(size, &style, || self.ex_in_em()).filter(|px| *px >= 0.0)
            {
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
                    style.math_depth = (style.math_depth + 1).min(MAX_MATH_DEPTH);
                }
                style.math_style = MathStyle::Compact;
                if index == 1 {
                    style.math_shift = MathShift::Compact;
                }
            }
            Msub | Msup | Msubsup | Mmultiscripts if index > 0 => {
                style.math_depth = (style.math_depth + 1).min(MAX_MATH_DEPTH);
                style.math_style = MathStyle::Compact;
                if self.is_subscript(parent, parent_element, index) {
                    style.math_shift = MathShift::Compact;
                }
            }
            Munder | Mover | Munderover if index > 0 => {
                style.math_style = MathStyle::Compact;
                // Accents are not scripts: they keep the base's math-depth.
                if !script_is_accent(self.structure, parent, index) {
                    style.math_depth = (style.math_depth + 1).min(MAX_MATH_DEPTH);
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
                style.math_depth = (style.math_depth + 2).min(MAX_MATH_DEPTH);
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

    /// MathML does not say whether an `<mtable>` is a matrix, `cases` or an alignment, so the
    /// default spacing is much the same for all: `0.1em` between rows, or `0.35em` if the table
    /// has `displaystyle="true"` (whose rows tend to be tall), and `1em` between columns (as in
    /// LaTeX's matrices). Each cell gets half of a gap as padding on either side of the
    /// boundary, and there is nothing around the table. The table's MathML 3 attributes
    /// `rowspacing` and `columnspacing` replace the two gaps. With the strut of a
    /// `normal` [`line-height`](MathComputedStyle::line_height) the baselines of ordinary rows
    /// are `1.3em` apart (`1.55em` in display style).
    fn apply_cell_padding(
        &self,
        style: &mut MathComputedStyle,
        position: Option<Position<S::NodeId>>,
    ) {
        let structure = self.structure;
        let Some(Position {
            parent,
            index,
            grandparent,
        }) = position
        else {
            return;
        };
        let span = |node, name| {
            structure
                .attribute(node, name)
                .and_then(|value| value.trim().parse::<usize>().ok())
        };
        let column_span = |node| {
            span(node, "columnspan")
                .filter(|n| (1..=MAX_COLUMN_SPAN).contains(n))
                .unwrap_or(1)
        };
        let Some(node) = structure.children(parent).nth(index) else {
            return;
        };
        // the table, the cell's row, its first column and whether it ends its row
        let (table, row, column, last_column) = match (structure.element(parent), grandparent) {
            // a cell without a row is a row of its own
            (Some(MathElement::Mtable), _) => (parent, index, 0, true),
            (Some(element @ (MathElement::Mtr | MathElement::Mlabeledtr)), Some((table, row))) => {
                // the first child of `<mlabeledtr>` is its label, which gets no padding
                let labels = usize::from(element == MathElement::Mlabeledtr);
                if index < labels {
                    return;
                }
                let column = structure
                    .children(parent)
                    .take(index)
                    .skip(labels)
                    .map(column_span)
                    .sum::<usize>();
                let last_column = index + 1 == structure.children(parent).count();
                (table, row, column, last_column)
            }
            _ => return,
        };
        let row_count = structure.children(table).count();
        let end_row = match span(node, "rowspan").filter(|&n| n <= MAX_ROW_SPAN) {
            Some(0) => row_count,
            Some(n) => row.saturating_add(n).min(row_count),
            None => row + 1,
        };
        let end_column = column + column_span(node);

        // The gap after row or column `i`: the last value of the list repeats.
        let gap = |name, i: usize, default_em: f32| {
            structure
                .attribute(table, name)
                .and_then(|list| {
                    list.split_whitespace()
                        .filter_map(|value| {
                            parse_math_length_with_ex(value, style, || self.ex_in_em())
                        })
                        .filter(|&length| length >= 0.0)
                        .take(i + 1)
                        .last()
                })
                .unwrap_or(default_em * style.font_size)
        };
        let display = structure
            .attribute(table, "displaystyle")
            .is_some_and(|value| value.trim() == "true");
        let default_row_gap = if display { 0.35 } else { 0.1 };
        let row_gap = |i| gap("rowspacing", i, default_row_gap) / 2.0;
        let column_gap = |i| gap("columnspacing", i, 1.0) / 2.0;
        style.padding = Edges {
            top: if row == 0 { 0.0 } else { row_gap(row - 1) },
            right: if last_column {
                0.0
            } else {
                column_gap(end_column - 1)
            },
            bottom: if end_row >= row_count {
                0.0
            } else {
                row_gap(end_row - 1)
            },
            left: if column == 0 {
                0.0
            } else {
                column_gap(column - 1)
            },
        };
    }
}
