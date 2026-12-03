//! Radical layout.

use super::lbox::LBox;
use super::{Box_, Ctx, Engine};
use crate::host::{
    Form, MathComputedStyle, MathConstant, MathFont, MathLayoutHost, MathStyle, Point,
};

impl<'t, T: MathLayoutHost> Engine<'t, T> {
    /// `<msqrt>` (`index` is `None`) and `<mroot>` (MathML Core 3.3.3).
    pub(crate) fn layout_radical(
        &mut self,
        node: T::NodeId,
        index: Option<T::NodeId>,
        base_children: &[T::NodeId],
        style: &MathComputedStyle,
    ) -> Box_<T> {
        // msqrt has an inferred mrow; mroot's base is a single node.
        let mut radicand = match (index, base_children) {
            (Some(_), [base]) => self.layout_node(*base, Ctx::plain(Form::Infix)),
            _ => self.layout_row(node, base_children, Ctx::plain(Form::Infix)),
        };

        let font = self.font(node, style);
        let options = Self::shape_options(style, Ctx::default());
        let thickness = font.constant(MathConstant::RadicalRuleThickness);
        let vertical_gap = if style.math_style == MathStyle::Normal {
            font.constant(MathConstant::RadicalDisplayStyleVerticalGap)
        } else {
            font.constant(MathConstant::RadicalVerticalGap)
        };
        let extra_ascender = font.constant(MathConstant::RadicalExtraAscender);

        // stretch the surd to cover the radicand
        let needed_surd_height = radicand.metrics.height() + vertical_gap + thickness;
        let surd_glyphs = font.font.shape("\u{221A}", options);
        let mut surd = match surd_glyphs.first() {
            Some(glyph) if font.font.is_stretchable(glyph.glyph_code, false) => {
                let parts = font.font.stretch(
                    glyph.glyph_code,
                    false,
                    font.units(needed_surd_height),
                    options,
                );
                LBox::glyphs(font.run(node, parts))
            }
            _ => LBox::glyphs(font.run_from_shaped(node, surd_glyphs)),
        };

        // Center the radicand vertically in the space the surd leaves.
        let surd_excess_height = surd.metrics.height() - needed_surd_height;
        surd.origin.y =
            (radicand.metrics.descent - surd.metrics.descent) + surd_excess_height / 2.0;

        radicand.origin.x = surd.origin.x + surd.metrics.advance;

        let mut rule = LBox::rule(radicand.metrics.advance, thickness);
        rule.origin = Point::new(
            surd.origin.x + surd.metrics.advance,
            surd.origin.y - surd.metrics.ascent + thickness / 2.0,
        );
        let rule_top = rule.origin.y - thickness / 2.0;

        let mut children = Vec::with_capacity(4);
        if let Some(index) = index {
            let raise_percent =
                font.font
                    .constant(MathConstant::RadicalDegreeBottomRaisePercent) as f32
                    / 100.0;
            let kern_before = font.constant(MathConstant::RadicalKernBeforeDegree);
            let kern_after = font.constant(MathConstant::RadicalKernAfterDegree);

            let degree_bottom =
                surd.origin.y + surd.metrics.descent - surd.metrics.height() * raise_percent;

            let mut degree = self.layout_node(index, Ctx::plain(Form::Infix));
            if degree.metrics.advance != 0.0 {
                // Match TeX's baseline placement, including for degrees with descenders.
                degree.origin.y += degree_bottom;
                degree.origin.x += kern_before;

                let surd_kern = (kern_before + degree.metrics.advance + kern_after).max(0.0);
                surd.origin.x += surd_kern;
                radicand.origin.x += surd_kern;
                rule.origin.x += surd_kern;
                children.push(degree);
            }
        }

        children.push(surd);
        children.push(rule);
        children.push(radicand);
        let mut radical = LBox::boxes(children);
        radical.metrics.ascent = radical.metrics.ascent.max(extra_ascender - rule_top);
        radical
    }
}
