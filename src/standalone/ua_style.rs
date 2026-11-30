//! A built-in version of the MathML Core user agent stylesheet, plus the presentational
//! attributes `displaystyle`, `scriptlevel`, `mathsize` and `mathvariant`.

use super::{MathDocument, NodeId, StyleOptions};
use crate::host::{
    Edges, MathComputedStyle, MathElement, MathFont, MathShift, MathStyle,
    parse_font_feature_settings, parse_math_length,
    script_scale_factor,
};
use crate::typesetting::unicode_math::dotless_in_family;
use crate::unicode_math::{Family, StringExtMathml};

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
        if let Some(size) = doc.attribute(node, "mathsize").map(str::trim) {
            if let Some(percent) = size.strip_suffix('%') {
                if let Ok(percent) = percent.trim().parse::<f32>() {
                    style.font_size *= percent / 100.0;
                }
            } else if let Some(px) = parse_math_length(size, &style) {
                style.font_size = px;
            }
        }

        // Keep Core's horizontal padding between cells and trim it at row edges as Gecko does.
        // The row strut supplies the default vertical spacing. Frame spacing is separate.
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
            // Inline `style="padding-left: 0; ..."`, as produced by LaTeX-to-MathML converters.
            if let Some(inline) = doc.attribute(node, "style") {
                apply_inline_padding(&mut style, inline);
            }
        }

        if element.is_token() {
            let variant = doc.attribute(node, "mathvariant").and_then(Family::from_mathvariant);
            self.texts[node] = doc.node(node).text.as_deref().map(|text| {
                let text = match (element, variant) {
                    // text-transform: math-auto
                    (MathElement::Mi, None) => text.adapt_to_family(None),
                    (_, None) => text.into(),
                    (_, Some(family)) => text.adapt_to_family(Some(family)),
                };
                // Unicode has a dotless i and j only in italic: in any other family (bold, say)
                // ı and ȷ become the family's i and j with the font's `dtls` turned on for the
                // token, unless its `font-feature-settings` say otherwise
                let dotless = variant.and_then(|family| dotless_in_family(&text, family));
                if dotless.is_some() && !style.font_features.iter().any(|(tag, _)| tag == *b"dtls")
                {
                    style.font_features.set(*b"dtls", 1);
                }
                dotless
                    .as_deref()
                    .unwrap_or(&text)
                    .replace_anomalous_characters(element == MathElement::Mo)
            });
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
                let prescripts = node.children.iter().position(|&c| {
                    self.document.node(c).element == MathElement::Mprescripts
                });
                match prescripts {
                    Some(p) if index > p => (index - p) % 2 == 1,
                    _ => index % 2 == 1,
                }
            }
            _ => false,
        }
    }

    /// Whether the script at `index` of an under/over element is an accent: the
    /// `accent`/`accentunder` attribute of the element, and without it, as in MathML 3, the
    /// `accent` attribute of the script's core operator (see `Engine::is_accent`).
    fn script_is_accent(&self, parent: NodeId, index: usize) -> bool {
        let attribute = match (self.document.node(parent).element, index) {
            (MathElement::Mover, 1) | (MathElement::Munderover, 2) => "accent",
            (MathElement::Munder, 1) | (MathElement::Munderover, 1) => "accentunder",
            _ => return false,
        };
        let is_true = |value: &str| value.trim().eq_ignore_ascii_case("true");
        if let Some(value) = self.document.attribute(parent, attribute) {
            return is_true(value);
        }
        let Some(&script) = self.document.node(parent).children.get(index) else {
            return false;
        };
        self.core_operator(script)
            .and_then(|op| self.document.attribute(op, "accent"))
            .is_some_and(is_true)
    }

    /// The `<mo>` at the core of `node` if it is an embellished operator (MathML Core 3.2.4.1).
    fn core_operator(&self, node: NodeId) -> Option<NodeId> {
        use MathElement::*;
        let element = &self.document.node(node);
        match element.element {
            Mo => Some(node),
            Msub | Msup | Msubsup | Munder | Mover | Munderover | Mmultiscripts | Mfrac
            | Semantics => element.children.first().and_then(|&c| self.core_operator(c)),
            Mrow | Mstyle | Mphantom | Mpadded => {
                let mut candidates =
                    element.children.iter().filter(|&&c| !self.is_space_like(c));
                let only = *candidates.next()?;
                if candidates.next().is_some() {
                    return None;
                }
                self.core_operator(only)
            }
            _ => None,
        }
    }

    /// Space-like elements (MathML Core 3.2.5.1).
    fn is_space_like(&self, node: NodeId) -> bool {
        use MathElement::*;
        let element = &self.document.node(node);
        match element.element {
            Mtext | Mspace | Maligngroup | Malignmark => true,
            Mrow | Mstyle | Mphantom | Mpadded => {
                element.children.iter().all(|&c| self.is_space_like(c))
            }
            _ => false,
        }
    }
}

/// The value of `property` in an inline `style` attribute (the last declaration wins).
pub(super) fn inline_style_property<'a>(style_attribute: &'a str, property: &str) -> Option<&'a str> {
    style_attribute
        .split(';')
        .filter_map(|declaration| declaration.split_once(':'))
        .filter(|(name, _)| name.trim().eq_ignore_ascii_case(property))
        .map(|(_, value)| value.trim())
        .last()
}

/// The computed value of a CSS `math-depth` declaration; `None` if it is invalid.
fn parse_math_depth(value: &str, parent_style: &MathComputedStyle) -> Option<i32> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("auto-add") {
        let compact = parent_style.math_style == MathStyle::Compact;
        return Some(parent_style.math_depth + i32::from(compact));
    }
    let lower = value.to_ascii_lowercase();
    if let Some(argument) = lower.strip_prefix("add(").and_then(|rest| rest.strip_suffix(')')) {
        return argument.trim().parse::<i32>().ok().map(|n| parent_style.math_depth + n);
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
                    [all] => Edges { top: *all, right: *all, bottom: *all, left: *all },
                    [v, h] => Edges { top: *v, right: *h, bottom: *v, left: *h },
                    [t, h, b] => Edges { top: *t, right: *h, bottom: *b, left: *h },
                    [t, r, b, l] => Edges { top: *t, right: *r, bottom: *b, left: *l },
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
