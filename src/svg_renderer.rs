mod paint;

use std::collections::HashMap;
use std::path::Path as FsPath;

use crate::host::{Fragment, NodeLayout, Point, Rect};
use crate::standalone::{MathDocument, NodeId};
use cssparser::ToCss;
use cssparser_color::Color;
use paint::Paint;

use ::svg::Document;
use ::svg::node::Node;
use ::svg::node::element::{Group, Line, Path, Rectangle, Text as SvgText, Title};

use std::rc::Rc;
use std::sync::Arc;

use crate::host::{CompositeFont, GlyphCode, MathFont};
use crate::shaper::Shaper;

/// A font that can draw its glyphs, which is what the renderer needs besides the layout.
pub trait GlyphOutlines {
    /// The outline of a glyph as SVG path data in the font's units, with y pointing up, and the factor
    /// that scales those units to the `units_per_em` given to the renderer: 1 for a plain font, and for
    /// a glyph of a face of a [`CompositeFont`] that of the face (see [`CompositeFont::decode_glyph`]).
    fn glyph_path(&self, glyph: GlyphCode) -> (String, f32);
}

impl GlyphOutlines for Shaper {
    fn glyph_path(&self, glyph: GlyphCode) -> (String, f32) {
        (self.glyph_path_data(glyph), 1.0)
    }
}

macro_rules! forward_glyph_outlines {
    ($($ptr:ty),*) => {$(
        impl<F: GlyphOutlines + ?Sized> GlyphOutlines for $ptr {
            fn glyph_path(&self, glyph: GlyphCode) -> (String, f32) {
                (**self).glyph_path(glyph)
            }
        }
    )*};
}
forward_glyph_outlines!(&F, Rc<F>, Arc<F>, Box<F>);

impl<F: GlyphOutlines + MathFont> GlyphOutlines for CompositeFont<F> {
    fn glyph_path(&self, glyph: GlyphCode) -> (String, f32) {
        let Some(decoded) = self.decode_glyph(glyph) else {
            return (String::new(), 1.0);
        };
        let (path, scale) = decoded.font.glyph_path(decoded.glyph);
        (path, scale * decoded.scale)
    }
}

/// The space kept around a formula by default, as a fraction of the font size.
///
/// The margin is not a constant in the layout's unit: the engine's px are whatever `font-size`
/// the caller asked for, so a fixed 10 px is 0.01 em for a caller that lays out with
/// `font_size = units_per_em` and 0.63 em for one that keeps the default of 16 px.
pub const DEFAULT_MARGIN_EM: f32 = 0.05;

/// What the SVG's `viewBox` is fitted to.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// The formula's ink: the root's border box, widened where ink reaches past it (see
    /// [`view_box`]). Right for an image that stands on its own — a file, an `<img>` — which
    /// cannot paint outside its own box.
    #[default]
    Ink,
    /// The root's border box exactly, with `overflow="visible"` so that ink reaching past it is
    /// still drawn. Right for an `<svg>` inlined into HTML: the element then takes exactly the room
    /// the layout gave the formula, so the text around it is spaced and aligned as the layout
    /// intends. Use it with a `margin` of 0.
    Box,
}

impl Fit {
    /// The `viewBox` for `root` with `margin` on every side.
    pub fn view_box(self, root: &NodeLayout, margin: f32) -> Rect {
        match self {
            Fit::Ink => view_box(root, margin),
            // `0.0 - margin` rather than `-margin`, which would write `-0` for no margin
            Fit::Box => Rect::new(
                0.0 - margin,
                0.0 - margin,
                root.size.width + 2.0 * margin,
                root.size.height + 2.0 * margin,
            ),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Flags {
    /// Fill the boxes of token elements.
    pub show_ink_bounds: bool,
    /// Outline the border box of every element.
    pub show_logical_bounds: bool,
    /// Overlay each token with transparent SVG `<text>`, so the formula can be selected, copied
    /// and found by the browser, and its text survives in printed PDFs. On by default; it adds
    /// one element per token, and copies come out one token per line.
    pub text_layer: bool,
    /// Space kept around the formula on every side, in the layout's unit (px) — not necessarily
    /// the font's. [`DEFAULT_MARGIN_EM`] times the font size is the usual choice; 0 keeps the box
    /// to the ink.
    pub margin: f32,
    /// The root's `font-size`, in the layout's unit. When set, the SVG gets `width` and `height`
    /// in `em`, so it takes its size from the surrounding text while the `viewBox` keeps the
    /// layout's own units.
    pub font_size: Option<f32>,
    /// What the `viewBox` is fitted to.
    pub fit: Fit,
}

impl Default for Flags {
    fn default() -> Self {
        Flags {
            show_ink_bounds: false,
            show_logical_bounds: false,
            text_layer: true,
            margin: 0.0,
            font_size: None,
            fit: Fit::default(),
        }
    }
}

/// The `viewBox` of the rendered SVG: the root's border box, widened where the formula's ink
/// reaches past it — the hook of an integral, the overhang of an italic `f` — plus `margin` on
/// every side.
pub fn view_box(root: &NodeLayout, margin: f32) -> Rect {
    let left = root.ink_left.min(0.0);
    let right = (root.ink_left + root.ink_width).max(root.size.width);
    Rect::new(
        left - margin,
        -margin,
        right - left + 2.0 * margin,
        root.size.height + 2.0 * margin,
    )
}

/// What makes the SVG self-describing.
///
/// The title becomes the SVG's `<title>`, which is the accessible name an assistive technology
/// reads for the image, and turns on `role="img"`. No `id` and no `aria-labelledby` are written:
/// several SVGs are often inlined into one document, and duplicated ids would break that.
///
/// The default ([`A11y::SPOKEN`]) names every SVG: with the `alttext` of `<math>` if the author
/// gave one, and otherwise with the formula read aloud by [`speech`](crate::speech)
/// ("the square root of b squared minus 4 a c").
#[derive(Debug, Default, Clone, Copy)]
pub struct A11y<'a> {
    /// `None`: the author's `alttext`, else the spoken formula. `Some(title)`: exactly that
    /// title; `Some("")` writes no title and no role.
    pub title: Option<&'a str>,
}

impl A11y<'static> {
    /// Name the SVG after the author's `alttext` or the spoken formula (the default).
    pub const SPOKEN: A11y<'static> = A11y { title: None };
    /// Write no title and no role.
    pub const NONE: A11y<'static> = A11y { title: Some("") };
}

impl<'a> A11y<'a> {
    /// Name the SVG `title`.
    pub fn titled(title: &'a str) -> Self {
        A11y { title: Some(title) }
    }
}

/// Renders a laid-out document to an SVG file. See [`render_to_string`].
pub fn render<T: AsRef<FsPath>, F: GlyphOutlines + ?Sized>(
    document: &MathDocument,
    layouts: &HashMap<NodeId, NodeLayout>,
    font: &F,
    units_per_em: f32,
    flags: Flags,
    out_path: T,
) {
    render_with(
        document,
        layouts,
        font,
        units_per_em,
        flags,
        A11y::default(),
        out_path,
    )
}

/// [`render`], with an accessible name written into the SVG.
pub fn render_with<T: AsRef<FsPath>, F: GlyphOutlines + ?Sized>(
    document: &MathDocument,
    layouts: &HashMap<NodeId, NodeLayout>,
    font: &F,
    units_per_em: f32,
    flags: Flags,
    a11y: A11y<'_>,
    out_path: T,
) {
    let svg_document = build_document(document, layouts, font, units_per_em, flags, a11y, "black");
    ::svg::save(out_path, &svg_document).unwrap();
}

/// Renders a laid-out document to an SVG string. Coordinates are px; `units_per_em` converts
/// glyph outlines from font units. See [`Flags::margin`] for the space around the formula and
/// [`Flags::font_size`] for the `em` size of the result.
pub fn render_to_string<F: GlyphOutlines + ?Sized>(
    document: &MathDocument,
    layouts: &HashMap<NodeId, NodeLayout>,
    font: &F,
    units_per_em: f32,
    flags: Flags,
) -> String {
    render_to_string_with(
        document,
        layouts,
        font,
        units_per_em,
        flags,
        A11y::default(),
    )
}

/// [`render_to_string`], with an accessible name written into the SVG.
pub fn render_to_string_with<F: GlyphOutlines + ?Sized>(
    document: &MathDocument,
    layouts: &HashMap<NodeId, NodeLayout>,
    font: &F,
    units_per_em: f32,
    flags: Flags,
    a11y: A11y<'_>,
) -> String {
    build_document(document, layouts, font, units_per_em, flags, a11y, "black").to_string()
}

/// How an SVG for inlining into HTML is placed and painted. See [`render_inline_to_string`].
#[derive(Debug, Clone, Copy)]
pub struct Inline<'a> {
    /// The root's `font-size`, in the layout's unit. Lengths in CSS are em of it.
    pub font_size: f32,
    /// The default foreground as a CSS colour. `currentColor` follows the surrounding text.
    pub color: &'a str,
    /// A display formula rather than one on the text baseline. Its `<svg>` gets
    /// `class="formel-display"` and no style of its own: how it is placed (usually
    /// `display:block; margin:1em auto`) is left to the page's stylesheet.
    pub display: bool,
    /// The formula's MathML, kept in the page next to the picture for search engines, scrapers and
    /// copying: the output becomes `<span class="formel">`, holding the `<svg>` and then the
    /// markup in a `<span class="formel-source" aria-hidden="true">` that is hidden visually and
    /// from assistive technology (which reads the SVG's title instead). The markup goes in as it
    /// is, so it has to be a trusted `<math>` element.
    pub source: Option<&'a str>,
    /// Overlay the tokens with transparent text, as [`Flags::text_layer`] does. On by default.
    pub text_layer: bool,
}

impl Inline<'static> {
    /// An inline formula in `currentColor`, for a layout done at `font_size`.
    pub fn new(font_size: f32) -> Self {
        Inline {
            font_size,
            color: "currentColor",
            display: false,
            source: None,
            text_layer: true,
        }
    }
}

/// Hides an element visually but keeps it in the page, as the usual `.visually-hidden` class does.
const VISUALLY_HIDDEN: &str = "position:absolute;width:1px;height:1px;margin:-1px;padding:0;\
border:0;overflow:hidden;clip-path:inset(50%);white-space:nowrap";

/// Renders a laid-out document to an `<svg>` element that can be put into an HTML document as it
/// is.
///
/// The element takes exactly the room the layout gave the formula: its `viewBox` is the root's
/// border box, without margin, and ink reaching past the box (the hook of an integral, the overhang
/// of an italic `f`) is drawn through `overflow="visible"`. Its `width` and `height` are in `em`,
/// so the formula takes its size from the text around it (set `font-size` on the element to scale
/// it), and an inline formula is lowered with `vertical-align` so that its baseline is the line's.
/// A display formula is left unplaced, with `class="formel-display"` for the page's stylesheet.
///
/// The title from `a11y` comes with `role="math"`, so that a screen reader announces a formula
/// rather than an image. With [`Inline::source`], the MathML follows in a hidden span.
///
/// For a file or an `<img>`, which cannot paint outside their own box, use
/// [`render_to_string`] with [`Fit::Ink`] and a margin instead.
pub fn render_inline_to_string<F: GlyphOutlines + ?Sized>(
    document: &MathDocument,
    layouts: &HashMap<NodeId, NodeLayout>,
    font: &F,
    units_per_em: f32,
    inline: Inline<'_>,
    a11y: A11y<'_>,
) -> String {
    let flags = Flags {
        font_size: Some(inline.font_size),
        text_layer: inline.text_layer,
        fit: Fit::Box,
        ..Default::default()
    };
    let mut svg = svg_root(document, layouts, flags, a11y, "math");
    draw(
        document,
        layouts,
        font,
        units_per_em,
        flags,
        inline.color,
        &mut svg,
    );
    if inline.display {
        svg.assign("class", "formel-display");
    } else {
        let root_layout = &layouts[&document.root().expect("document has a root")];
        let depth = root_layout.size.height - root_layout.baseline;
        svg.assign(
            "style",
            format!("vertical-align:{}", css_em(-depth / inline.font_size)),
        );
    }
    let svg = svg.to_string();
    match inline.source {
        None => svg,
        Some(source) => {
            format!(
                r#"<span class="formel">{svg}<span class="formel-source" aria-hidden="true" style="{VISUALLY_HIDDEN}">{}</span></span>"#,
                source.trim()
            )
        }
    }
}

/// A length in em with up to three decimals, without trailing zeros and without `-0`.
fn css_em(value: f32) -> String {
    let rounded = (value * 1000.0).round() / 1000.0;
    if rounded == 0.0 {
        "0".to_owned()
    } else {
        format!("{rounded}em")
    }
}

fn build_document<F: GlyphOutlines + ?Sized>(
    document: &MathDocument,
    layouts: &HashMap<NodeId, NodeLayout>,
    font: &F,
    units_per_em: f32,
    flags: Flags,
    a11y: A11y<'_>,
    paint: &str,
) -> Document {
    let mut svg_document = svg_root(document, layouts, flags, a11y, "img");
    draw(
        document,
        layouts,
        font,
        units_per_em,
        flags,
        paint,
        &mut svg_document,
    );
    svg_document
}

/// The `<svg>` element with its `viewBox`, size and title, and nothing drawn yet. A title comes
/// with `role`.
fn svg_root(
    document: &MathDocument,
    layouts: &HashMap<NodeId, NodeLayout>,
    flags: Flags,
    a11y: A11y<'_>,
    role: &str,
) -> Document {
    let root = document.root().expect("document has a root");
    let root_layout = &layouts[&root];

    let mut svg_document = Document::new();
    let view = flags.fit.view_box(root_layout, flags.margin);
    if flags.fit == Fit::Box {
        svg_document.assign("overflow", "visible");
    }
    svg_document.assign(
        "viewBox",
        (
            view.origin.x,
            view.origin.y,
            view.size.width,
            view.size.height,
        ),
    );
    // `em` rather than px: the formula then follows the font size of the text around it, and the
    // viewBox keeps the layout's own units for everything that draws.
    if let Some(font_size) = flags.font_size.filter(|size| *size > 0.0) {
        let em = |length: f32| format!("{:.3}em", length / font_size);
        svg_document.assign("width", em(view.size.width));
        svg_document.assign("height", em(view.size.height));
    }

    // The title has to be the first child, so it goes in before anything is drawn.
    let title = match a11y.title {
        Some(title) => title.trim().to_owned(),
        None => document
            .attribute(root, "alttext")
            .map(|alt| alt.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|alt| !alt.is_empty())
            .unwrap_or_else(|| crate::speech::speak_document(document, root)),
    };
    if !title.is_empty() {
        svg_document.assign("role", role);
        svg_document.append(Title::new(title));
    }
    svg_document
}

/// Draws the formula into `svg_document`.
fn draw<F: GlyphOutlines + ?Sized>(
    document: &MathDocument,
    layouts: &HashMap<NodeId, NodeLayout>,
    font: &F,
    units_per_em: f32,
    flags: Flags,
    paint: &str,
    svg_document: &mut Document,
) {
    let root = document.root().expect("document has a root");
    let mut ink_group = Group::new().set("stroke", "none").set("fill", "#FFE6E6");
    let mut logical_group = Group::new()
        .set("stroke", "#FF0000")
        .set("stroke-width", 2)
        .set("fill", "none");
    // Keep backgrounds behind all math ink, including strokes across child boxes.
    let mut backgrounds = Group::new().set("stroke", "none");
    let mut foreground = Group::new().set("fill", paint).set("stroke", "none");
    let mut text_group = Group::new()
        .set("fill", "transparent")
        .set("stroke", "none")
        .set("font-family", "serif");

    let mut stack = vec![(root, Point::ZERO, None, false)];
    while let Some((node, parent_origin, inherited_color, hidden)) = stack.pop() {
        let Some(layout) = layouts.get(&node) else {
            continue;
        };
        let origin = parent_origin + layout.location;
        let rect = |fill_or_stroke: Rectangle| {
            fill_or_stroke
                .set("x", origin.x)
                .set("y", origin.y)
                .set("width", layout.size.width)
                .set("height", layout.size.height)
        };
        if document.node(node).element.is_token() {
            ink_group.append(rect(Rectangle::new()));
        }
        logical_group.append(rect(Rectangle::new()));

        let hidden = hidden || document.node(node).element == crate::host::MathElement::Mphantom;
        let node_paint = if hidden {
            Paint::default()
        } else {
            Paint::for_node(document, node)
        };
        let color = match node_paint.color {
            None | Some(Color::CurrentColor) => inherited_color,
            color => color,
        };
        let css_color = color.as_ref().map(ToCss::to_css_string);
        let text_paint = css_color.as_deref().unwrap_or(paint);
        if let Some(background) = node_paint.background {
            let fill = match background {
                Color::CurrentColor => text_paint.to_owned(),
                color => color.to_css_string(),
            };
            backgrounds.append(rect(Rectangle::new()).set("fill", fill));
        }

        if let Some(text) = document
            .node(node)
            .text
            .as_deref()
            .filter(|_| flags.text_layer)
        {
            let run = layout.fragments.iter().find_map(|f| match f {
                Fragment::Glyphs {
                    origin, font_size, ..
                } => Some((*origin, *font_size)),
                _ => None,
            });
            if let (Some((run_origin, font_size)), false) = (run, text.trim().is_empty()) {
                text_group.append(
                    SvgText::new(text.trim())
                        .set("x", origin.x + run_origin.x)
                        .set("y", origin.y + run_origin.y)
                        .set("font-size", font_size)
                        .set("textLength", layout.size.width)
                        .set("lengthAdjust", "spacingAndGlyphs"),
                );
            }
        }

        let mut colored_fragments = css_color
            .as_deref()
            .filter(|_| !layout.fragments.is_empty())
            .map(|color| Group::new().set("fill", color));
        let fragments = colored_fragments.as_mut().unwrap_or(&mut foreground);
        for fragment in &layout.fragments {
            match fragment {
                Fragment::Glyphs {
                    origin: run_origin,
                    font_size,
                    glyphs,
                } => {
                    let scale = font_size / units_per_em;
                    for glyph in glyphs {
                        let x = origin.x + run_origin.x + glyph.offset.x;
                        let y = origin.y + run_origin.y + glyph.offset.y;
                        fragments.append(draw_glyph(font, glyph.glyph, x, y, scale));
                    }
                }
                Fragment::Rule(r) => fragments.append(
                    Rectangle::new()
                        .set("x", origin.x + r.origin.x)
                        .set("y", origin.y + r.origin.y)
                        .set("width", r.size.width)
                        .set("height", r.size.height),
                ),
                Fragment::Line {
                    start,
                    end,
                    thickness,
                } => fragments.append(
                    Line::new()
                        .set("x1", origin.x + start.x)
                        .set("y1", origin.y + start.y)
                        .set("x2", origin.x + end.x)
                        .set("y2", origin.y + end.y)
                        .set("stroke", text_paint)
                        .set("stroke-width", *thickness),
                ),
                Fragment::DashedRule(r) => {
                    // stroke along the longer side, through the middle of the rectangle
                    let thickness = r.size.width.min(r.size.height);
                    let (x1, y1, x2, y2) = if r.size.width >= r.size.height {
                        let y = origin.y + r.origin.y + r.size.height / 2.0;
                        (origin.x + r.origin.x, y, origin.x + r.right(), y)
                    } else {
                        let x = origin.x + r.origin.x + r.size.width / 2.0;
                        (x, origin.y + r.origin.y, x, origin.y + r.bottom())
                    };
                    fragments.append(
                        Line::new()
                            .set("x1", x1)
                            .set("y1", y1)
                            .set("x2", x2)
                            .set("y2", y2)
                            .set("stroke", text_paint)
                            .set("stroke-width", thickness)
                            .set(
                                "stroke-dasharray",
                                format!("{} {}", 3.0 * thickness, 2.0 * thickness),
                            ),
                    )
                }
            }
        }

        if let Some(colored_fragments) = colored_fragments {
            foreground.append(colored_fragments);
        }
        for &child in document.node(node).children.iter().rev() {
            stack.push((child, origin, color, hidden));
        }
    }

    if backgrounds
        .get_children()
        .is_some_and(|children| !children.is_empty())
    {
        svg_document.append(backgrounds);
    }
    if flags.show_ink_bounds {
        svg_document.append(ink_group);
    }
    if flags.show_logical_bounds {
        svg_document.append(logical_group);
    }
    svg_document.append(foreground);
    if flags.text_layer {
        svg_document.append(text_group);
    }
}

/// Draws a glyph from the font. Outlines are in font units with y pointing up, so
/// they are flipped and scaled to px.
fn draw_glyph<F: GlyphOutlines + ?Sized>(
    font: &F,
    glyph: u32,
    x: f32,
    y: f32,
    scale: f32,
) -> Group {
    let (data, face_scale) = font.glyph_path(glyph);
    let scale = scale * face_scale;
    Group::new()
        .set(
            "transform",
            format!(
                "translate({:?}, {:?}) scale({:?}, {:?})",
                x, y, scale, -scale
            ),
        )
        .add(Path::new().set("d", data))
}
