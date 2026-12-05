//! The layout engine behind [`crate::host::layout_math`]. It runs the MathML layout algorithms
//! directly over a host tree.

mod enclose;
pub(crate) mod fallback;
mod fraction;
mod function;
mod lbox;
pub(crate) mod marks;
mod operator;
mod radical;
mod row;
mod scripts;
mod table;

use crate::host::{
    Edges, Form, Fragment, MathComputedStyle, MathElement, MathLayoutHost, MathTree, NodeKind,
    NodeLayout, Point, PositionedGlyph, Rect, ShapeOptions, Size, TokenSegment,
};

use self::lbox::{Content, LBox, Metrics, ScaledFont};
use crate::mathmlparser::{parse_math_length_with_ex, x_height_em};

/// Lays out the MathML subtree rooted at `root`, usually a `<math>` element.
///
/// [`MathLayoutHost::set_layout`] is called for every laid-out node, including `root`, whose
/// layout is also returned. `root`'s margins are ignored: placing the root box is the host's
/// job (e.g. as an atomic inline, or centered with `margin: auto` for `display: block math`).
pub fn layout_math<T: MathLayoutHost>(tree: &mut T, root: T::NodeId) -> NodeLayout {
    let mut engine = Engine { tree };
    let root_box = engine.layout_node_with_margin(root, Ctx::default(), false, None);
    let border_origin = Point::new(0.0, -root_box.metrics.ascent);
    engine
        .emit(
            root_box,
            Point::ZERO,
            border_origin,
            &mut Vec::new(),
            false,
            true,
        )
        .expect("the root box belongs to the root node")
}

/// The inline size (width of the border box) of `node`. Math content has no line breaks, so
/// this is both the min-content and the max-content size. Nothing is reported to
/// [`MathLayoutHost::set_layout`].
pub fn intrinsic_inline_size<T: MathLayoutHost>(tree: &mut T, node: T::NodeId) -> f32 {
    let mut engine = Engine { tree };
    engine
        .layout_node_with_margin(node, Ctx::default(), false, None)
        .metrics
        .advance
}

pub(crate) struct Engine<'t, T: MathLayoutHost> {
    pub(crate) tree: &'t mut T,
}

pub(crate) type Box_<T> = LBox<<T as MathTree>::NodeId>;

/// The size a stretchy operator should cover.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(crate) struct StretchSize {
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
}

/// Layout state passed from a parent to a child. It is not part of CSS: it carries
/// information from the surrounding layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Ctx {
    /// Target size if the node is (or embellishes) a stretchy operator.
    pub stretch: Option<StretchSize>,
    /// The node is the accent of an `<mover>` (not of an `<munder>`).
    pub accent_over: bool,
    /// The node is the accent of an `<munder>`.
    pub accent_under: bool,
    /// The node is the overscript of an `<mover>` or `<munderover>`, accent or not.
    pub over_script: bool,
    /// The node is the underscript of an `<munder>` or `<munderover>`, accent or not.
    pub under_script: bool,
    /// Use flattened accent glyphs.
    pub flat_accent: bool,
    /// The node is the base of an accent over it: soft-dotted letters lose their dot (`dtls`).
    pub dotless: bool,
    /// Width of a compound base including its trailing italic correction, for TeX accent sizing.
    pub tex_accent_width: f32,
    /// Default operator form, from the node's position among its siblings.
    pub form: Form,
}

impl Default for Ctx {
    fn default() -> Self {
        Ctx {
            stretch: None,
            accent_over: false,
            accent_under: false,
            over_script: false,
            under_script: false,
            flat_accent: false,
            dotless: false,
            tex_accent_width: 0.0,
            form: Form::Infix,
        }
    }
}

impl Ctx {
    /// The context for a child that is not on the path to an embellished operator's core.
    pub fn plain(form: Form) -> Self {
        Ctx {
            form,
            ..Ctx::default()
        }
    }
}

impl<'t, T: MathLayoutHost> Engine<'t, T> {
    pub(crate) fn children(&self, node: T::NodeId) -> Vec<T::NodeId> {
        self.tree.children(node).collect()
    }

    pub(crate) fn font(&self, node: T::NodeId, style: &MathComputedStyle) -> ScaledFont<T::Font> {
        ScaledFont::new(self.tree.font(node), style.font_size)
    }

    fn math_length(&self, node: T::NodeId, value: &str, style: &MathComputedStyle) -> Option<f32> {
        parse_math_length_with_ex(value, style, || x_height_em(&self.tree.font(node)))
    }

    pub(crate) fn shape_options(style: &MathComputedStyle, ctx: Ctx) -> ShapeOptions {
        ShapeOptions {
            script_level: style.math_depth.clamp(0, 2) as u8,
            flat_accent: ctx.flat_accent,
            // (set by `layout_text` alone, for a base of a single character)
            dotless: false,
            font_features: style.font_features,
        }
    }

    pub(crate) fn layout_node(&mut self, node: T::NodeId, ctx: Ctx) -> Box_<T> {
        self.layout_node_with_margin(node, ctx, true, None)
    }

    /// Lays out a table cell whose content box is at least `strut` (ascent, descent) tall, inside
    /// its padding, as TeX puts a strut into every cell of an alignment.
    pub(crate) fn layout_cell(&mut self, node: T::NodeId, strut: Option<(f32, f32)>) -> Box_<T> {
        self.layout_node_with_margin(node, Ctx::plain(Form::Infix), true, strut)
    }

    fn layout_node_with_margin(
        &mut self,
        node: T::NodeId,
        ctx: Ctx,
        include_margin: bool,
        strut: Option<(f32, f32)>,
    ) -> Box_<T> {
        let element = match self.tree.kind(node) {
            NodeKind::Math(element) => element,
            NodeKind::Foreign => {
                let metrics = self.tree.layout_foreign(node);
                let (min_ascent, min_descent) = strut.unwrap_or_default();
                let mut foreign = LBox::empty(
                    metrics.width,
                    metrics.ascent.max(min_ascent),
                    metrics.descent.max(min_descent),
                );
                if include_margin {
                    foreign.margin = self.tree.style(node).margin;
                }
                foreign.node = Some(node);
                return foreign;
            }
        };
        let style = self.tree.style(node);
        let content = self.layout_element(node, element, &style, ctx);
        let content = match strut {
            Some((ascent, descent)) => with_strut(content, ascent, descent),
            None => content,
        };
        // The correction of a large operator is not an overhang to enclose, see `inflate`.
        let largeop = self
            .embellished_properties(node, ctx.form)
            .is_some_and(|p| p.largeop);
        let mut node_box = inflate(content, &style, include_margin, !largeop);
        node_box.node = Some(node);
        node_box.phantom |= element == MathElement::Mphantom;
        node_box
    }

    fn layout_element(
        &mut self,
        node: T::NodeId,
        element: MathElement,
        style: &MathComputedStyle,
        ctx: Ctx,
    ) -> Box_<T> {
        use MathElement::*;
        let children = if element.is_token() {
            Vec::new()
        } else {
            self.children(node)
        };
        if matches!(element, Mi | Mn | Mtext | Ms) {
            if let Some(segments) = self.tree.token_content(node) {
                return self.layout_mixed_token(node, element, segments, style, ctx);
            }
        }
        match element {
            Mi | Mn | Mtext => {
                let text = self.tree.text(node).unwrap_or_default().into_owned();
                self.layout_text(node, &text, style, ctx)
            }
            Ms => {
                let quote = |name| {
                    self.tree
                        .attribute(node, name)
                        .map_or_else(|| "\"".to_owned(), |q| q.into_owned())
                };
                let text = format!(
                    "{}{}{}",
                    quote("lquote"),
                    self.tree.text(node).unwrap_or_default(),
                    quote("rquote")
                );
                self.layout_text(node, &text, style, ctx)
            }
            Mo => self.layout_operator(node, style, ctx),
            Mspace => self.layout_space(node, style),
            Mfrac if children.len() == 2 => {
                self.layout_fraction(node, children[0], children[1], style, ctx)
            }
            Msqrt => self.layout_radical(node, None, &children, style),
            Mroot if children.len() == 2 => {
                self.layout_radical(node, Some(children[1]), &children[..1], style)
            }
            Msub if children.len() == 2 => {
                self.layout_scripts(node, children[0], Some(children[1]), None, style, ctx)
            }
            Msup if children.len() == 2 => {
                self.layout_scripts(node, children[0], None, Some(children[1]), style, ctx)
            }
            Msubsup if children.len() == 3 => self.layout_scripts(
                node,
                children[0],
                Some(children[1]),
                Some(children[2]),
                style,
                ctx,
            ),
            Munder if children.len() == 2 => {
                self.layout_under_over(node, children[0], Some(children[1]), None, style, ctx)
            }
            Mover if children.len() == 2 => {
                self.layout_under_over(node, children[0], None, Some(children[1]), style, ctx)
            }
            Munderover if children.len() == 3 => self.layout_under_over(
                node,
                children[0],
                Some(children[1]),
                Some(children[2]),
                style,
                ctx,
            ),
            Mmultiscripts if !children.is_empty() => {
                self.layout_multiscripts(node, &children, style, ctx)
            }
            Mpadded => self.layout_padded(node, &children, style, ctx),
            Menclose => self.layout_enclose(node, &children, style, ctx),
            Semantics => self.layout_row(node, &children[..children.len().min(1)], ctx),
            Mtable => self.layout_table(node, style),
            Mprescripts | NoneElement => LBox::empty(0.0, 0.0, 0.0),
            // mrow-like elements, and invalid markup (wrong number of children)
            _ => self.layout_row(node, &children, ctx),
        }
    }

    /// A token element with foreign content: its text pieces and foreign nodes side by side on
    /// the baseline of the token. The text pieces are painted by the token itself, the foreign
    /// nodes get their own layout, with a location relative to the token.
    fn layout_mixed_token(
        &mut self,
        node: T::NodeId,
        element: MathElement,
        mut segments: Vec<TokenSegment<T::NodeId>>,
        style: &MathComputedStyle,
        ctx: Ctx,
    ) -> Box_<T> {
        if element == MathElement::Ms {
            let quote = |name| {
                self.tree
                    .attribute(node, name)
                    .map_or_else(|| "\"".to_owned(), |q| q.into_owned())
            };
            segments.insert(0, TokenSegment::Text(quote("lquote")));
            segments.push(TokenSegment::Text(quote("rquote")));
        }
        // (a letter among foreign content is not the whole base of an accent)
        let ctx = Ctx {
            dotless: false,
            ..ctx
        };
        let mut cursor = 0.0;
        let mut pieces = Vec::with_capacity(segments.len());
        for segment in segments {
            let mut piece = match segment {
                TokenSegment::Text(text) if text.is_empty() => continue,
                TokenSegment::Text(text) => self.layout_text(node, &text, style, ctx),
                TokenSegment::Foreign(foreign) => self.layout_node(foreign, ctx),
            };
            piece.origin.x = cursor;
            cursor += piece.metrics.advance;
            pieces.push(piece);
        }
        let mut row = LBox::boxes(pieces);
        row.metrics.advance = row.metrics.advance.max(cursor);
        row
    }

    /// Converts the box tree into [`NodeLayout`]s and reports them to the host.
    ///
    /// `frame` is the absolute position of the parent's origin. `owner_origin` is the
    /// absolute border-box origin of the nearest enclosing node, which also receives the
    /// fragments painted by node-less boxes.
    fn emit(
        &mut self,
        lbox: Box_<T>,
        frame: Point,
        owner_origin: Point,
        fragments: &mut Vec<Fragment>,
        suppress_paint: bool,
        return_layout: bool,
    ) -> Option<NodeLayout> {
        let abs = frame + lbox.origin;
        let suppress_paint = suppress_paint || lbox.phantom;
        match lbox.node {
            Some(node) => {
                let m = lbox.margin;
                let metrics = lbox.metrics;
                let border_origin = Point::new(abs.x + m.left, abs.y - metrics.ascent + m.top);
                let mut own_fragments = Vec::new();
                self.emit_content(
                    lbox.content,
                    abs,
                    border_origin,
                    &mut own_fragments,
                    suppress_paint,
                );
                let layout = NodeLayout {
                    location: border_origin - owner_origin,
                    size: Size::new(
                        metrics.advance - m.horizontal(),
                        metrics.height() - m.vertical(),
                    ),
                    // the ink of the margin box is its border box, so it has to shed the margin
                    // to describe the border box
                    ink_left: metrics.ink_left - m.left,
                    ink_width: metrics.ink_width,
                    baseline: metrics.ascent - m.top,
                    border: lbox.border,
                    fragments: own_fragments,
                };
                if return_layout {
                    self.tree.set_layout(node, layout.clone());
                    Some(layout)
                } else {
                    self.tree.set_layout(node, layout);
                    None
                }
            }
            None => {
                self.emit_content(lbox.content, abs, owner_origin, fragments, suppress_paint);
                None
            }
        }
    }

    fn emit_content(
        &mut self,
        content: Content<T::NodeId>,
        abs: Point,
        owner_origin: Point,
        fragments: &mut Vec<Fragment>,
        suppress_paint: bool,
    ) {
        match content {
            Content::Empty => {}
            Content::Boxes(children) => {
                for child in children {
                    self.emit(child, abs, owner_origin, fragments, suppress_paint, false);
                }
            }
            Content::Glyphs(run) if !suppress_paint => {
                let scale = run.scale;
                fragments.push(Fragment::Glyphs {
                    origin: abs - owner_origin,
                    font_size: run.font_size,
                    glyphs: run
                        .glyphs
                        .iter()
                        .map(|(pen, glyph)| PositionedGlyph {
                            glyph: glyph.glyph_code,
                            offset: Point::new(
                                (pen.x + glyph.offset.x) as f32 * scale,
                                (pen.y + glyph.offset.y) as f32 * scale,
                            ),
                            cluster: glyph.cluster,
                        })
                        .collect(),
                });
            }
            Content::Rule { width, thickness } if !suppress_paint => {
                let pos = abs - owner_origin;
                fragments.push(Fragment::Rule(Rect::new(
                    pos.x,
                    pos.y - thickness / 2.0,
                    width,
                    thickness,
                )));
            }
            Content::Rect {
                width,
                height,
                dashed,
            } if !suppress_paint => {
                let pos = abs - owner_origin;
                let rect = Rect::new(pos.x, pos.y - height, width, height);
                fragments.push(if dashed {
                    Fragment::DashedRule(rect)
                } else {
                    Fragment::Rule(rect)
                });
            }
            Content::Line { dx, dy, thickness } if !suppress_paint => {
                let start = abs - owner_origin;
                fragments.push(Fragment::Line {
                    start,
                    end: Point::new(start.x + dx, start.y + dy),
                    thickness,
                });
            }
            Content::Glyphs(_)
            | Content::Rule { .. }
            | Content::Rect { .. }
            | Content::Line { .. } => {}
        }
    }
}

/// Grows a content box to at least `ascent` above and `descent` below its baseline.
fn with_strut<Id: Copy>(content: LBox<Id>, ascent: f32, descent: f32) -> LBox<Id> {
    let metrics = content.metrics;
    if metrics.ascent >= ascent && metrics.descent >= descent {
        return content;
    }
    let mut strutted = LBox::boxes(vec![content]);
    strutted.metrics = Metrics {
        ascent: metrics.ascent.max(ascent),
        descent: metrics.descent.max(descent),
        ..metrics
    };
    strutted
}

/// Applies the CSS box model (MathML Core 3.1.1): adds padding, border and (unless this is the
/// root) margin around a node's content box.
///
/// # Edges and the glyph's own metrics
///
/// A script, or the next atom in a row, attaches to the margin box of its neighbour. The italic
/// correction and the cut-in kerning of the MATH table describe the shape of a glyph (its
/// overhang and its corners), not that of a box. So a non-zero padding, border or margin on the
/// side where the neighbour attaches changes both there:
///
/// - the italic correction becomes part of the content: the box is that much wider, so that the
///   edge goes after the glyph's overhang instead of through it, and the box passes on no
///   correction of its own (as for the last glyph of a formula). The neighbour is then placed
///   by the box alone, and a small edge is a small adjustment of where it would have been;
/// - `LBox::first_glyph` and `LBox::last_glyph` find no glyph behind an edge, so there is no
///   kerning against it.
///
/// For a large operator the italic correction is the offset between its scripts (the subscript
/// sits one correction left of the superscript, and limits are shifted by half of it each way),
/// not an overhang past its advance. There is nothing to enclose, so it is not added to the
/// content, but it is dropped like any other: with an edge on the right the scripts and the
/// limits are no longer offset from one another, and sit at the margin box.
///
/// The kerning is lost abruptly: any non-zero edge, however small, removes it. This mirrors
/// browsers, which stop kerning two glyphs across an inline box boundary that has a non-zero
/// margin, padding or border there (checked in Chromium; far-side, vertical and enclosing edges
/// leave kerning alone). An edge on the far side, above or below, or around both glyphs changes
/// nothing, and neither does `border-style: none`, whose used width is 0.
///
/// Each of padding, border and margin is tested on its own, so a border that a negative margin
/// cancels still counts. The glyph's ink may still reach past the box: the ink extent is
/// widened by any overhang on a side without an edge.
fn inflate<Id: Copy>(
    content: LBox<Id>,
    style: &MathComputedStyle,
    include_margin: bool,
    pack_correction: bool,
) -> LBox<Id> {
    let margin = if include_margin {
        style.margin
    } else {
        Edges::default()
    };
    let edges = style.padding + style.border + margin;
    // Not `edges.is_zero()`: a border and a negative margin can cancel, and the node still has
    // a border to report and to kern around.
    if edges.is_zero() && style.border.is_zero() && style.padding.is_zero() && margin.is_zero() {
        return content;
    }
    let inner_metrics = content.metrics;
    let mut inner = content;
    inner.origin.x += edges.left;
    // Each component on its own: a border and a negative margin can cancel in `edges`.
    let edged = (
        style.padding.left != 0.0 || style.border.left != 0.0 || margin.left != 0.0,
        style.padding.right != 0.0 || style.border.right != 0.0 || margin.right != 0.0,
    );
    // With an edge on the right the italic correction is part of the content, like at the end
    // of a formula: the edge goes after the glyph's overhang instead of through it.
    let packed = if edged.1 && pack_correction {
        inner_metrics.italic_correction
    } else {
        0.0
    };
    let advance = inner_metrics.advance + packed + edges.horizontal();
    let horizontal_edges = edges.left != 0.0 || edges.right != 0.0;
    let mut outer = LBox::boxes(vec![inner]);
    // The ink covers the box and any glyph overhang past it: an italic letter's slant can reach
    // beyond its advance, and that does not stop at an edge that sits only on the other side.
    let (ink_left, ink_right) = if horizontal_edges {
        (
            (inner_metrics.ink_left + edges.left).min(0.0),
            (inner_metrics.ink_left + inner_metrics.ink_width + edges.left).max(advance),
        )
    } else {
        (
            inner_metrics.ink_left,
            inner_metrics.ink_left + inner_metrics.ink_width,
        )
    };
    outer.metrics = Metrics {
        advance,
        ascent: inner_metrics.ascent + edges.top,
        descent: inner_metrics.descent + edges.bottom,
        ink_left,
        ink_width: ink_right - ink_left,
        // See the discussion of edges above.
        italic_correction: if edged.1 {
            0.0
        } else {
            inner_metrics.italic_correction
        },
        top_accent_attachment: inner_metrics.top_accent_attachment + edges.left,
    };
    outer.margin = margin;
    outer.border = style.border;
    outer.edges = edges;
    outer.edged = edged;
    outer
}
