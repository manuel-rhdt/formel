//! Scripts (`msub`, `msup`, `msubsup`, `mmultiscripts`) and limits/accents (`munder`,
//! `mover`, `munderover`).

use super::lbox::{LBox, Metrics};
use super::marks;
use super::{Box_, Ctx, Engine};
use crate::host::{
    CornerPosition, Form, MathComputedStyle, MathConstant, MathElement, MathLayoutHost, MathShift,
    MathStyle,
};

impl<'t, T: MathLayoutHost> Engine<'t, T> {
    /// The context for the base of a scripted element: the element is an embellished operator
    /// if its base is, so the base inherits form and stretch size.
    fn base_ctx(ctx: Ctx) -> Ctx {
        Ctx {
            stretch: ctx.stretch,
            ..Ctx::plain(ctx.form)
        }
    }

    pub(crate) fn layout_scripts(
        &mut self,
        node: T::NodeId,
        base: T::NodeId,
        subscript: Option<T::NodeId>,
        superscript: Option<T::NodeId>,
        style: &MathComputedStyle,
        ctx: Ctx,
    ) -> Box_<T> {
        let base_is_largeop = self
            .embellished_properties(base, ctx.form)
            .is_some_and(|p| p.largeop);
        let nucleus = self.layout_node(base, Self::base_ctx(ctx));
        let script_ctx = Ctx::plain(Form::Postfix);
        let subscript = subscript.map(|s| self.layout_node(s, script_ctx));
        let superscript = superscript.map(|s| self.layout_node(s, script_ctx));
        self.attach_scripts(
            node,
            nucleus,
            base_is_largeop,
            subscript,
            superscript,
            style,
        )
    }

    /// `<mmultiscripts>`: the base, followed by (subscript, superscript) pairs, optionally
    /// followed by `<mprescripts/>` and more pairs placed before the base.
    pub(crate) fn layout_multiscripts(
        &mut self,
        node: T::NodeId,
        children: &[T::NodeId],
        style: &MathComputedStyle,
        ctx: Ctx,
    ) -> Box_<T> {
        let base = children[0];
        let rest = &children[1..];
        let split = rest
            .iter()
            .position(|&c| self.element(c) == Some(MathElement::Mprescripts))
            .unwrap_or(rest.len());
        let (post, pre) = (&rest[..split], rest.get(split + 1..).unwrap_or(&[]));

        let base_is_largeop = self
            .embellished_properties(base, ctx.form)
            .is_some_and(|p| p.largeop);
        let nucleus = self.layout_node(base, Self::base_ctx(ctx));
        let script_ctx = Ctx::plain(Form::Postfix);
        let pairs = |engine: &mut Self, nodes: &[T::NodeId]| {
            nodes
                .chunks(2)
                .map(|pair| {
                    let mut script = |index: usize| {
                        pair.get(index)
                            .copied()
                            .filter(|&c| engine.element(c) != Some(MathElement::NoneElement))
                            .map(|c| engine.layout_node(c, script_ctx))
                    };
                    (script(0), script(1))
                })
                .collect::<Vec<_>>()
        };
        let post = pairs(self, post);
        let pre = pairs(self, pre);
        self.attach_multiscripts(node, nucleus, base_is_largeop, post, pre, style)
    }

    fn attach_scripts(
        &mut self,
        node: T::NodeId,
        nucleus: Box_<T>,
        nucleus_is_largeop: bool,
        subscript: Option<Box_<T>>,
        superscript: Option<Box_<T>>,
        style: &MathComputedStyle,
    ) -> Box_<T> {
        self.attach_multiscripts(
            node,
            nucleus,
            nucleus_is_largeop,
            vec![(subscript, superscript)],
            Vec::new(),
            style,
        )
    }

    /// Attaches any number of (subscript, superscript) pairs after and before the nucleus.
    /// All scripts share one baseline shift for subscripts and one for superscripts, so that
    /// the indices of a tensor line up.
    fn attach_multiscripts(
        &mut self,
        node: T::NodeId,
        mut nucleus: Box_<T>,
        nucleus_is_largeop: bool,
        post: Vec<(Option<Box_<T>>, Option<Box_<T>>)>,
        pre: Vec<(Option<Box_<T>>, Option<Box_<T>>)>,
        style: &MathComputedStyle,
    ) -> Box_<T> {
        let is_empty = |pairs: &Vec<(Option<Box_<T>>, Option<Box_<T>>)>| {
            pairs
                .iter()
                .all(|(sub, sup)| sub.is_none() && sup.is_none())
        };
        if is_empty(&post) && is_empty(&pre) {
            return LBox::boxes(vec![nucleus]);
        }
        let font = self.font(node, style);
        let constant = |c| font.constant(c);
        let cramped = style.math_shift == MathShift::Compact;

        // A large operator (e.g. a display-style ∫) is not a character nucleus in TeX: its
        // scripts are placed relative to its height and depth.
        let superscript_shift_up = |superscript: &Box_<T>, nucleus: &Box_<T>| {
            let std_shift_up = constant(if cramped {
                MathConstant::SuperscriptShiftUpCramped
            } else {
                MathConstant::SuperscriptShiftUp
            });
            let min_shift_up =
                superscript.metrics.descent + constant(MathConstant::SuperscriptBottomMin);
            // A character retains its normal superscript height under a math accent.
            let min_shift_from_baseline_drop =
                if nucleus.is_superscript_character() && !nucleus_is_largeop {
                    0.0
                } else {
                    nucleus.metrics.ascent - constant(MathConstant::SuperscriptBaselineDropMax)
                };
            std_shift_up
                .max(min_shift_up)
                .max(min_shift_from_baseline_drop)
        };
        let subscript_shift_down = |subscript: &Box_<T>, nucleus: &Box_<T>| {
            // As in TeX, a single-character nucleus doesn't constrain the shift by its depth
            // (otherwise the subscript of μ would sit lower than that of ε).
            let min_shift_from_baseline_drop = if nucleus.is_single_glyph() && !nucleus_is_largeop {
                0.0
            } else {
                nucleus.metrics.descent + constant(MathConstant::SubscriptBaselineDropMin)
            };
            let std_shift_down = constant(MathConstant::SubscriptShiftDown);
            let min_shift_down = subscript.metrics.ascent - constant(MathConstant::SubscriptTopMax);
            std_shift_down
                .max(min_shift_down)
                .max(min_shift_from_baseline_drop)
        };

        let pair_shifts = |subscript: &Option<Box_<T>>, superscript: &Option<Box_<T>>| match (
            subscript,
            superscript,
        ) {
            (Some(sub), Some(sup)) => {
                let mut super_shift = superscript_shift_up(sup, &nucleus);
                let mut sub_shift = subscript_shift_down(sub, &nucleus);

                let gap_min = constant(MathConstant::SubSuperscriptGapMin);
                let super_bottom_max = constant(MathConstant::SuperscriptBottomMaxWithSubscript);
                let super_bottom = super_shift - sup.metrics.descent;
                let sub_top = -sub_shift + sub.metrics.ascent;
                let gap = super_bottom - sub_top;
                if gap < gap_min {
                    let needed_space = gap_min - gap;
                    let super_max_additional_shift = super_bottom_max - super_bottom;
                    if needed_space <= super_max_additional_shift {
                        super_shift += needed_space;
                    } else {
                        super_shift += super_max_additional_shift.max(0.0);
                        sub_shift += needed_space - super_max_additional_shift.max(0.0);
                    }
                }
                (sub_shift, super_shift)
            }
            (Some(sub), None) => (subscript_shift_down(sub, &nucleus), 0.0),
            (None, Some(sup)) => (0.0, superscript_shift_up(sup, &nucleus)),
            (None, None) => (0.0, 0.0),
        };

        let (mut sub_shift, mut super_shift) = (0.0f32, 0.0f32);
        for (sub, sup) in post.iter().chain(&pre) {
            let (down, up) = pair_shifts(sub, sup);
            sub_shift = sub_shift.max(down);
            super_shift = super_shift.max(up);
        }
        let space_after = constant(MathConstant::SpaceAfterScript);

        // Prescripts, right-aligned against the base. The nucleus moves right to make room.
        let mut children = Vec::new();
        let mut cursor = 0.0;
        let pre_count = pre.len();
        for (i, (sub, sup)) in pre.into_iter().enumerate() {
            let width = [&sub, &sup]
                .iter()
                .filter_map(|b| b.as_ref())
                .map(|b| b.metrics.advance)
                .fold(0.0, f32::max);
            for (script, shift) in [(sub, sub_shift), (sup, -super_shift)] {
                if let Some(mut script) = script {
                    script.origin.x = cursor + width - script.metrics.advance;
                    script.origin.y = nucleus.origin.y + shift;
                    children.push(script);
                }
            }
            cursor += width;
            if i + 1 < pre_count {
                cursor += space_after;
            }
        }
        nucleus.origin.x += cursor;

        // Postscripts. Only the first pair gets cut-in kerning against the nucleus.
        let mut post_boxes = Vec::new();
        let mut x = nucleus.origin.x + nucleus.metrics.advance;
        for (i, (sub, sup)) in post.into_iter().enumerate() {
            let mut placed = Vec::with_capacity(2);
            for (script, position, shift) in [
                (sub, CornerPosition::BottomRight, sub_shift),
                (sup, CornerPosition::TopRight, super_shift),
            ] {
                let Some(mut script) = script else { continue };
                if i == 0 {
                    self.position_attachment(
                        &mut script,
                        &nucleus,
                        nucleus_is_largeop,
                        position,
                        shift,
                    );
                } else {
                    script.origin.x = x;
                    script.origin.y =
                        nucleus.origin.y + if position.is_top() { -shift } else { shift };
                }
                placed.push(script);
            }
            let right_edge = placed
                .iter()
                .map(|b| b.origin.x + b.metrics.advance)
                .fold(x, f32::max);
            let mut space = LBox::empty(space_after, 0.0, 0.0);
            space.origin.x = right_edge;
            x = right_edge + space_after;
            post_boxes.extend(placed);
            post_boxes.push(space);
        }

        let mut result = vec![nucleus];
        result.extend(children);
        result.extend(post_boxes);
        LBox::boxes(result)
    }

    /// Places a script after the nucleus at its advance, which includes the nucleus's edges (the
    /// margin box), plus the nucleus's italic correction and the cut-in kerning. Edges on the
    /// nucleus or the script remove the latter two on their side, see `inflate`.
    fn position_attachment(
        &self,
        attachment: &mut Box_<T>,
        nucleus: &Box_<T>,
        nucleus_is_largeop: bool,
        position: CornerPosition,
        shift: f32,
    ) {
        let kern = self.attachment_kern(nucleus, attachment, position, shift);
        let italic_correction = match (nucleus_is_largeop, position.is_top()) {
            (true, false) => -nucleus.metrics.italic_correction,
            (false, true) => nucleus.metrics.italic_correction,
            _ => 0.0,
        };
        attachment.origin.x = nucleus.origin.x + nucleus.metrics.advance + italic_correction + kern;
        attachment.origin.y = nucleus.origin.y + if position.is_top() { -shift } else { shift };
    }

    /// OpenType MATH cut-in kerning between the nucleus and a script.
    fn attachment_kern(
        &self,
        nucleus: &Box_<T>,
        attachment: &Box_<T>,
        position: CornerPosition,
        shift: f32,
    ) -> f32 {
        let (nucleus_glyph, attachment_glyph) = if position.is_left() {
            (nucleus.first_glyph(), attachment.last_glyph())
        } else {
            (nucleus.last_glyph(), attachment.first_glyph())
        };
        let (
            Some((nucleus_glyph, nucleus_owner, _)),
            Some((attachment_glyph, attachment_owner, _)),
        ) = (nucleus_glyph, attachment_glyph)
        else {
            return 0.0;
        };
        // The heights are those of the glyphs' boxes: padding, border and margin above and below
        // shift the scripts but do not move the glyph corners that the font kerns. (An edge at
        // the side of the corner removes the kerning, see `inflate`.)
        let (nucleus_ascent, nucleus_descent) = (
            nucleus.metrics.ascent - nucleus.edges.top,
            nucleus.metrics.descent - nucleus.edges.bottom,
        );
        let (attachment_ascent, attachment_descent) = (
            attachment.metrics.ascent - attachment.edges.top,
            attachment.metrics.descent - attachment.edges.bottom,
        );
        let (base_height, attachment_height) = if position.is_top() {
            (shift - attachment_descent, nucleus_ascent - shift)
        } else {
            (-shift + attachment_ascent, shift - nucleus_descent)
        };
        let nucleus_font = self.font(nucleus_owner, &self.tree.style(nucleus_owner));
        let attachment_font = self.font(attachment_owner, &self.tree.style(attachment_owner));
        nucleus_font.math_kerning(nucleus_glyph.glyph_code, position, base_height)
            + attachment_font.math_kerning(
                attachment_glyph.glyph_code,
                position.diagonal_mirror(),
                attachment_height,
            )
    }

    /// Whether `script` of the under/over element `node` is an accent: the `accent` (over) or
    /// `accentunder` (under) attribute of `node`; without it the `accent` attribute of the
    /// script's core operator; and without that, whether the operator is an accent by default
    /// (`fallback::is_default_accent`).
    ///
    /// The last two are MathML 3 (3.4.4.2, 3.4.5.2), which MathML Core dropped: Core reads only
    /// the attribute of the under/over element. We keep them deliberately. Converters still write
    /// `<mo accent="true">` (pandoc does), and Temml marks no accent at all, leaving `\hat`,
    /// `\vec` or `\overbrace` to the operator. The default is MathML 3's dictionary property,
    /// curated. It makes arrows and braces over a base accents, also where a converter meant an
    /// ordinary overscript (math-core's `\overset{\to}{x}`): those are rarer than arrow accents,
    /// and `accent="false"` still says so explicitly.
    fn is_accent(&self, node: T::NodeId, attribute: &str, script: Option<T::NodeId>) -> bool {
        crate::host::structure::accent_decision(&*self.tree, node, attribute, script)
    }

    /// Whether `script` is (or embellishes) an operator that is drawn as a line over or under
    /// its base: a rule as wide as the base (see `marks::is_line`).
    fn is_line_script(&self, script: Option<T::NodeId>, form: Form) -> bool {
        let Some(op) = script.and_then(|s| self.core_operator(s)) else {
            return false;
        };
        let text = self.tree.text(op).unwrap_or_default();
        marks::is_line(&text, self.script_stretchy(op, form))
    }

    pub(crate) fn layout_under_over(
        &mut self,
        node: T::NodeId,
        base: T::NodeId,
        under: Option<T::NodeId>,
        over: Option<T::NodeId>,
        style: &MathComputedStyle,
        ctx: Ctx,
    ) -> Box_<T> {
        let base_properties = self.embellished_properties(base, ctx.form);

        // Movable limits become scripts in compact (inline) style.
        if base_properties.is_some_and(|p| p.movablelimits)
            && style.math_style == MathStyle::Compact
        {
            return self.layout_scripts(node, base, under, over, style, ctx);
        }

        let base_is_largeop = base_properties.is_some_and(|p| p.largeop);
        let base_is_stretchy = base_properties.is_some_and(|p| p.stretchy);
        let over_is_accent = self.is_accent(node, "accent", over);
        let under_is_accent = self.is_accent(node, "accentunder", under);

        let script_ctx = Ctx::plain(Form::Postfix);
        // (node, context, is accent)
        let over_ctx = Ctx {
            accent_over: over_is_accent,
            over_script: true,
            ..script_ctx
        };
        let under_ctx = Ctx {
            accent_under: under_is_accent,
            under_script: true,
            ..script_ctx
        };
        // Over and under a base, whether an operator stretches is decided by the mark it is, when
        // the markup does not say (see `marks`): a line (`\overline`, `\underline`) spans its base
        // even when the MathML does not mark it stretchy, and it must not be laid out on its own
        // first, or its glyph width would become the width to stretch to.
        let is_stretchy = |engine: &Self, slot: &(Option<T::NodeId>, Ctx, bool)| {
            let (node, ctx, _) = *slot;
            node.is_some_and(|n| match engine.core_operator(n) {
                Some(op) if ctx.over_script || ctx.under_script => {
                    engine.script_stretchy(op, ctx.form)
                }
                Some(op) => engine.operator_properties(op, ctx.form).stretchy,
                None => false,
            })
        };

        // A line is a rule: it is placed like the one of `\overline` and `\underline`, at the
        // font's OverbarVerticalGap and UnderbarVerticalGap from the base, whatever the base, not
        // like an accent, which gets its gap from the shape of its glyph (the bar glyphs of STIX
        // Two Math float higher the larger they are, and the rule would sit 100 units closer to
        // the base).
        let over_is_bar = over_is_accent && self.is_line_script(over, over_ctx.form);
        let under_is_bar = under_is_accent && self.is_line_script(under, under_ctx.form);

        // Under an accent (`\hat{i}`, `\vec{𝐣}`), a soft-dotted letter loses its dot: the font's
        // `dtls` feature maps i, j and their mathematical forms to dotless glyphs, which Unicode
        // encodes only for the italic ones (U+1D6A4, U+1D6A5). This is beyond MathML Core, which
        // does not mention dotless forms. A rule over the base (`\overline{i}`) keeps the dot, as in
        // TeX. Every other accent replaces the dot, a dot accent too: `\dot{i}` looks like a
        // plain `i`, and `\hat{\dot{𝐢}}` is the bold i with a hat over its dot (Unicode has no
        // bold ı to write it with). Only a base of a single character is affected
        // (see `layout_text`); the context passes through an `mrow` with one child, but a letter
        // in a longer base keeps its dot.
        let base_ctx = Ctx {
            dotless: over_is_accent && !over_is_bar,
            ..Self::base_ctx(ctx)
        };
        let slots = [
            (Some(base), base_ctx, false),
            (over, over_ctx, over_is_accent),
            (under, under_ctx, under_is_accent),
        ];

        // First the non-stretchy parts, then stretch the others to their widest.
        let mut boxes: [Option<Box_<T>>; 3] = [None, None, None];
        for (i, slot) in slots.iter().enumerate() {
            if !is_stretchy(self, slot) {
                boxes[i] = slot.0.map(|n| self.layout_node(n, slot.1));
            }
        }
        // MathML Core 3.4.2.2: the target is the largest inline size of the margin boxes.
        let mut max_width = boxes
            .iter()
            .flatten()
            .map(|b| b.metrics.advance)
            .fold(0.0, f32::max);
        if let Some(stretch) = ctx.stretch {
            max_width = max_width.max(stretch.width);
        }
        // LuaTeX sizes a spanning mark to the packed width of its base. For a compound
        // base this includes the final glyph's italic correction, which can determine
        // whether the accent uses a prebuilt glyph or an assembly. Keep MathML row
        // advances unchanged and pass the corrected width to accent sizing.
        let tex_accent_width = boxes[0]
            .as_ref()
            .filter(|base| !base.is_single_glyph())
            .map_or(0.0, |base| {
                base.metrics.advance + base.metrics.italic_correction
            });
        let mut stretch_ctxs = [slots[0].1, slots[1].1, slots[2].1];
        for (i, slot) in slots.iter().enumerate() {
            let mut stretch = slot.1.stretch.unwrap_or_default();
            // An accent belongs to its base and is sized to it alone (as in TeX), not to the
            // widest of the base and the other script, as MathML Core has it: a hat over `x`
            // in an `munderover` with a long underscript is the hat over `x`. The base was laid
            // out before the scripts (it is the first slot).
            stretch.width = match &boxes[0] {
                Some(base) if slot.2 => base
                    .metrics
                    .advance
                    .max(ctx.stretch.map_or(0.0, |s| s.width)),
                _ => max_width,
            };
            stretch_ctxs[i] = Ctx {
                stretch: Some(stretch),
                tex_accent_width: if slot.1.accent_over || slot.1.under_script {
                    tex_accent_width
                } else {
                    0.0
                },
                ..slot.1
            };
            if is_stretchy(self, slot) {
                boxes[i] = slot.0.map(|n| self.layout_node(n, stretch_ctxs[i]));
            }
        }

        let [nucleus, over_box, under_box] = boxes;
        let mut nucleus = nucleus.expect("the base is always laid out");
        // TeX packs a large operator with its italic correction before centering its limits.
        // The limits still shift in opposite directions by half the correction.
        if base_is_largeop
            && ((over_box.is_some() && !over_is_accent)
                || (under_box.is_some() && !under_is_accent))
        {
            nucleus.metrics.advance += nucleus.metrics.italic_correction;
        }
        let mut base = BaseAnchor {
            center: nucleus.origin.x + nucleus.metrics.advance / 2.0,
            italic_correction: nucleus.metrics.italic_correction,
        };
        let font = self.font(node, style);

        if let Some(mut over_box) = over_box {
            // Use flattened accents over tall bases. The overscript is laid out a second time
            // for it, since it was needed once to size the base. That doubles the work at every
            // level of an overscript that nests such accents (`<mover><mo>⏞</mo><mover>…`), 2^n
            // for n levels, so a layout that is itself a repeat does not repeat again: its own
            // nested accents keep the regular glyphs. The work is quadratic at worst.
            if over_is_accent
                && !self.in_flat_relayout
                && nucleus.metrics.ascent >= font.constant(MathConstant::FlattenedAccentBaseHeight)
            {
                let flat_ctx = Ctx {
                    flat_accent: true,
                    ..stretch_ctxs[1]
                };
                self.in_flat_relayout = true;
                over_box = self.layout_node(over.expect("over box exists"), flat_ctx);
                self.in_flat_relayout = false;
            }
            nucleus = self.attach_under_over(
                node,
                style,
                over_box,
                nucleus,
                &mut base,
                true,
                over_is_accent,
                over_is_bar,
                base_is_largeop,
                base_is_stretchy,
            );
        }
        if let Some(under_box) = under_box {
            nucleus = self.attach_under_over(
                node,
                style,
                under_box,
                nucleus,
                &mut base,
                false,
                under_is_accent,
                under_is_bar,
                base_is_largeop,
                base_is_stretchy,
            );
        }
        // Pack an accented base with its trailing correction after placing the marks.
        // The enclosing row must not add the same correction again.
        nucleus.metrics.advance += nucleus.metrics.italic_correction;
        nucleus.metrics.italic_correction = 0.0;
        nucleus
    }

    #[allow(clippy::too_many_arguments)]
    fn attach_under_over(
        &self,
        node: T::NodeId,
        style: &MathComputedStyle,
        mut attachment: Box_<T>,
        mut nucleus: Box_<T>,
        base: &mut BaseAnchor,
        as_over: bool,
        as_accent: bool,
        as_bar_rule: bool,
        nucleus_is_largeop: bool,
        nucleus_is_stretchy: bool,
    ) -> Box_<T> {
        let font = self.font(node, style);
        let constant = |c| font.constant(c);
        // (an accent that is a bar is placed like an overbar or underbar, not like an accent)
        let placed_as_accent = as_accent && !as_bar_rule;
        let mut gap = 0.0;
        let mut shift = 0.0;
        // A script that is neither an accent nor a rule is a limit, over or under whatever base,
        // as in TeX, where `\lim`, `\overset`, `\underset`, `\stackrel` and the labels of
        // `\overbrace` and `\underbrace` are all limits of an operator (The TeXbook, Appendix G,
        // rule 13a). MathML Core gives the limit gaps only to the scripts of a large operator, and
        // to the others the gaps of `\overline` and `\underline`, which are for a thin rule and
        // too tight for a script (Latin Modern Math: 120 units, against 200 above and 167 below).
        // A stretchy base (the arrow of `\xrightarrow`) keeps its own gaps.
        let as_limit = !nucleus_is_stretchy && !placed_as_accent && !as_bar_rule;
        if nucleus_is_largeop || as_limit {
            if as_over {
                gap = constant(MathConstant::UpperLimitGapMin);
                shift = constant(MathConstant::UpperLimitBaselineRiseMin) + nucleus.metrics.ascent;
            } else {
                gap = constant(MathConstant::LowerLimitGapMin);
                shift = constant(MathConstant::LowerLimitBaselineDropMin) + nucleus.metrics.descent;
            }
        } else if nucleus_is_stretchy {
            if as_over {
                gap = constant(MathConstant::StretchStackGapBelowMin);
                shift = constant(MathConstant::StretchStackTopShiftUp);
            } else {
                gap = constant(MathConstant::StretchStackGapAboveMin);
                shift = constant(MathConstant::StretchStackBottomShiftDown);
            }
        } else if !placed_as_accent {
            gap = if as_over {
                constant(MathConstant::OverbarVerticalGap)
            } else {
                constant(MathConstant::UnderbarVerticalGap)
            };
            // (the baseline of a script is raised by at least `gap`; the rule of a bar has its
            // baseline far from its bottom edge and is placed by that edge alone)
            shift = if as_bar_rule { f32::NEG_INFINITY } else { gap };
        }

        let baseline_offset = if placed_as_accent {
            if as_over {
                let accent_base_height = constant(MathConstant::AccentBaseHeight);
                if attachment.is_tex_top_accent() {
                    // TeX aligns the baselines and lets the accent glyph supply the gap.
                    -(nucleus.metrics.ascent - accent_base_height).max(0.0)
                } else if nucleus_is_largeop {
                    -shift.max(nucleus.metrics.ascent + gap + attachment.metrics.descent)
                } else if nucleus_is_stretchy {
                    -nucleus.metrics.ascent - shift.max(gap + attachment.metrics.descent)
                } else {
                    // MathML Core 3.4.2.4 positions arbitrary accents by their bottom edge.
                    -nucleus.metrics.ascent.max(accent_base_height) - attachment.metrics.descent
                }
            } else {
                // A combining mark below hangs from its baseline, which goes at the bottom of the
                // base. Any other glyph (an arrow without a combining form below, such as U+21B7,
                // or a font's .notdef) has ink above its baseline, and is placed by its top edge.
                nucleus.metrics.descent + attachment.metrics.ascent.max(0.0)
            }
        } else if as_over {
            -shift.max(nucleus.metrics.ascent + gap + attachment.metrics.descent)
        } else {
            shift.max(nucleus.metrics.descent + gap + attachment.metrics.ascent)
        };
        attachment.origin.y = nucleus.origin.y + baseline_offset;

        // centering
        let center_difference = if placed_as_accent && as_over {
            // Accent assemblies account for the corrected width during stretching.
            let center_adjustment = if attachment.is_tex_top_accent()
                && attachment.is_single_glyph()
                && !nucleus.is_single_glyph()
            {
                base.italic_correction / 2.0
            } else {
                0.0
            };
            (nucleus.origin.x + nucleus.metrics.top_accent_attachment + center_adjustment)
                - (attachment.origin.x + attachment.metrics.top_accent_attachment)
        } else {
            // by margin boxes (MathML Core 3.4.2, and TeX), on the base as it was before any script
            // was attached
            let center_adjustment = if placed_as_accent && !nucleus.is_single_glyph() {
                base.italic_correction / 2.0
            } else {
                0.0
            };
            base.center + center_adjustment
                - (attachment.origin.x + attachment.metrics.advance / 2.0)
        };
        if center_difference < 0.0 && !as_accent {
            nucleus.origin.x -= center_difference;
            base.center -= center_difference;
        } else {
            attachment.origin.x += center_difference;
        }

        // italic correction of large operators: limits follow the slant, the one above to the right
        // and the one below to the left, each by half of the correction of the base itself (not of
        // what the other script has made of it)
        if nucleus_is_largeop {
            let half_italic = base.italic_correction / 2.0;
            attachment.origin.x += if as_over { half_italic } else { -half_italic };
        }

        let advance = if as_accent {
            nucleus.metrics.advance
        } else {
            (nucleus.origin.x + nucleus.metrics.advance)
                .max(attachment.origin.x + attachment.metrics.advance)
        };
        let italic_correction = if as_accent {
            nucleus.metrics.italic_correction
        } else {
            0.0
        };
        let top_accent_attachment = if as_over {
            attachment.origin.x + attachment.metrics.top_accent_attachment
        } else {
            nucleus.origin.x + nucleus.metrics.top_accent_attachment
        };

        let accented_character = as_over
            && placed_as_accent
            && attachment.is_tex_top_accent()
            && attachment.is_single_glyph()
            && nucleus.is_superscript_character()
            && !nucleus_is_largeop
            && !nucleus_is_stretchy;
        let mut result = LBox::boxes(vec![nucleus, attachment]);
        result.accented_character = accented_character;
        result.metrics = Metrics {
            advance,
            italic_correction,
            top_accent_attachment,
            ..result.metrics
        };
        result
    }
}

/// Where the base of an under/over construct is, for the scripts to centre on it. `<munderover>`
/// attaches its two scripts one after the other, and the second sees the first script's box
/// around the base; this keeps what has to come from the base itself.
struct BaseAnchor {
    /// The middle of the base's margin box, in the coordinates of the box the scripts are added to.
    center: f32,
    /// The italic correction of the base.
    italic_correction: f32,
}
