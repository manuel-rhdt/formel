//! A built-in version of the MathML user agent stylesheet. This is a very incomplete implementation
//! of CSS which should nevertheless be sufficient for most MathML equations in the wild.
//!
//! The user agent styling itself is [`resolve_ua_styles`](crate::host::resolve_ua_styles), which
//! hosts use too. This module adds the few CSS properties of inline `style` attributes that
//! [`css`](super::css) understands.

use super::css::{
    apply_inline_border, apply_inline_line_height, apply_inline_margin, apply_inline_padding,
    inline_style_property, inline_style_values, parse_font_feature_settings, parse_font_size,
    parse_math_depth,
};
use super::{MathDocument, NodeId, StyleOptions};
use crate::host::{MathComputedStyle, MathFont, UaStyleHost, resolve_ua_styles};
use crate::mathmlparser::x_height_em;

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
    let mut styles = InlineStyles {
        document,
        styles: vec![root_style; document.len()],
        texts: vec![None; document.len()],
        ex_in_em: x_height_em(font),
    };
    if let Some(root) = document.root() {
        resolve_ua_styles(document, root, font, &root_style, &mut styles);
    }
    (styles.styles, styles.texts)
}

/// Collects the styles and applies the inline `style` attributes.
struct InlineStyles<'a> {
    document: &'a MathDocument,
    styles: Vec<MathComputedStyle>,
    texts: Vec<Option<String>>,
    ex_in_em: f32,
}

impl UaStyleHost<NodeId> for InlineStyles<'_> {
    fn adjust_math_properties(
        &mut self,
        node: NodeId,
        parent: &MathComputedStyle,
        style: &mut MathComputedStyle,
    ) {
        let Some(inline) = self.document.attribute(node, "style") else {
            return;
        };
        // math-depth in the inline style overrides the UA rules and `scriptlevel` (MathML Core
        // 3.1.2: `auto-add`, `add(<integer>)` or an absolute `<integer>`, relative to the
        // inherited value). LaTeX converters use it to keep an over- or underscript at the size
        // of the base, as Temml does with `math-depth:0` for `\widehat`.
        if let Some(depth) = inline_style_property(inline, "math-depth")
            .and_then(|value| parse_math_depth(value, parent))
        {
            style.math_depth = depth;
        }
        // font-feature-settings (inherited); an invalid value is ignored
        if let Some(settings) = inline_style_property(inline, "font-feature-settings")
            .and_then(parse_font_feature_settings)
        {
            style.font_features = settings;
        }
    }

    fn adjust_font_size(
        &mut self,
        node: NodeId,
        parent: &MathComputedStyle,
        math_size: f32,
        style: &mut MathComputedStyle,
    ) {
        // A specified font size replaces automatic script scaling for this node. Relative
        // units use the parent's computed size, and descendants inherit the result.
        if let Some(size) = self.document.attribute(node, "style").and_then(|inline| {
            inline_style_values(inline, "font-size")
                .filter_map(|value| parse_font_size(value, parent, math_size, self.ex_in_em))
                .last()
        }) {
            style.font_size = size;
        }
    }

    fn adjust_box_properties(&mut self, node: NodeId, style: &mut MathComputedStyle) {
        let Some(inline) = self.document.attribute(node, "style") else {
            return;
        };
        apply_inline_line_height(style, inline, self.ex_in_em);
        apply_inline_padding(style, inline, self.ex_in_em);
        apply_inline_border(style, inline, self.ex_in_em);
        apply_inline_margin(style, inline, self.ex_in_em);
    }

    fn set_style(&mut self, node: NodeId, style: MathComputedStyle, text: Option<String>) {
        self.styles[node] = style;
        self.texts[node] = text;
    }
}
