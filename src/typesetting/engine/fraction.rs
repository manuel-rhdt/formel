//! Fraction layout.

use super::lbox::LBox;
use super::{Box_, Ctx, Engine};
use crate::host::{
    Form, MathComputedStyle, MathConstant, MathLayoutHost, MathStyle, Point, script_scale_factor,
};

/// TeX's `\nulldelimiterspace`, 1.2pt at 10pt, as a fraction of the font size.
const NULL_DELIMITER_SPACE: f32 = 0.12;

impl<'t, T: MathLayoutHost> Engine<'t, T> {
    /// `<mfrac>` (MathML Core 3.3.2).
    pub(crate) fn layout_fraction(
        &mut self,
        node: T::NodeId,
        numerator: T::NodeId,
        denominator: T::NodeId,
        style: &MathComputedStyle,
        ctx: Ctx,
    ) -> Box_<T> {
        // An mfrac whose numerator is an embellished operator is itself one.
        let numerator_ctx = Ctx {
            stretch: ctx.stretch,
            ..Ctx::plain(ctx.form)
        };
        let mut numerator = self.layout_node(numerator, numerator_ctx);
        let mut denominator = self.layout_node(denominator, Ctx::plain(Form::Infix));

        let font = self.font(node, style);
        let display = style.math_style == MathStyle::Normal;
        let default_thickness = font.constant(MathConstant::FractionRuleThickness);
        let thickness = self.fraction_thickness(node, style, default_thickness);
        let axis_height = font.constant(MathConstant::AxisHeight);

        let mut children = Vec::with_capacity(3);
        if thickness > 0.0 {
            let (shift_up, shift_down) = if display {
                (
                    font.constant(MathConstant::FractionNumeratorDisplayStyleShiftUp),
                    font.constant(MathConstant::FractionDenominatorDisplayStyleShiftDown),
                )
            } else {
                (
                    font.constant(MathConstant::FractionNumeratorShiftUp),
                    font.constant(MathConstant::FractionDenominatorShiftDown),
                )
            };
            let (numerator_gap_min, denominator_gap_min) = if display {
                (
                    font.constant(MathConstant::FractionNumDisplayStyleGapMin),
                    font.constant(MathConstant::FractionDenomDisplayStyleGapMin),
                )
            } else {
                (
                    font.constant(MathConstant::FractionNumeratorGapMin),
                    font.constant(MathConstant::FractionDenominatorGapMin),
                )
            };

            // shifts relative to the math axis
            let numerator_shift_up = (shift_up - axis_height)
                .max(numerator_gap_min + thickness / 2.0 + numerator.metrics.descent);
            let denominator_shift_down = (shift_down + axis_height)
                .max(denominator_gap_min + thickness / 2.0 + denominator.metrics.ascent);
            numerator.origin.y = -axis_height - numerator_shift_up;
            denominator.origin.y = -axis_height + denominator_shift_down;
        } else {
            // A stack without a fraction bar.
            let (mut shift_up, mut shift_down, gap_min) = if display {
                (
                    font.constant(MathConstant::StackTopDisplayStyleShiftUp),
                    font.constant(MathConstant::StackBottomDisplayStyleShiftDown),
                    font.constant(MathConstant::StackDisplayStyleGapMin),
                )
            } else {
                (
                    font.constant(MathConstant::StackTopShiftUp),
                    font.constant(MathConstant::StackBottomShiftDown),
                    font.constant(MathConstant::StackGapMin),
                )
            };
            let gap =
                (shift_up - numerator.metrics.descent) - (denominator.metrics.ascent - shift_down);
            if gap < gap_min {
                let delta = (gap_min - gap) / 2.0;
                shift_up += delta;
                shift_down += delta;
            }
            numerator.origin.y = -shift_up;
            denominator.origin.y = shift_down;
        }

        // Centre the numerator and the denominator by their margin boxes (MathML Core 3.3.2), not by
        // their ink: the fraction is as wide as the wider one, and the bar spans all of it. TeX also
        // counts the italic correction of a trailing letter in that width (`\frac{a}{b}` centres
        // `b` as 14 units wider), so does this: MathML Core is silent on it.
        let numerator_width = numerator.metrics.advance + numerator.metrics.italic_correction;
        let denominator_width = denominator.metrics.advance + denominator.metrics.italic_correction;
        let width = numerator_width.max(denominator_width);
        // TeX sets a fraction between two empty delimiters, each `\nulldelimiterspace` wide.
        // It is a fixed length: it does not shrink in a script (unlike the font size).
        let text_size =
            style.font_size / script_scale_factor(&self.tree.font(node), 0, style.math_depth);
        let margin = NULL_DELIMITER_SPACE * text_size;
        numerator.origin.x = margin + (width - numerator_width) / 2.0;
        denominator.origin.x = margin + (width - denominator_width) / 2.0;

        if thickness > 0.0 {
            let mut rule = LBox::rule(width, thickness);
            rule.origin = Point::new(margin, -axis_height);
            children.push(numerator);
            children.push(rule);
            children.push(denominator);
        } else {
            children.push(numerator);
            children.push(denominator);
        }

        let mut fraction = LBox::boxes(children);
        fraction.metrics.italic_correction = 0.0;
        fraction.metrics.advance = margin + width + margin;
        fraction
    }

    /// The `linethickness` attribute: a length, a percentage of the default thickness, or
    /// (legacy) a multiple of it.
    fn fraction_thickness(
        &self,
        node: T::NodeId,
        style: &MathComputedStyle,
        default_thickness: f32,
    ) -> f32 {
        let Some(value) = self.tree.attribute(node, "linethickness") else {
            return default_thickness;
        };
        let value = value.trim();
        if let Some(percent) = value.strip_suffix('%') {
            return percent
                .trim()
                .parse::<f32>()
                .map_or(default_thickness, |p| default_thickness * p / 100.0);
        }
        match value {
            "thin" => default_thickness / 2.0,
            "medium" => default_thickness,
            "thick" => default_thickness * 2.0,
            _ => self
                .math_length(node, value, style)
                .or_else(|| value.parse::<f32>().ok().map(|n| n * default_thickness))
                .unwrap_or(default_thickness),
        }
        .max(0.0)
    }
}
