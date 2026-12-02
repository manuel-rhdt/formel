//! A built-in version of the MathML Core user agent stylesheet, plus the presentational
//! attributes `displaystyle`, `scriptlevel`, `mathsize` and `mathvariant`.

use super::{MathDocument, NodeId, StyleOptions};
use crate::host::{
    Edges, MathComputedStyle, MathElement, MathFont, MathShift, MathStyle,
    parse_font_feature_settings, parse_math_length, script_scale_factor,
};
use crate::host::{TokenText, script_is_accent, token_text};
use crate::unicode_math::Family;

pub(super) fn resolve<F: MathFont>(
    document: &MathDocument,
    font: &F,
    options: StyleOptions,
) -> (Vec<MathComputedStyle>, Vec<Option<String>>) {
    let root_style = MathComputedStyle {
        font_size: options.font_size,
        math_style: options.math_style,
        font_features: options.font_features,
        ..MathComputedStyle::default()
    };
    let mut resolver = Resolver {
        document,
        parents: document.parents(),
        font,
        styles: vec![root_style; document.len()],
        texts: vec![None; document.len()],
    };
    if let Some(root) = document.root() {
        resolver.resolve(root, None, &root_style);
    }
    (resolver.styles, resolver.texts)
}

struct Resolver<'a, F> {
    document: &'a MathDocument,
    parents: Vec<Option<NodeId>>,
    font: &'a F,
    styles: Vec<MathComputedStyle>,
    texts: Vec<Option<String>>,
}

impl<'a, F: MathFont> Resolver<'a, F> {
    fn resolve(
        &mut self,
        node: NodeId,
        parent: Option<(NodeId, usize)>,
        parent_style: &MathComputedStyle,
    ) {
        let doc = self.document;
        let element = doc.node(node).element;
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
        if let Some((parent, index)) = parent {
            self.apply_ua_rules(&mut style, parent, index, parent_style);
        }

        // presentational attributes
        if element == MathElement::Math {
            match doc.attribute(node, "display").map(str::trim) {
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
        match doc.attribute(node, "displaystyle").map(str::trim) {
            Some("true") => style.math_style = MathStyle::Normal,
            Some("false") => style.math_style = MathStyle::Compact,
            _ => {}
        }
        if let Some(level) = doc.attribute(node, "scriptlevel").map(str::trim) {
            if let Some(delta) = level.strip_prefix('+') {
                style.math_depth += delta.parse::<i32>().unwrap_or(0);
            } else if level.starts_with('-') {
                style.math_depth += level.parse::<i32>().unwrap_or(0);
            } else if let Ok(absolute) = level.parse::<i32>() {
                style.math_depth = absolute;
            }
        }

        // math-depth in the inline style overrides the UA rules and `scriptlevel` (MathML Core
        // 3.1.2: `auto-add`, `add(<integer>)` or an absolute `<integer>`, relative to the inherited
        // value). LaTeX converters use it to keep an over- or underscript at the size of the base,
        // as Temml does with `math-depth:0` for `\widehat`.
        if let Some(depth) = doc
            .attribute(node, "style")
            .and_then(|inline| inline_style_property(inline, "math-depth"))
            .and_then(|value| parse_math_depth(value, parent_style))
        {
            style.math_depth = depth;
        }

        // font-feature-settings (inherited); an invalid value is ignored
        if let Some(settings) = doc
            .attribute(node, "style")
            .and_then(|inline| inline_style_property(inline, "font-feature-settings"))
            .and_then(parse_font_feature_settings)
        {
            style.font_features = settings;
        }

        // font-size: math
        style.font_size *=
            script_scale_factor(self.font, parent_style.math_depth, style.math_depth);
        let math_font_size = style.font_size;
        if let Some(size) = doc.attribute(node, "mathsize").map(str::trim) {
            if let Some(percent) = size.strip_suffix('%') {
                if let Ok(percent) = percent.trim().parse::<f32>() {
                    style.font_size *= percent / 100.0;
                }
            } else if let Some(px) = parse_math_length(size, &style) {
                style.font_size = px;
            }
        }

        // A specified font size replaces automatic script scaling for this node. Relative
        // units use the parent's computed size, and descendants inherit the result.
        if let Some(size) = doc.attribute(node, "style").and_then(|inline| {
            inline_style_values(inline, "font-size")
                .filter_map(|value| parse_font_size(value, parent_style, math_font_size))
                .last()
        }) {
            style.font_size = size;
        }

        // Keep Core's horizontal padding between cells and trim it at row edges as Gecko does.
        // The strut supplies the default vertical spacing. Frame spacing is separate.
        if element == MathElement::Mtd {
            style.padding = Edges {
                right: 0.4 * style.font_size,
                left: 0.4 * style.font_size,
                ..Edges::default()
            };
            if let Some((row, column)) = parent {
                let row = doc.node(row);
                if matches!(row.element, MathElement::Mtr | MathElement::Mlabeledtr) {
                    if column == 0 {
                        style.padding.left = 0.0;
                    }
                    if column + 1 == row.children.len() {
                        style.padding.right = 0.0;
                    }
                }
            }
            // A display-style table is an amsmath alignment (`align`, `gather`, `aligned`, ...).
            // Its rows get 0.4em between them, half above and half below each boundary between
            // rows: a little more than amsmath's `\jot` (0.3em), so rows of tall content such as
            // display integrals don't look cramped (see the host guide, section 5):
            //   mtable[displaystyle="true" i] > mtr:not(:first-child) > mtd { padding-top: 0.2em }
            //   mtable[displaystyle="true" i] > mtr:not(:last-child) > mtd { padding-bottom: 0.2em }
            if let Some((row, _)) = parent
                && matches!(
                    doc.node(row).element,
                    MathElement::Mtr | MathElement::Mlabeledtr
                )
                && let Some(table) = self.parents[row]
                && doc.node(table).element == MathElement::Mtable
                && doc
                    .attribute(table, "displaystyle")
                    .is_some_and(|value| value.trim().eq_ignore_ascii_case("true"))
            {
                let rows = &doc.node(table).children;
                let half_jot = 0.2 * style.font_size;
                if rows.first() != Some(&row) {
                    style.padding.top = half_jot;
                }
                if rows.last() != Some(&row) {
                    style.padding.bottom = half_jot;
                }
            }
            // Inline `style="padding-left: 0; ..."`, as produced by LaTeX-to-MathML converters.
            if let Some(inline) = doc.attribute(node, "style") {
                apply_inline_padding(&mut style, inline);
            }
        }

        if element.is_token() {
            let variant = doc
                .attribute(node, "mathvariant")
                .and_then(Family::from_mathvariant);
            if let Some(text) = doc.node(node).text.as_deref() {
                let TokenText { text, dotless } = token_text(element, text, variant);
                // Unicode has a dotless i and j only in italic: in any other family (bold, say)
                // ı and ȷ become the family's i and j with the font's `dtls` turned on for the
                // token, unless its `font-feature-settings` say otherwise
                if dotless && !style.font_features.iter().any(|(tag, _)| tag == *b"dtls") {
                    style.font_features.set(*b"dtls", 1);
                }
                self.texts[node] = Some(text);
            }
        }

        self.styles[node] = style;
        for (index, &child) in doc.node(node).children.iter().enumerate() {
            self.resolve(child, Some((node, index)), &style);
        }
    }

    /// The rules of the MathML Core user agent stylesheet that depend on the parent.
    fn apply_ua_rules(
        &self,
        style: &mut MathComputedStyle,
        parent: NodeId,
        index: usize,
        parent_style: &MathComputedStyle,
    ) {
        use MathElement::*;
        let doc = self.document;
        match doc.node(parent).element {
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
                if self.is_subscript(parent, index) {
                    style.math_shift = MathShift::Compact;
                }
            }
            Munder | Mover | Munderover if index > 0 => {
                style.math_style = MathStyle::Compact;
                // Accents are not scripts: they keep the base's math-depth.
                if !self.script_is_accent(parent, index) {
                    style.math_depth += 1;
                }
            }
            Munder | Mover | Munderover => {
                // An accented base is cramped.
                let over = match doc.node(parent).element {
                    Mover => Some(1),
                    Munderover => Some(2),
                    _ => None,
                };
                if over.is_some_and(|over| self.script_is_accent(parent, over)) {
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

    fn is_subscript(&self, parent: NodeId, index: usize) -> bool {
        let node = self.document.node(parent);
        match node.element {
            MathElement::Msub | MathElement::Msubsup => index == 1,
            MathElement::Mmultiscripts => {
                // Scripts come in (sub, sup) pairs, before and after <mprescripts/>.
                let prescripts = node
                    .children
                    .iter()
                    .position(|&c| self.document.node(c).element == MathElement::Mprescripts);
                match prescripts {
                    Some(p) if index > p => (index - p) % 2 == 1,
                    _ => index % 2 == 1,
                }
            }
            _ => false,
        }
    }

    /// Whether the script at `index` of an under/over element is an accent (see
    /// [`script_is_accent`]).
    fn script_is_accent(&self, parent: NodeId, index: usize) -> bool {
        script_is_accent(self.document, parent, index)
    }
}

/// The value of `property` in an inline `style` attribute (the last declaration wins).
pub(super) fn inline_style_property<'a>(
    style_attribute: &'a str,
    property: &str,
) -> Option<&'a str> {
    inline_style_values(style_attribute, property).last()
}

fn inline_style_values<'a>(
    style_attribute: &'a str,
    property: &str,
) -> impl Iterator<Item = &'a str> {
    style_attribute
        .split(';')
        .filter_map(|declaration| declaration.split_once(':'))
        .filter(|(name, _)| name.trim().eq_ignore_ascii_case(property))
        .map(|(_, value)| value.trim())
}

fn parse_font_size(value: &str, parent_style: &MathComputedStyle, math_size: f32) -> Option<f32> {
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
        let size = parse_math_length(&value, parent_style)?;
        if value.ends_with("mathspace") {
            return None;
        }
        size
    };
    (size.is_finite() && size >= 0.0).then_some(size)
}

/// The computed value of a CSS `math-depth` declaration; `None` if it is invalid.
fn parse_math_depth(value: &str, parent_style: &MathComputedStyle) -> Option<i32> {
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

/// Applies the `padding` shorthand and the `padding-*` longhands of an inline style attribute.
fn apply_inline_padding(style: &mut MathComputedStyle, inline: &str) {
    let length = |value: &str| {
        // A unitless zero is a valid CSS length.
        if value.trim() == "0" {
            Some(0.0)
        } else {
            parse_math_length(value, style)
        }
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
