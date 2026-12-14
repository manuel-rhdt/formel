//! Rows (`<mrow>` and mrow-like elements), tokens, operators and spaces.

use super::fallback;
use super::lbox::{LBox, ScaledFont};
use super::marks::{self, Mark, MarkKind};
use super::operator::OperatorProperties;
use super::{Box_, Ctx, Engine, StretchSize};
use crate::host::{
    Form, GlyphCode, MathComputedStyle, MathConstant, MathElement, MathFont, MathGlyph,
    MathLayoutHost, MathStyle, ShapeOptions, SizeVariants, Vector,
};

impl<'t, T: MathLayoutHost> Engine<'t, T> {
    /// Lays out `children` of `node` horizontally (MathML Core 3.3.1), with operator spacing and
    /// stretching of stretchy operators to the height of the row.
    pub(crate) fn layout_row(
        &mut self,
        node: T::NodeId,
        children: &[T::NodeId],
        ctx: Ctx,
    ) -> Box_<T> {
        // If this row is an embellished operator, its core child takes the row's place for
        // operator form and stretch size.
        let core_child = self.embellished_row_child(node);

        let in_flow: Vec<usize> = (0..children.len())
            .filter(|&i| !self.is_space_like(children[i]))
            .collect();
        let child_ctxs: Vec<Ctx> = children
            .iter()
            .enumerate()
            .map(|(i, &child)| {
                let form = if Some(child) == core_child {
                    ctx.form
                } else if self.follows_implicit_function_application(children, i) {
                    // TeX: a binary operator after an operator name is a sign (see `function`)
                    Form::Prefix
                } else if in_flow.len() > 1 && in_flow.first() == Some(&i) {
                    Form::Prefix
                } else if in_flow.len() > 1 && in_flow.last() == Some(&i) {
                    Form::Postfix
                } else {
                    Form::Infix
                };
                Ctx {
                    stretch: None,
                    form,
                    ..ctx
                }
            })
            .collect();
        let properties: Vec<Option<OperatorProperties>> = children
            .iter()
            .zip(&child_ctxs)
            .map(|(&child, child_ctx)| self.embellished_properties(child, child_ctx.form))
            .collect();

        // Lay out the non-stretchy children first; the stretchy ones then cover their height.
        let is_stretchy = |i: usize| properties[i].is_some_and(|p| p.stretchy);
        let mut boxes: Vec<Option<Box_<T>>> = (0..children.len()).map(|_| None).collect();
        for i in (0..children.len()).filter(|&i| !is_stretchy(i)) {
            boxes[i] = Some(self.layout_node(children[i], child_ctxs[i]));
        }
        let laid_out = || boxes.iter().flatten();
        let row_stretch = StretchSize {
            width: 0.0,
            ascent: laid_out().map(|b| b.metrics.ascent).fold(0.0, f32::max),
            descent: laid_out().map(|b| b.metrics.descent).fold(0.0, f32::max),
        };
        for i in (0..children.len()).filter(|&i| is_stretchy(i)) {
            let stretch = match ctx.stretch {
                Some(outer) if Some(children[i]) == core_child => outer,
                _ => row_stretch,
            };
            let child_ctx = Ctx {
                stretch: Some(stretch),
                ..child_ctxs[i]
            };
            boxes[i] = Some(self.layout_node(children[i], child_ctx));
        }

        // A row that is itself an embellished operator gets its spacing from its parent, so it
        // adds none around its core (MathML Core 3.3.1.2). `<math>` and other rows that are not
        // embellished operators space their only operator themselves.
        let spaced_by_parent = self.core_operator(node).and(core_child);
        let function_spaces = self.function_application_spaces(children);
        let mut cursor = 0.0;
        let mut previous_italic_correction = 0.0;
        // Keep the actual pen positions, including suppressed script spacing and
        // authored overrides, only for the row selected by prepare_math.
        let mut cursors = self
            .breaks
            .as_ref()
            .filter(|d| d.row == node)
            .map(|_| Vec::with_capacity(children.len()));
        let mut row = Vec::with_capacity(children.len());
        for (i, child_box) in boxes.into_iter().enumerate() {
            let mut child_box = child_box.expect("every child was laid out");
            let (lspace, rspace) = match properties[i] {
                _ if spaced_by_parent == Some(children[i]) => (0.0, 0.0),
                Some(p) if self.applies_operator_spacing(children[i]) => (p.lspace, p.rspace),
                Some(_) => self.explicit_operator_spacing(children[i]),
                None => (0.0, 0.0),
            };
            cursor += function_spaces[i] + lspace;
            let is_operator = properties[i].is_some();
            // Like TeX, keep the preceding correction even before a glyph with its own.
            // A positive-width spacer supplies its own gap. Empty mspace placeholders
            // used to control operator form still follow the normal rule.
            let has_explicit_space = self.element(children[i]) == Some(MathElement::Mspace)
                && child_box.metrics.advance > 0.0;
            // Function application supplies its own spacing, even when that spacing is zero.
            let is_apply_function =
                is_operator && self.function_application(children[i]) == Some(children[i]);
            if !has_explicit_space && !is_apply_function {
                cursor += previous_italic_correction;
            }
            child_box.origin.x = cursor;
            cursor += child_box.metrics.advance + rspace;
            if let Some(ends) = &mut cursors {
                ends.push(cursor);
            }
            // Operator correction is reserved for attached scripts.
            previous_italic_correction = if rspace == 0.0 && !is_operator {
                child_box.metrics.italic_correction
            } else {
                0.0
            };
            row.push(child_box);
        }

        if let Some(ends) = cursors {
            let points = self.discover_breaks(children, &properties, &row, &ends, row_stretch);
            self.breaks.as_mut().unwrap().points = points.unwrap_or_default();
        }
        let mut row_box = LBox::boxes(row);
        if self.element(node) == Some(MathElement::Math) {
            // Pack the final correction into the equation width at the math boundary.
            cursor += previous_italic_correction;
            row_box.metrics.italic_correction = 0.0;
        } else if core_child.is_none() {
            // A plain row propagates only correction available for spacing. An embellished
            // operator can still pass its own correction through to attached scripts.
            row_box.metrics.italic_correction = previous_italic_correction;
        }
        row_box.metrics.advance = row_box.metrics.advance.max(cursor);
        row_box
    }

    /// Operators get the lspace/rspace of the operator dictionary except in scripts
    /// (`math-depth` > 0), as in TeX, where the spaces of binary operators and relations vanish
    /// in scripts. Explicit `lspace`/`rspace` attributes apply everywhere (see
    /// [`explicit_operator_spacing`](Self::explicit_operator_spacing)).
    fn applies_operator_spacing(&self, embellished_op: T::NodeId) -> bool {
        self.tree.style(embellished_op).math_depth <= 0
    }

    /// The `lspace` and `rspace` attributes of the core operator of `embellished_op` (0 where
    /// absent). In scripts, these are the only spacing an operator gets: a converter that writes
    /// them means them (math-core writes the thin space after `\sin` in `x_{\sin x}` this way,
    /// and TeX keeps that space in scripts).
    fn explicit_operator_spacing(&self, embellished_op: T::NodeId) -> (f32, f32) {
        let Some(op) = self.core_operator(embellished_op) else {
            return (0.0, 0.0);
        };
        let overrides = self.tree.operator_overrides(op);
        (
            overrides.lspace.unwrap_or(0.0),
            overrides.rspace.unwrap_or(0.0),
        )
    }

    pub(crate) fn layout_text(
        &mut self,
        node: T::NodeId,
        text: &str,
        style: &MathComputedStyle,
        ctx: Ctx,
    ) -> Box_<T> {
        let font = self.font(node, style);
        let options = ShapeOptions {
            // A letter loses its dot when an accent sits on it, not when the accent spans a longer
            // base: `\widehat{ij}` and `\hat` over an `<mi>min</mi>` keep their dots, as in TeX.
            // Which letters have a dot to lose is the font's business: `dtls` maps only those.
            dotless: ctx.dotless && text.chars().nth(1).is_none(),
            ..Self::shape_options(style, ctx)
        };
        let mut text = std::borrow::Cow::Borrowed(text);
        let mut glyphs = font.font.shape(&text, options);
        if glyphs.iter().any(|g| g.glyph_code == 0) {
            if let Some(substituted) = fallback::substitute_missing(&font.font, &text, options) {
                glyphs = font.font.shape(&substituted, options);
                text = substituted.into();
            }
        }
        give_leading_mark_width(&mut glyphs);
        if self.element(node) == Some(MathElement::Mi) && glyphs.len() > 1 {
            // Pack multi-glyph identifiers like TeX math letters, including the final
            // correction. Add it after each cluster so attached marks move with their base.
            for cluster in glyphs.chunk_by_mut(|a, b| a.cluster == b.cluster) {
                let correction: i32 = cluster
                    .iter()
                    .filter(|glyph| glyph.advance_width > 0)
                    .map(|glyph| glyph.italic_correction)
                    .sum();
                if let Some(last) = cluster.last_mut() {
                    last.advance_width += correction;
                }
            }
        }
        let mut layout = LBox::glyphs(font.run_from_shaped(node, glyphs));
        layout.tex_top_accent = ctx.accent_over && is_tex_top_accent(&text);
        layout
    }

    pub(crate) fn layout_space(&mut self, node: T::NodeId, style: &MathComputedStyle) -> Box_<T> {
        let length = |name| {
            self.tree
                .attribute(node, name)
                .and_then(|value| self.math_length(node, &value, style))
                .unwrap_or(0.0)
        };
        LBox::empty(length("width"), length("height"), length("depth"))
    }

    pub(crate) fn layout_operator(
        &mut self,
        node: T::NodeId,
        style: &MathComputedStyle,
        ctx: Ctx,
    ) -> Box_<T> {
        let properties = self.operator_properties(node, ctx.form);
        let text = self.tree.text(node).unwrap_or_default().into_owned();
        let font = self.font(node, style);
        // Over and under a base, an operator is a mark, and what kind of mark it is decides
        // whether it stretches, what is drawn and how it covers the base (see `marks`).
        let script = ctx.over_script || ctx.under_script;
        let stretchy = if script {
            self.script_stretchy(node, ctx.form)
        } else {
            properties.stretchy
        };
        let kind = if !script {
            None
        } else if marks::is_line(&text, stretchy) {
            Some(MarkKind::Line)
        } else {
            marks::mark_of(&text).map(|mark| mark.kind)
        };
        let stretched =
            stretchy && script && ctx.stretch.is_some_and(|stretch| stretch.width > 0.0);
        let text = match marks::mark_of(&text) {
            Some(mark) if script => self.mark_text(&font, &text, mark, kind, style, ctx, stretched),
            _ => text,
        };
        let axis_height = font.constant(MathConstant::AxisHeight);

        match ctx.stretch {
            Some(stretch) if stretchy => {
                let needed_height = if properties.symmetric {
                    (stretch.ascent - axis_height).max(axis_height + stretch.descent) * 2.0
                } else {
                    stretch.ascent + stretch.descent
                };
                let mut needed_height = needed_height;
                // MathML Core 3.2.4.3: percentages are relative to the height of the glyph
                let overrides = self.tree.operator_overrides(node);
                let glyph_height = || {
                    let shaped = font.font.shape(&text, Self::shape_options(style, ctx));
                    shaped
                        .first()
                        .map_or(0.0, |g| g.extents.height() as f32 * font.scale)
                };
                let minsize = properties
                    .minsize
                    .or_else(|| overrides.minsize_fraction.map(|f| f * glyph_height()));
                let maxsize = properties
                    .maxsize
                    .or_else(|| overrides.maxsize_fraction.map(|f| f * glyph_height()));
                if let Some(min) = minsize {
                    needed_height = needed_height.max(min);
                }
                if let Some(max) = maxsize {
                    needed_height = needed_height.min(max.max(minsize.unwrap_or(0.0)));
                }
                // TeX's tolerance for delimiters (The TeXbook, Appendix G, rule 19, with plain TeX's
                // \delimiterfactor=901 and \delimitershortfall=5pt): a delimiter may fall short of
                // the size it should cover by 9.9%, but by no more than 0.5em. MathML Core takes
                // the smallest variant that covers the size; we deliberately follow TeX. Fonts draw
                // their variants just under round sizes (Latin Modern's parentheses are 1195, 1793,
                // 2393 and 2991 units for \big to \Bigg at 1.2, 1.8, 2.4 and 3 em), so the Core
                // rule takes one variant larger than TeX, for \big as well as for \left( … \right)
                // around a fraction. (TeX's shortfall is 5pt whatever the style; here it is 0.5em of
                // the operator's own font size, which is the same at the size of the text.)
                let shortfall = 0.5 * style.font_size;
                needed_height = (needed_height * 0.901).max(needed_height - shortfall);
                self.layout_stretchy(
                    node,
                    &text,
                    style,
                    ctx,
                    needed_height.max(0.0),
                    stretch.width,
                    stretch,
                    properties.symmetric,
                    kind,
                )
            }
            _ if properties.largeop && style.math_style == MathStyle::Normal => {
                // Use the font's DisplayOperatorMinHeight. Only if the font does not provide a
                // usable value, scale the base glyph by sqrt(2).
                let mut min_height = font.constant(MathConstant::DisplayOperatorMinHeight);
                if min_height <= 0.0 {
                    let base = self.layout_text(
                        node,
                        &text,
                        style,
                        Ctx {
                            flat_accent: false,
                            ..ctx
                        },
                    );
                    min_height = base.metrics.height() * std::f32::consts::SQRT_2;
                }
                self.layout_stretchy(
                    node,
                    &text,
                    style,
                    ctx,
                    min_height.max(0.0),
                    0.0,
                    StretchSize::default(),
                    true,
                    None,
                )
            }
            _ => self.layout_text(node, &text, style, ctx),
        }
    }

    /// The text to draw for a mark over or under a base. Fonts draw the spacing forms of the
    /// diacritics (`^`, `~`, `¯`, `´`, `˙`, ...) and the arrows in their place on the line, not
    /// as marks over a base, so they are replaced by their combining forms. Those have the right
    /// shapes, sit higher (in Latin Modern Math `\u{304}` is 20 units above `¯`, `\u{301}` 35
    /// above `´`), and have the wide variants for stretching. The form is chosen by the mark, not
    /// by its encoding, so `~`, U+02DC and U+0303 draw alike.
    ///
    /// Lines become the combining line on the side of the base they are drawn on: U+0305
    /// COMBINING OVERLINE above and U+0332 COMBINING LOW LINE below, as in the combining
    /// character equivalences of MathML Core. (A line is drawn as a rule when it stretches, and
    /// this glyph only gives the rule its position.)
    ///
    /// Only in the role of a mark, as an accent or stretched (see `marks`), is a character
    /// replaced; otherwise it is drawn as written. In the role, a diacritic takes its combining
    /// form whatever its encoding (`^`, U+02C6, U+0302). An arrow that is an accent and does not
    /// stretch is the vector accent (TeX's `\vec` is U+20D7); stretched, it is the combining
    /// arrow if the font can stretch that (unicode-math's `\overrightarrow` is assembled from
    /// U+20D7's parts), and else stays as written.
    #[allow(clippy::too_many_arguments)]
    fn mark_text(
        &self,
        font: &ScaledFont<T::Font>,
        text: &str,
        mark: Mark,
        kind: Option<MarkKind>,
        style: &MathComputedStyle,
        ctx: Ctx,
        stretched: bool,
    ) -> String {
        let accent = ctx.accent_over || ctx.accent_under;
        let form = if ctx.under_script {
            mark.under
        } else {
            Some(mark.over)
        };
        // (a character is the mark only as an accent or stretched, see `marks`)
        let in_role = stretched || accent;
        let replacement = match kind {
            _ if !in_role => None,
            Some(MarkKind::Line) => Some(if ctx.under_script {
                '\u{332}'
            } else {
                '\u{305}'
            }),
            Some(MarkKind::Diacritic) => form,
            Some(MarkKind::Spanning) if stretched => form
                .filter(|&form| self.stretches_horizontally(font, &form.to_string(), style, ctx)),
            Some(MarkKind::Spanning) => form,
            None => None,
        };
        match replacement {
            Some(replacement) if replacement.to_string() != text.trim() => {
                self.if_drawable(font, replacement, text, style, ctx)
            }
            _ => text.to_owned(),
        }
    }

    /// Whether `text` is a single glyph that the font can stretch horizontally.
    fn stretches_horizontally(
        &self,
        font: &ScaledFont<T::Font>,
        text: &str,
        style: &MathComputedStyle,
        ctx: Ctx,
    ) -> bool {
        let options = Self::shape_options(style, ctx);
        [
            options,
            ShapeOptions {
                script_level: 0,
                ..options
            },
        ]
        .into_iter()
        .any(|options| match font.font.shape(text, options).as_slice() {
            [glyph] => glyph.glyph_code != 0 && font.font.is_stretchable(glyph.glyph_code, true),
            _ => false,
        })
    }

    /// `replacement` if the font has a glyph for it, else `text` unchanged.
    fn if_drawable(
        &self,
        font: &ScaledFont<T::Font>,
        replacement: char,
        text: &str,
        style: &MathComputedStyle,
        ctx: Ctx,
    ) -> String {
        let replacement = replacement.to_string();
        let glyphs = font
            .font
            .shape(&replacement, Self::shape_options(style, ctx));
        match glyphs.as_slice() {
            [glyph] if glyph.glyph_code != 0 => replacement,
            _ => text.to_owned(),
        }
    }

    /// The variant of a stretchy accent as TeX chooses it (The TeXbook, Appendix G, rule 12, and
    /// LuaTeX for OpenType fonts): the largest of the glyph and its size variants that is no wider
    /// than the base, so an accent never sticks out beyond a base it could fit. MathML Core instead
    /// takes the smallest variant that covers the base, so a wide hat over a single letter is wider
    /// than the letter, and over a few letters it overshoots by up to one variant. We deliberately
    /// follow TeX here, also for the glyphs that have a glyph assembly: the sizes of a font are a
    /// ladder (STIX Two Math's arrow: 0.44, 0.89, 1.34, ... em), and the next rung over a base that
    /// is a little wider than one is up to twice as wide as the base.
    ///
    /// `None` leaves the choice to [`stretch`](crate::host::MathFont::stretch): when no variant is
    /// wider than the base (then the base is wider than all of them, and the stretch is the
    /// largest variant, or an assembly of the parts that is as wide as the base), or when the font
    /// does not report its variants.
    fn tex_accent_variant(
        &self,
        font: &ScaledFont<T::Font>,
        glyph: GlyphCode,
        target: i32,
        options: ShapeOptions,
    ) -> Option<TexAccent> {
        let SizeVariants { variants, .. } = font.font.size_variants(glyph, true);
        if !variants.iter().any(|&(_, advance)| advance > target) {
            return None;
        }
        Some(
            match variants
                .iter()
                .rev()
                .find(|&&(_, advance)| advance <= target)
            {
                Some(&(variant, _)) if variant != glyph => {
                    TexAccent::Variant(font.font.glyph(variant, options))
                }
                _ => TexAccent::Base,
            },
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn layout_stretchy(
        &mut self,
        node: T::NodeId,
        text: &str,
        style: &MathComputedStyle,
        ctx: Ctx,
        needed_height: f32,
        needed_width: f32,
        stretch: StretchSize,
        symmetric: bool,
        kind: Option<MarkKind>,
    ) -> Box_<T> {
        let font = self.font(node, style);
        let unflat = Self::shape_options(
            style,
            Ctx {
                flat_accent: false,
                ..ctx
            },
        );
        let options = Self::shape_options(style, ctx);
        let mut text = std::borrow::Cow::Borrowed(text);
        let mut shaped = font.font.shape(&text, unflat);
        if shaped.iter().any(|g| g.glyph_code == 0) {
            if let Some(substituted) = fallback::substitute_missing(&font.font, &text, unflat) {
                shaped = font.font.shape(&substituted, unflat);
                text = substituted.into();
            }
        }
        // The script-style alternate of a glyph (`ssty`) is a glyph for small sizes, and fonts give
        // the stretch variants to the plain glyph (STIX Two Math's arrows): stretched across a
        // base, a script is the plain glyph's variants, at the size of the script.
        if needed_width > 0.0
            && shaped
                .first()
                .is_some_and(|g| !font.font.is_stretchable(g.glyph_code, true))
        {
            let plain = font.font.shape(
                &text,
                ShapeOptions {
                    script_level: 0,
                    ..unflat
                },
            );
            if plain
                .first()
                .is_some_and(|g| font.font.is_stretchable(g.glyph_code, true))
            {
                shaped = plain;
            }
        }
        let Some(&base) = shaped.first() else {
            return LBox::empty(0.0, 0.0, 0.0);
        };
        let base_glyph = base.glyph_code;

        if needed_width > 0.0 {
            // A bar is a rule of the width of the base, as in TeX (`\overline` is a rule). The size
            // variants of a bar make a ladder, and the smallest rung that covers the base is up to
            // twice as wide as it (the bars of STIX Two Math over one letter), while the largest one
            // that does not is shorter than the base: a rule is as wide as the base, in every font.
            // Its thickness is the one the font gives the rules over and under a base
            // (`OverbarRuleThickness`, `UnderbarRuleThickness`), as for the fraction bars and the
            // radical rules, not that of the bar glyph, which can be thinner (STIX Two Math: 47 to
            // 55 units against 68). The edge that faces the base stays where the glyph has it, so
            // that the gap to the base is the same and the rule grows away from it.
            let line = match kind {
                Some(kind) => kind == MarkKind::Line,
                None => fallback::is_bar(&text),
            };
            if line && base_glyph != 0 {
                let ascent = base.extents.ascent as f32 * font.scale;
                let descent = base.extents.descent as f32 * font.scale;
                let thickness = font.constant(if ctx.under_script {
                    MathConstant::UnderbarRuleThickness
                } else {
                    MathConstant::OverbarRuleThickness
                });
                // (a font without the constant keeps the thickness of the glyph)
                let thickness = if thickness > 0.0 {
                    thickness
                } else {
                    ascent + descent
                };
                // the height of the centre of the rule above the baseline
                let centre = if ctx.under_script {
                    ascent - thickness / 2.0
                } else {
                    thickness / 2.0 - descent
                };
                let mut bar = LBox::rule(needed_width, thickness).shifted_down(-centre);
                // TeX's `\overline` and `\underline` reach the font's extra ascender and descender
                // beyond the rule (OverbarExtraAscender, UnderbarExtraDescender)
                if ctx.under_script {
                    bar.metrics.descent += font.constant(MathConstant::UnderbarExtraDescender);
                } else {
                    bar.metrics.ascent += font.constant(MathConstant::OverbarExtraAscender);
                }
                return bar;
            }
            let tex_top_accent = ctx.accent_over && is_tex_top_accent(&text);
            let target_width = if tex_top_accent || ctx.under_script {
                needed_width.max(ctx.tex_accent_width)
            } else {
                needed_width
            };
            let target = font.units(target_width);
            // Over and under a base, every mark stretches by TeX's rule (see `tex_accent_variant`):
            // fonts draw their ladders of variants for it. A stretched base (the arrow of
            // `\xrightarrow` under a label) covers what is over and under it instead.
            if ctx.over_script || ctx.under_script {
                match self.tex_accent_variant(&font, base_glyph, target, options) {
                    Some(TexAccent::Base) => return self.layout_text(node, &text, style, ctx),
                    Some(TexAccent::Variant(glyph)) => {
                        let mut accent =
                            LBox::glyphs(font.run(node, vec![(Vector::default(), glyph)]));
                        accent.metrics.italic_correction =
                            glyph.italic_correction as f32 * font.scale;
                        accent.tex_top_accent = tex_top_accent;
                        return accent;
                    }
                    None => {}
                }
            }
            if font.font.is_stretchable(base_glyph, true) {
                let glyph = base_glyph;
                let (parts, italic_correction) = font
                    .font
                    .stretch_with_italic_correction(glyph, true, target, options);
                let mut stretched = LBox::glyphs(font.run(node, parts));
                stretched.metrics.italic_correction = italic_correction as f32 * font.scale;
                stretched.tex_top_accent = tex_top_accent;
                if stretched.metrics.advance > needed_width {
                    // Align a glyph stretched past the MathML base to the center of the
                    // corrected TeX width, leaving the base's own attachment point intact.
                    stretched.metrics.top_accent_attachment -= (target_width - needed_width) / 2.0;
                }
                return stretched;
            }
        }

        if needed_height > 0.0 && font.font.is_stretchable(base_glyph, false) {
            let (parts, italic_correction) = font.font.stretch_with_italic_correction(
                base_glyph,
                false,
                font.units(needed_height),
                options,
            );
            let mut stretched = LBox::glyphs(font.run(node, parts));
            stretched.metrics.italic_correction = italic_correction as f32 * font.scale;
            let m = stretched.metrics;
            let shift_down = if symmetric {
                // center on the math axis
                let axis_height = font.constant(MathConstant::AxisHeight);
                -((m.descent - m.ascent) / 2.0 + axis_height)
            } else {
                let excess_ascent = m.ascent - stretch.ascent;
                let excess_descent = m.descent - stretch.descent;
                (excess_ascent - excess_descent) / 2.0
            };
            return stretched.shifted_down(shift_down);
        }

        self.layout_text(node, &text, style, ctx)
    }
}

/// What [`tex_accent_variant`](Engine::tex_accent_variant) chose.
enum TexAccent {
    /// The accent glyph itself, as for a non-stretchy accent.
    Base,
    /// A size variant.
    Variant(MathGlyph),
}

/// unicode-math uses TeX top accent placement for mathaccent, mathaccentwide and mathover.
/// The mathover commands wrap the top accent in a math operator so it can carry limits.
/// https://github.com/latex3/unicode-math/blob/master/unicode-math-table.tex
fn is_tex_top_accent(text: &str) -> bool {
    let mut chars = text.chars();
    matches!(
        (chars.next(), chars.next()),
        (
            Some(
                '\u{300}'..='\u{30A}'
                | '\u{30C}'
                | '\u{310}'
                | '\u{312}'
                | '\u{315}'
                | '\u{31A}'
                | '\u{20D0}'..='\u{20D2}'
                | '\u{20D6}'
                | '\u{20D7}'
                | '\u{20DB}'
                | '\u{20DC}'
                | '\u{20E1}'
                | '\u{20E7}'
                | '\u{20E9}'
                | '\u{20F0}'
                | '\u{23B4}'
                | '\u{23DC}'
                | '\u{23DE}',
            ),
            None,
        )
    )
}

/// A combining mark with nothing before it to attach to (an accent drawn on its own, or the
/// fallback for a missing spacing accent) has no advance and its ink usually lies left of
/// its origin. Make it a spacing glyph: its ink starts at the origin and the advance covers it.
/// The top accent attachment moves with the ink, so accent placement is unchanged.
fn give_leading_mark_width(glyphs: &mut [MathGlyph]) {
    let Some(first) = glyphs.first_mut() else {
        return;
    };
    if first.advance_width != 0 || first.extents.width <= 0 {
        return;
    }
    let shift = -(first.offset.x + first.extents.left_side_bearing);
    first.offset.x += shift;
    first.top_accent_attachment += shift;
    first.advance_width = first.extents.width;
}
