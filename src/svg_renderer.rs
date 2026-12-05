mod paint;
pub(crate) mod writer;

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path as FsPath;

use crate::host::{Fragment, NodeLayout, Point, Rect};
use crate::standalone::{MathDocument, NodeId};
use cssparser::ToCss;
use cssparser_color::Color;
use paint::{LineStyle, Paint};

use writer::{COORD, SCALE, attr, attr_num, escape, num};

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

    /// [`glyph_path`](Self::glyph_path), appended to `out` instead of returned, so drawing a glyph
    /// takes no allocation of its own. Returns the scale factor.
    fn write_glyph_path(&self, glyph: GlyphCode, out: &mut String) -> f32 {
        let (path, scale) = self.glyph_path(glyph);
        out.push_str(&path);
        scale
    }
}

impl GlyphOutlines for Shaper {
    fn glyph_path(&self, glyph: GlyphCode) -> (String, f32) {
        (self.glyph_path_data(glyph), 1.0)
    }

    fn write_glyph_path(&self, glyph: GlyphCode, out: &mut String) -> f32 {
        self.write_glyph_path_data(glyph, out);
        1.0
    }
}

macro_rules! forward_glyph_outlines {
    ($($ptr:ty),*) => {$(
        impl<F: GlyphOutlines + ?Sized> GlyphOutlines for $ptr {
            fn glyph_path(&self, glyph: GlyphCode) -> (String, f32) {
                (**self).glyph_path(glyph)
            }

            fn write_glyph_path(&self, glyph: GlyphCode, out: &mut String) -> f32 {
                (**self).write_glyph_path(glyph, out)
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

    fn write_glyph_path(&self, glyph: GlyphCode, out: &mut String) -> f32 {
        match self.decode_glyph(glyph) {
            Some(decoded) => decoded.font.write_glyph_path(decoded.glyph, out) * decoded.scale,
            None => 1.0,
        }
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
    /// Write the outline of a glyph that the formula draws more than once a single time, in a
    /// `<defs>` block, and draw it with `<use>`. This shrinks a formula that repeats glyphs (every
    /// `x` of a polynomial) at a small cost in the browser, and is not worth it for one that
    /// repeats little: a glyph drawn once is always written in place. Off by default. See
    /// [`GlyphDefs`] for the ids.
    pub reuse_glyphs: bool,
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
            reuse_glyphs: false,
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
    let svg = render_to_string_with(document, layouts, font, units_per_em, flags, a11y);
    std::fs::write(out_path, svg).unwrap();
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
    let mut out = String::with_capacity(capacity_hint(layouts));
    write_svg(
        &mut out,
        document,
        layouts,
        font,
        units_per_em,
        flags,
        a11y,
        "black",
        "img",
        Placement::Free,
    );
    out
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
    /// Write repeated glyphs once, as [`Flags::reuse_glyphs`] does. Off by default.
    pub reuse_glyphs: bool,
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
            reuse_glyphs: false,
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
        reuse_glyphs: inline.reuse_glyphs,
        fit: Fit::Box,
        ..Default::default()
    };
    let placement = if inline.display {
        Placement::Display
    } else {
        let root_layout = &layouts[&document.root().expect("document has a root")];
        let depth = root_layout.size.height - root_layout.baseline;
        Placement::Baseline(-depth / inline.font_size)
    };
    let source = inline.source.map(str::trim);
    let mut out = String::with_capacity(
        capacity_hint(layouts)
            + source.map_or(0, |source| source.len() + VISUALLY_HIDDEN.len() + 128),
    );
    if source.is_some() {
        out.push_str("<span class=\"formel\">");
    }
    write_svg(
        &mut out,
        document,
        layouts,
        font,
        units_per_em,
        flags,
        a11y,
        inline.color,
        "math",
        placement,
    );
    if let Some(source) = source {
        out.push_str("<span class=\"formel-source\" aria-hidden=\"true\" style=\"");
        out.push_str(VISUALLY_HIDDEN);
        out.push_str("\">");
        out.push_str(source);
        out.push_str("</span></span>");
    }
    out
}

/// How the root `<svg>` is placed in a page, which decides its last attribute.
#[derive(Clone, Copy)]
enum Placement {
    /// Nothing: a file or an `<img>`.
    Free,
    /// `class="formel-display"`, placed by the page's stylesheet.
    Display,
    /// On the text baseline, lowered by this many em.
    Baseline(f32),
}

/// A first guess of the size of the output, so that it is written into one allocation: about what
/// a glyph's outline takes in path data, per glyph, plus the fixed parts.
fn capacity_hint(layouts: &HashMap<NodeId, NodeLayout>) -> usize {
    let glyphs: usize = layouts
        .values()
        .flat_map(|layout| &layout.fragments)
        .map(|fragment| match fragment {
            Fragment::Glyphs { glyphs, .. } => glyphs.len(),
            _ => 0,
        })
        .sum();
    1024 + 700 * glyphs
}

/// `text` with runs of white space as one space and none at the ends; borrowed if it is that
/// already.
fn collapse_whitespace(text: &str) -> Cow<'_, str> {
    let normal = text == text.trim()
        && !text.contains("  ")
        && text.chars().all(|c| !c.is_whitespace() || c == ' ');
    if normal {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(text.split_whitespace().collect::<Vec<_>>().join(" "))
    }
}

/// Appends the whole `<svg>` element to `out`: the root with its `viewBox`, size and title, then
/// the drawing.
#[allow(clippy::too_many_arguments)]
fn write_svg<F: GlyphOutlines + ?Sized>(
    out: &mut String,
    document: &MathDocument,
    layouts: &HashMap<NodeId, NodeLayout>,
    font: &F,
    units_per_em: f32,
    flags: Flags,
    a11y: A11y<'_>,
    paint: &str,
    role: &str,
    placement: Placement,
) {
    let root = document.root().expect("document has a root");
    let root_layout = &layouts[&root];
    let view = flags.fit.view_box(root_layout, flags.margin);

    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\"");
    if flags.fit == Fit::Box {
        out.push_str(" overflow=\"visible\"");
    }
    out.push_str(" viewBox=\"");
    for (i, value) in [
        view.origin.x,
        view.origin.y,
        view.size.width,
        view.size.height,
    ]
    .into_iter()
    .enumerate()
    {
        if i > 0 {
            out.push(' ');
        }
        num(out, value, COORD);
    }
    out.push('"');
    // `em` rather than px: the formula then follows the font size of the text around it, and the
    // viewBox keeps the layout's own units for everything that draws.
    if let Some(font_size) = flags.font_size.filter(|size| *size > 0.0) {
        for (name, length) in [("width", view.size.width), ("height", view.size.height)] {
            out.push(' ');
            out.push_str(name);
            out.push_str("=\"");
            num(out, length / font_size, COORD);
            out.push_str("em\"");
        }
    }

    // The title has to be the first child, so it is written before anything is drawn.
    let title = match a11y.title {
        Some(title) => Cow::Borrowed(title.trim()),
        None => document
            .attribute(root, "alttext")
            .map(collapse_whitespace)
            .filter(|alt| !alt.is_empty())
            .unwrap_or_else(|| Cow::Owned(crate::speech::speak_document(document, root))),
    };
    if !title.is_empty() {
        attr(out, "role", role);
    }
    match placement {
        Placement::Free => {}
        Placement::Display => out.push_str(" class=\"formel-display\""),
        Placement::Baseline(shift) => {
            out.push_str(" style=\"vertical-align:");
            let start = out.len();
            num(out, shift, COORD);
            // no unit on a zero, and no `-0`
            if &out[start..] != "0" {
                out.push_str("em");
            }
            out.push('"');
        }
    }
    out.push('>');
    if !title.is_empty() {
        out.push_str("<title>");
        escape(out, &title);
        out.push_str("</title>");
    }

    draw(out, document, layouts, font, units_per_em, flags, paint);
    out.push_str("</svg>");
}

/// Opens a `<rect` with its position and size. The caller adds more attributes and closes it
/// with [`close_empty`].
fn open_rect(out: &mut String, x: f32, y: f32, width: f32, height: f32) {
    out.push_str("<rect");
    attr_num(out, "x", x);
    attr_num(out, "y", y);
    attr_num(out, "width", width);
    attr_num(out, "height", height);
}

fn close_empty(out: &mut String) {
    out.push_str("/>");
}

/// ` name="color"`, written straight from the parsed colour.
fn attr_color(out: &mut String, name: &str, color: &Color) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    // a colour serialises to characters that need no escaping, and a `String` does not fail
    let _ = color.to_css(out);
    out.push('"');
}

/// ` name="…"` painted with the node's colour if it has one, else with `default`.
fn attr_paint(out: &mut String, name: &str, color: Option<&Color>, default: &str) {
    match color {
        Some(color) => attr_color(out, name, color),
        None => attr(out, name, default),
    }
}

/// `<line/>`, dashed if `dashes` is set.
fn write_line(
    out: &mut String,
    (x1, y1): (f32, f32),
    (x2, y2): (f32, f32),
    stroke: Option<&Color>,
    default_stroke: &str,
    thickness: f32,
    dashes: Option<(f32, f32)>,
) {
    out.push_str("<line");
    attr_num(out, "x1", x1);
    attr_num(out, "y1", y1);
    attr_num(out, "x2", x2);
    attr_num(out, "y2", y2);
    attr_paint(out, "stroke", stroke, default_stroke);
    attr_num(out, "stroke-width", thickness);
    if let Some((dash, gap)) = dashes {
        out.push_str(" stroke-dasharray=\"");
        num(out, dash, COORD);
        out.push(' ');
        num(out, gap, COORD);
        out.push('"');
    }
    close_empty(out);
}

/// Paints the border of a node's border box `(x, y, width, height)`. A solid side is a trapezoid
/// that meets its neighbours on the diagonal of the corner, as in CSS. A dashed or dotted side is
/// a stroke along the middle of the border.
fn write_borders(
    out: &mut String,
    (x, y, width, height): (f32, f32, f32, f32),
    widths: crate::host::Edges<f32>,
    node_paint: &Paint,
    color: Option<&Color>,
    default: &str,
) {
    if widths.is_zero() {
        return;
    }
    let (right, bottom) = (x + width, y + height);
    let (ix, iy, ir, ib) = (
        x + widths.left,
        y + widths.top,
        right - widths.right,
        bottom - widths.bottom,
    );
    // top, right, bottom, left: the outer corners and the inner corners the side joins
    let sides = [
        (widths.top, [(x, y), (right, y), (ir, iy), (ix, iy)]),
        (
            widths.right,
            [(right, y), (right, bottom), (ir, ib), (ir, iy)],
        ),
        (
            widths.bottom,
            [(right, bottom), (x, bottom), (ix, ib), (ir, ib)],
        ),
        (widths.left, [(x, bottom), (x, y), (ix, iy), (ix, ib)]),
    ];
    // the centre line of a side, for strokes
    let middles = [
        ((x, y + widths.top / 2.0), (right, y + widths.top / 2.0)),
        (
            (right - widths.right / 2.0, y),
            (right - widths.right / 2.0, bottom),
        ),
        (
            (x, bottom - widths.bottom / 2.0),
            (right, bottom - widths.bottom / 2.0),
        ),
        ((x + widths.left / 2.0, y), (x + widths.left / 2.0, bottom)),
    ];
    for (i, (thickness, corners)) in sides.into_iter().enumerate() {
        let side = &node_paint.borders[i];
        let stroke = side.color.as_ref().or(color);
        if thickness <= 0.0 || side.style == LineStyle::None {
            continue;
        }
        match side.style {
            LineStyle::Dashed | LineStyle::Dotted => {
                let dashes = if side.style == LineStyle::Dashed {
                    (3.0 * thickness, 2.0 * thickness)
                } else {
                    (thickness, thickness)
                };
                let (start, end) = middles[i];
                write_line(out, start, end, stroke, default, thickness, Some(dashes));
            }
            _ => {
                out.push_str("<polygon points=\"");
                for (n, (px, py)) in corners.into_iter().enumerate() {
                    if n > 0 {
                        out.push(' ');
                    }
                    num(out, px, COORD);
                    out.push(',');
                    num(out, py, COORD);
                }
                out.push('"');
                attr_paint(out, "fill", stroke, default);
                close_empty(out);
            }
        }
    }
}

/// Draws the formula into `out`, inside the `<svg>` element.
///
/// The foreground, which is nearly all of the output, is written straight into `out`, and so is the
/// text layer, by a second walk over the tree: it goes after the foreground but is nearly as big
/// as a fifth of it, and collecting it on the side would be a second buffer to grow and copy. The
/// groups that go before the foreground (backgrounds, debug boxes) are rare and small, so they are
/// collected on the side and inserted in front afterwards. An empty `String` has not allocated.
fn draw<F: GlyphOutlines + ?Sized>(
    out: &mut String,
    document: &MathDocument,
    layouts: &HashMap<NodeId, NodeLayout>,
    font: &F,
    units_per_em: f32,
    flags: Flags,
    paint: &str,
) {
    let root = document.root().expect("document has a root");
    let mut backgrounds = String::new();
    let mut ink = String::new();
    let mut logical = String::new();
    let mut defs = flags.reuse_glyphs.then(|| GlyphDefs::new(layouts));

    let foreground_start = out.len();
    out.push_str("<g");
    attr(out, "fill", paint);
    out.push_str(" stroke=\"none\">");

    // Every node is on the stack at most once, so this never grows (a very large document is
    // capped: the stack only holds the siblings still to visit along one path).
    let mut stack = Vec::with_capacity(layouts.len().min(1024));
    stack.push((root, Point::ZERO, None, false));
    while let Some((node, parent_origin, inherited_color, hidden)) = stack.pop() {
        let Some(layout) = layouts.get(&node) else {
            continue;
        };
        let origin = parent_origin + layout.location;
        let (width, height) = (layout.size.width, layout.size.height);
        if flags.show_ink_bounds && document.node(node).element.is_token() {
            open_rect(&mut ink, origin.x, origin.y, width, height);
            close_empty(&mut ink);
        }
        if flags.show_logical_bounds {
            open_rect(&mut logical, origin.x, origin.y, width, height);
            close_empty(&mut logical);
        }

        let hidden = hidden || document.node(node).element == crate::host::MathElement::Mphantom;
        let node_paint = if hidden {
            Paint::default()
        } else {
            Paint::for_node(document, node)
        };
        let color: Option<Color> = match node_paint.color {
            None | Some(Color::CurrentColor) => inherited_color,
            color => color,
        };
        if let Some(background) = &node_paint.background {
            open_rect(&mut backgrounds, origin.x, origin.y, width, height);
            match background {
                Color::CurrentColor => attr_paint(&mut backgrounds, "fill", color.as_ref(), paint),
                background => attr_color(&mut backgrounds, "fill", background),
            }
            close_empty(&mut backgrounds);
        }
        write_borders(
            &mut backgrounds,
            (origin.x, origin.y, width, height),
            layout.border,
            &node_paint,
            color.as_ref(),
            paint,
        );

        // A colour of the node (or inherited) is a group around its fragments.
        let colored = color.as_ref().filter(|_| !layout.fragments.is_empty());
        if let Some(color) = colored {
            out.push_str("<g");
            attr_color(out, "fill", color);
            out.push('>');
        }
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
                        write_glyph(out, font, glyph.glyph, x, y, scale, defs.as_mut());
                    }
                }
                Fragment::Rule(r) => {
                    open_rect(
                        out,
                        origin.x + r.origin.x,
                        origin.y + r.origin.y,
                        r.size.width,
                        r.size.height,
                    );
                    close_empty(out);
                }
                Fragment::Line {
                    start,
                    end,
                    thickness,
                } => write_line(
                    out,
                    (origin.x + start.x, origin.y + start.y),
                    (origin.x + end.x, origin.y + end.y),
                    color.as_ref(),
                    paint,
                    *thickness,
                    None,
                ),
                Fragment::DashedRule(r) => {
                    // stroke along the longer side, through the middle of the rectangle
                    let thickness = r.size.width.min(r.size.height);
                    let (start, end) = if r.size.width >= r.size.height {
                        let y = origin.y + r.origin.y + r.size.height / 2.0;
                        ((origin.x + r.origin.x, y), (origin.x + r.right(), y))
                    } else {
                        let x = origin.x + r.origin.x + r.size.width / 2.0;
                        ((x, origin.y + r.origin.y), (x, origin.y + r.bottom()))
                    };
                    write_line(
                        out,
                        start,
                        end,
                        color.as_ref(),
                        paint,
                        thickness,
                        Some((3.0 * thickness, 2.0 * thickness)),
                    );
                }
            }
        }
        if colored.is_some() {
            out.push_str("</g>");
        }

        for &child in document.node(node).children.iter().rev() {
            stack.push((child, origin, color, hidden));
        }
    }
    out.push_str("</g>");

    // The groups that come first. Inserting moves the foreground once, and only if there are any.
    let defs = defs
        .map(|defs| defs.outlines)
        .filter(|outlines| !outlines.is_empty());
    if defs.is_some() || !backgrounds.is_empty() || !ink.is_empty() || !logical.is_empty() {
        let mut before = String::with_capacity(
            defs.as_ref().map_or(0, String::len)
                + backgrounds.len()
                + ink.len()
                + logical.len()
                + 160,
        );
        if let Some(outlines) = &defs {
            before.push_str("<defs>");
            before.push_str(outlines);
            before.push_str("</defs>");
        }
        if !backgrounds.is_empty() {
            before.push_str("<g stroke=\"none\">");
            before.push_str(&backgrounds);
            before.push_str("</g>");
        }
        if flags.show_ink_bounds {
            before.push_str("<g stroke=\"none\" fill=\"#FFE6E6\">");
            before.push_str(&ink);
            before.push_str("</g>");
        }
        if flags.show_logical_bounds {
            before.push_str("<g stroke=\"#FF0000\" stroke-width=\"2\" fill=\"none\">");
            before.push_str(&logical);
            before.push_str("</g>");
        }
        out.insert_str(foreground_start, &before);
    }
    if flags.text_layer {
        write_text_layer(out, document, layouts, &mut stack);
    }
}

/// The transparent text over the tokens, so that the formula can be selected and copied: a `<text>`
/// for each token with text, in a group that is only written if there is one.
fn write_text_layer(
    out: &mut String,
    document: &MathDocument,
    layouts: &HashMap<NodeId, NodeLayout>,
    // the stack of the drawing, empty, so that this does not allocate one of its own
    stack: &mut Vec<(NodeId, Point, Option<Color>, bool)>,
) {
    let root = document.root().expect("document has a root");
    let mut opened = false;
    stack.push((root, Point::ZERO, None, false));
    while let Some((node, parent_origin, _, _)) = stack.pop() {
        let Some(layout) = layouts.get(&node) else {
            continue;
        };
        let origin = parent_origin + layout.location;
        let text = document.node(node).text.as_deref().map(str::trim);
        let run = layout.fragments.iter().find_map(|f| match f {
            Fragment::Glyphs {
                origin, font_size, ..
            } => Some((*origin, *font_size)),
            _ => None,
        });
        if let (Some(text), Some((run_origin, font_size))) = (text, run)
            && !text.is_empty()
        {
            if !opened {
                out.push_str("<g fill=\"transparent\" stroke=\"none\" font-family=\"serif\">");
                opened = true;
            }
            out.push_str("<text");
            attr_num(out, "x", origin.x + run_origin.x);
            attr_num(out, "y", origin.y + run_origin.y);
            attr_num(out, "font-size", font_size);
            attr_num(out, "textLength", layout.size.width);
            out.push_str(" lengthAdjust=\"spacingAndGlyphs\">");
            escape(out, text);
            out.push_str("</text>");
        }
        for &child in document.node(node).children.iter().rev() {
            stack.push((child, origin, None, false));
        }
    }
    if opened {
        out.push_str("</g>");
    }
}

/// The glyphs a formula draws more than once, with their outlines written once for `<use>` to
/// refer to.
///
/// An id is global to the HTML page that holds the `<svg>`, and a page can hold many formulas, in
/// different fonts. So the id is a hash (48 bits, so that a chance collision in a page of thousands
/// of distinct glyphs is out of the question) of the outline itself: two glyphs with one id have one
/// outline, and whichever of them the browser finds first is the right one.
struct GlyphDefs {
    /// The glyph codes drawn at least twice.
    repeated: HashSet<GlyphCode>,
    /// What has been written to `outlines` so far: the id and the scale of the glyph's face, or
    /// `None` for a glyph without an outline.
    written: HashMap<GlyphCode, Option<(u64, f32)>>,
    /// The `<path>` elements for `<defs>`, in font units with y pointing up.
    outlines: String,
}

impl GlyphDefs {
    fn new(layouts: &HashMap<NodeId, NodeLayout>) -> Self {
        let mut counts: HashMap<GlyphCode, u32> = HashMap::new();
        for layout in layouts.values() {
            for fragment in &layout.fragments {
                if let Fragment::Glyphs { glyphs, .. } = fragment {
                    for glyph in glyphs {
                        *counts.entry(glyph.glyph).or_default() += 1;
                    }
                }
            }
        }
        GlyphDefs {
            repeated: counts
                .into_iter()
                .filter(|&(_, count)| count > 1)
                .map(|(glyph, _)| glyph)
                .collect(),
            written: HashMap::new(),
            outlines: String::new(),
        }
    }

    /// The id and face scale of `glyph`, writing its outline on first use.
    fn define<F: GlyphOutlines + ?Sized>(
        &mut self,
        font: &F,
        glyph: GlyphCode,
    ) -> Option<(u64, f32)> {
        *self.written.entry(glyph).or_insert_with(|| {
            let start = self.outlines.len();
            self.outlines.push_str("<path d=\"");
            let data_start = self.outlines.len();
            let face_scale = font.write_glyph_path(glyph, &mut self.outlines);
            if self.outlines.len() == data_start {
                self.outlines.truncate(start);
                return None;
            }
            let id = outline_id(&self.outlines[data_start..]);
            let _ = write!(self.outlines, "\" id=\"{}\"/>", IdDisplay(id));
            Some((id, face_scale))
        })
    }
}

/// A hash of the outline, kept to 48 bits: eight bytes at a time through a multiply and a
/// rotation (as FxHash does), then the finalizer of MurmurHash3 so that every bit of the result
/// depends on every byte.
fn outline_id(path_data: &str) -> u64 {
    const K: u64 = 0x517c_c1b7_2722_0a95;
    let bytes = path_data.as_bytes();
    let mut chunks = bytes.chunks_exact(8);
    let mut hash = bytes.len() as u64;
    for chunk in &mut chunks {
        let word = u64::from_le_bytes(chunk.try_into().expect("a chunk of eight bytes"));
        hash = (hash.rotate_left(5) ^ word).wrapping_mul(K);
    }
    let mut tail = [0u8; 8];
    tail[..chunks.remainder().len()].copy_from_slice(chunks.remainder());
    hash = (hash.rotate_left(5) ^ u64::from_le_bytes(tail)).wrapping_mul(K);
    hash ^= hash >> 33;
    hash = hash.wrapping_mul(0xff51_afd7_ed55_8ccd);
    hash ^= hash >> 33;
    hash = hash.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    hash ^= hash >> 33;
    hash & 0xffff_ffff_ffff
}

/// An outline id as it is written: `f` and twelve hex digits.
struct IdDisplay(u64);

impl std::fmt::Display for IdDisplay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "f{:012x}", self.0)
    }
}

/// Draws a glyph from the font. Outlines are in font units with y pointing up, so they are
/// flipped and scaled to px. A glyph without outline (a space) writes nothing. With `defs`, a
/// glyph that the formula repeats is drawn with `<use>` instead of its outline.
fn write_glyph<F: GlyphOutlines + ?Sized>(
    out: &mut String,
    font: &F,
    glyph: GlyphCode,
    x: f32,
    y: f32,
    scale: f32,
    defs: Option<&mut GlyphDefs>,
) {
    let start = out.len();
    let face_scale = match defs.filter(|defs| defs.repeated.contains(&glyph)) {
        Some(defs) => {
            let Some((id, face_scale)) = defs.define(font, glyph) else {
                return;
            };
            let _ = write!(out, "<use href=\"#{}", IdDisplay(id));
            out.push('"');
            face_scale
        }
        None => {
            out.push_str("<path d=\"");
            let data_start = out.len();
            let face_scale = font.write_glyph_path(glyph, out);
            if out.len() == data_start {
                out.truncate(start);
                return;
            }
            out.push('"');
            face_scale
        }
    };
    let scale = scale * face_scale;
    out.push_str(" transform=\"translate(");
    num(out, x, COORD);
    out.push(' ');
    num(out, y, COORD);
    out.push_str(") scale(");
    num(out, scale, SCALE);
    out.push(' ');
    num(out, -scale, SCALE);
    out.push_str(")\"/>");
}
