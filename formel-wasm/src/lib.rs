//! WebAssembly bindings for `formel`.
//!
//! ```js
//! import init, { MathRenderer } from "./pkg/formel_wasm.js";
//! await init();
//! const font = new Uint8Array(await (await fetch("font.otf")).arrayBuffer());
//! const renderer = new MathRenderer(font);
//! // an <svg> for the page, on the text baseline, in the text colour, with the MathML hidden after it
//! container.innerHTML = renderer.render_latex_inline("\\frac{a}{b}", false);
//! container.innerHTML = renderer.render_inline("<math><mi>x</mi></math>");
//! ```

use formel::host::{CompositeFont, CompositeFontError, FontFace, FontFeatures, UnicodeRanges};
use formel::mathmlparser;
use formel::shaper::Shaper;
use formel::speech;
use formel::standalone::StyleOptions;
use formel::svg_renderer;
use std::collections::HashMap;
use std::rc::Rc;

use wasm_bindgen::prelude::*;

/// The result of [`MathRenderer::render`]: the SVG and where the baseline is in it.
///
/// All lengths are in font design units (see [`MathRenderer::units_per_em`]). Dividing by
/// `units_per_em` gives em of the font, which is what CSS wants.
///
/// The SVG is fitted to the formula's ink with a small margin, so that it works as a file or an
/// `<img>`, which cannot paint outside their own box; `width`, `height` and `baseline` describe
/// that image. The formula itself takes less room in a line: its box (`box_*`) leaves out the
/// margin and any ink overhanging it, such as the hook of an integral. Inline HTML should take
/// exactly the box, which is what `inlineHtml` from `@manuel-rhdt/formel-wasm/dom` does.
#[wasm_bindgen]
pub struct Rendering {
    /// The laid-out formula, from which the SVGs are written when they are read.
    laid_out: LaidOut,
    width: f32,
    height: f32,
    baseline: f32,
    /// The formula's box within the viewBox: x, y, width, height.
    formula_box: [f32; 4],
    units_per_em: u32,
}

#[wasm_bindgen]
impl Rendering {
    /// The SVG document.
    ///
    /// It is written each time this is read, not kept: read it once and keep the string.
    #[wasm_bindgen(getter)]
    pub fn svg(&self) -> String {
        self.laid_out.svg()
    }

    /// The formula's accessible name: the author's own text when the MathML carries one, otherwise
    /// its text content. Empty when the expression has no text at all.
    #[wasm_bindgen(getter)]
    pub fn alt(&self) -> String {
        self.laid_out.alt.clone()
    }

    /// The formula as an `<svg>` element for an HTML document: fitted to the formula's box, sized
    /// in em, lowered onto the text baseline, with `currentColor` as its default foreground. `inlineHtml` scales and
    /// recolours it; see [`MathRenderer::render_inline`].
    ///
    /// Like [`svg`](Self::svg) it is written each time this is read: read it once and keep the
    /// string. Reading only one of the two writes only that one.
    #[wasm_bindgen(getter)]
    pub fn inline_svg(&self) -> String {
        self.laid_out.inline_svg()
    }

    /// Width of the SVG's `viewBox`.
    #[wasm_bindgen(getter)]
    pub fn width(&self) -> f32 {
        self.width
    }

    /// Height of the SVG's `viewBox`.
    #[wasm_bindgen(getter)]
    pub fn height(&self) -> f32 {
        self.height
    }

    /// Distance from the top of the SVG's `viewBox` to the formula's alphabetic baseline.
    #[wasm_bindgen(getter)]
    pub fn baseline(&self) -> f32 {
        self.baseline
    }

    /// Distance from the left edge of the SVG's `viewBox` to the formula's box.
    #[wasm_bindgen(getter)]
    pub fn box_x(&self) -> f32 {
        self.formula_box[0]
    }

    /// Distance from the top edge of the SVG's `viewBox` to the formula's box.
    #[wasm_bindgen(getter)]
    pub fn box_y(&self) -> f32 {
        self.formula_box[1]
    }

    /// Width of the formula's box: the room it takes in a line.
    #[wasm_bindgen(getter)]
    pub fn box_width(&self) -> f32 {
        self.formula_box[2]
    }

    /// Height of the formula's box.
    #[wasm_bindgen(getter)]
    pub fn box_height(&self) -> f32 {
        self.formula_box[3]
    }

    /// The font's design units per em. Dividing `width`, `height` or `baseline` by it gives em of
    /// the font, which is what CSS wants (`inlineHtml` does this for you).
    #[wasm_bindgen(getter)]
    pub fn units_per_em(&self) -> u32 {
        self.units_per_em
    }
}

/// A formula that has been laid out. The SVGs are written from it on request, so a caller that
/// reads one of them does not pay for the other.
struct LaidOut {
    document: formel::standalone::MathDocument,
    layouts: HashMap<formel::standalone::NodeId, formel::host::NodeLayout>,
    font: Rc<CompositeFont<Rc<Shaper>>>,
    /// The accessible name, worked out once for every SVG.
    alt: String,
    /// What the renderer was set to when the formula was rendered.
    text_layer: bool,
    reuse_glyphs: bool,
    show_ink_bounds: bool,
    debug: bool,
}

impl LaidOut {
    fn units_per_em(&self) -> f32 {
        use formel::host::MathFont;

        self.font.units_per_em() as f32
    }

    /// The SVG image, fitted to the ink with a small margin.
    fn svg(&self) -> String {
        let units_per_em = self.units_per_em();
        let flags = svg_renderer::Flags {
            show_logical_bounds: self.debug,
            show_ink_bounds: self.show_ink_bounds,
            text_layer: self.text_layer,
            reuse_glyphs: self.reuse_glyphs,
            // the layout is in font units here (font_size = units_per_em), so an em is that
            margin: svg_renderer::DEFAULT_MARGIN_EM * units_per_em,
            font_size: Some(units_per_em),
            ..Default::default()
        };
        svg_renderer::render_to_string_with(
            &self.document,
            &self.layouts,
            &*self.font,
            units_per_em,
            flags,
            svg_renderer::A11y::titled(&self.alt),
        )
    }

    /// The `<svg>` for an HTML document, placed inline whatever the markup says: `inlineHtml`
    /// makes it a block on request.
    fn inline_svg(&self) -> String {
        self.inline_svg_with(svg_renderer::Inline {
            text_layer: self.text_layer,
            reuse_glyphs: self.reuse_glyphs,
            ..svg_renderer::Inline::new(self.units_per_em())
        })
    }

    fn inline_svg_with(&self, inline: svg_renderer::Inline<'_>) -> String {
        svg_renderer::render_inline_to_string(
            &self.document,
            &self.layouts,
            &*self.font,
            self.units_per_em(),
            inline,
            svg_renderer::A11y::titled(&self.alt),
        )
    }
}

/// A math font that can render MathML to SVG.
///
/// The font bytes are copied once on construction and reused for every call.
#[wasm_bindgen]
pub struct MathRenderer {
    // The shapers own their copies of the font bytes, so `free()` on the JS side releases them.
    primary: Rc<Shaper>,
    /// The faces of `add_font_face`, in the order they were added.
    added: Vec<FontFace<Rc<Shaper>>>,
    /// The primary font and the added faces, which take precedence over it and over the faces added
    /// before them.
    font: Rc<CompositeFont<Rc<Shaper>>>,
    font_features: formel::host::FontFeatures,
    text_layer: bool,
    reuse_glyphs: bool,
    show_ink_bounds: bool,
}

#[wasm_bindgen]
impl MathRenderer {
    /// Creates a renderer from the bytes of an OpenType font with a `MATH` table.
    #[wasm_bindgen(constructor)]
    pub fn new(font: &[u8]) -> Result<MathRenderer, JsError> {
        let primary = Rc::new(parse_font(font)?);
        let font =
            Rc::new(composite(&primary, &[]).map_err(|error| JsError::new(&error.to_string()))?);
        Ok(MathRenderer {
            primary,
            added: Vec::new(),
            font,
            font_features: Default::default(),
            text_layer: true,
            reuse_glyphs: false,
            show_ink_bounds: false,
        })
    }

    /// Adds a font that is used instead of the main font for some characters, like a CSS `@font-face`
    /// rule with a `unicode-range`: the font of this call is used for a character if it is in
    /// `unicode_ranges` and the font has a glyph for it, otherwise the faces added before, and last the
    /// font of the constructor. Layout constants and the size of the em are those of the font of the
    /// constructor.
    ///
    /// `unicode_ranges` is a list of pairs, the first and the last codepoint of each range:
    /// `[0x1D49C, 0x1D503]` is `U+1D49C-1D503` (the script letters). Without it the font is used for
    /// every character it has. `size_adjust` scales the glyphs of the font (1 by default, 0.9 is 90%) and
    /// `font_features` is a `font-feature-settings` value for this font. The font needs a `MATH` table.
    /// At most 255 fonts can be added.
    pub fn add_font_face(
        &mut self,
        font: &[u8],
        unicode_ranges: Option<Vec<u32>>,
        size_adjust: Option<f32>,
        font_features: Option<String>,
    ) -> Result<(), JsError> {
        let (unicode_ranges, size_adjust, font_features) = face_options(
            unicode_ranges.as_deref(),
            size_adjust,
            font_features.as_deref(),
        )
        .map_err(|message| JsError::new(&message))?;
        let face = FontFace::new(Rc::new(parse_font(font)?))
            .unicode_ranges(unicode_ranges)
            .size_adjust(size_adjust)
            .font_features(font_features);
        let mut added = self.added.clone();
        added.push(face);
        self.font = Rc::new(
            composite(&self.primary, &added).map_err(|error| JsError::new(&error.to_string()))?,
        );
        self.added = added;
        Ok(())
    }

    /// Sets OpenType features for all following renders, as a CSS `font-feature-settings`
    /// value, for example `"ss03"` (stylistic set 3: the New Computer Modern doublestruck
    /// letters) or `"ss01" 1, "cv02" 2`. An empty string or `normal` turns them off. Elements
    /// can still override it with `style="font-feature-settings: ..."`.
    pub fn set_font_features(&mut self, settings: &str) -> Result<(), JsError> {
        let settings = settings.trim();
        self.font_features = if settings.is_empty() {
            Default::default()
        } else {
            formel::standalone::parse_font_feature_settings(settings)
                .ok_or_else(|| JsError::new("invalid font-feature-settings value"))?
        };
        Ok(())
    }

    /// Turns the transparent text layer on or off for all following renders (on by default). The
    /// layer is one invisible `<text>` per token laid over the drawn glyphs, which makes a
    /// formula selectable and copyable and keeps its text in printed PDFs.
    pub fn set_text_layer(&mut self, on: bool) {
        self.text_layer = on;
    }

    /// Writes each glyph that a formula repeats once, in a `<defs>` block, and draws it with
    /// `<use>`, for all following renders (off by default). A formula that repeats glyphs gets
    /// smaller (the corpus of the tests by about a sixth); one that does not comes out as it
    /// was. The ids are hashes of the outlines, so formulas of one page can share them.
    pub fn set_reuse_glyphs(&mut self, on: bool) {
        self.reuse_glyphs = on;
    }

    /// Fills the box of every token in all following renders, for debugging the layout.
    pub fn set_show_ink_bounds(&mut self, on: bool) {
        self.show_ink_bounds = on;
    }

    /// The font's design units per em. The SVG is sized in these units.
    pub fn units_per_em(&self) -> u32 {
        use formel::host::MathFont;
        self.font.units_per_em()
    }

    /// Renders MathML to HTML that goes into a document as it is: the formula's `<svg>`, followed
    /// by the MathML itself, hidden.
    ///
    /// The `<svg>` takes exactly the room the layout gave the formula (no margin; ink overhanging
    /// the formula's box is drawn outside it), is sized in em of the surrounding text (set
    /// `font-size` on it to scale it), and defaults to `currentColor`. An inline formula sits on
    /// the text baseline. One with `display="block"` gets `class="formel-display"` and no style:
    /// the page's stylesheet places it, e.g.
    /// `.formel-display { display: block; margin: 1em auto; max-width: 100%; height: auto }`.
    /// Screen readers read its title, the formula spoken, as math.
    ///
    /// Both are wrapped in `<span class="formel">`, and the MathML goes in a
    /// `<span class="formel-source" aria-hidden="true">` that is hidden visually: search engines,
    /// scrapers and the page's own scripts still find it. It is copied in as it is, so `mathml`
    /// has to be trusted markup. [`Rendering::inline_svg`] is the `<svg>` alone.
    pub fn render_inline(&self, mathml: &str) -> Result<String, JsError> {
        self.render_inline_inner(mathml)
    }

    /// Converts LaTeX (without surrounding `$`) and renders it with
    /// [`render_inline`](Self::render_inline). The hidden MathML keeps the LaTeX in an
    /// `<annotation encoding="application/x-tex">`.
    pub fn render_latex_inline(&self, latex: &str, display: bool) -> Result<String, JsError> {
        self.render_inline(&latex_to_mathml(latex, display)?)
    }

    /// Renders a MathML string (a `<math>` element or a fragment with one root) to an SVG image:
    /// fitted to the formula's ink with a small margin, for a file or an `<img>`. Its `viewBox` is
    /// in font design units and its size in em. To put a formula into an HTML document, use
    /// [`render_inline`](Self::render_inline) instead, which also aligns it to the text.
    pub fn render_svg(&self, mathml: &str) -> Result<String, JsError> {
        Ok(self.lay_out(mathml, false)?.svg())
    }

    /// Like [`render_svg`](Self::render_svg) but also outlines the box of every element.
    pub fn render_svg_debug(&self, mathml: &str) -> Result<String, JsError> {
        Ok(self.lay_out(mathml, true)?.svg())
    }

    /// Renders MathML to SVG together with its size and baseline position.
    ///
    /// With `debug` set, the box of every element is outlined. Call `free()` on the result
    /// after reading it.
    pub fn render(&self, mathml: &str, debug: bool) -> Result<Rendering, JsError> {
        self.render_inner(mathml, debug)
    }

    /// Converts LaTeX (without surrounding `$`) and renders it, in one call.
    ///
    /// The usual path into a page: `renderer.render_latex(tex, false)`, then
    /// `inlineHtml(rendering, { size: "1.2em" })` from `@manuel-rhdt/formel-wasm/dom`.
    pub fn render_latex(&self, latex: &str, display: bool) -> Result<Rendering, JsError> {
        self.render_inner(&latex_to_mathml(latex, display)?, false)
    }
}

impl MathRenderer {
    /// Parses MathML, rejecting an empty document.
    fn parse(&self, mathml: &str) -> Result<formel::standalone::MathDocument, JsError> {
        let document = mathmlparser::parse(mathml.as_bytes())
            .map_err(|e| JsError::new(&format!("could not parse MathML: {e}")))?;
        if document.root().is_none() {
            return Err(JsError::new("the MathML document is empty"));
        }
        Ok(document)
    }

    /// Layout at a font size of one em per font unit, so that px are font units. As in MathML Core
    /// (`math { math-style: compact }`), `<math>` is inline unless it has `display="block"`.
    fn options(&self) -> StyleOptions {
        use formel::host::MathFont;

        StyleOptions {
            font_size: self.font.units_per_em() as f32,
            math_style: formel::host::MathStyle::Compact,
            font_features: self.font_features,
        }
    }

    /// The accessible name: the author's own text, else the formula read aloud.
    fn alt(&self, mathml: &str, document: &formel::standalone::MathDocument) -> String {
        let root = document.root().expect("checked in parse");
        authored_alt_text(mathml).unwrap_or_else(|| speech::speak_document(document, root))
    }

    fn render_inline_inner(&self, mathml: &str) -> Result<String, JsError> {
        let laid_out = self.lay_out(mathml, false)?;
        let root = laid_out.document.root().expect("checked in parse");
        let display = laid_out.document.attribute(root, "display") == Some("block");
        // a fragment is wrapped, as the parser does, so that the page gets a `<math>` element
        let mathml = mathml.trim();
        let source = if mathml.starts_with("<math") {
            std::borrow::Cow::Borrowed(mathml)
        } else {
            std::borrow::Cow::Owned(format!("<math>{mathml}</math>"))
        };
        Ok(laid_out.inline_svg_with(svg_renderer::Inline {
            display,
            source: Some(&source),
            text_layer: self.text_layer,
            reuse_glyphs: self.reuse_glyphs,
            ..svg_renderer::Inline::new(laid_out.units_per_em())
        }))
    }

    /// Parses and lays out a formula, and works out its accessible name.
    fn lay_out(&self, mathml: &str, debug: bool) -> Result<LaidOut, JsError> {
        let document = self.parse(mathml)?;
        let mut typeset = formel::layout(&document, &*self.font, self.options());
        let layouts = std::mem::take(&mut typeset.layouts);
        drop(typeset);
        let alt = self.alt(mathml, &document);
        Ok(LaidOut {
            document,
            layouts,
            font: Rc::clone(&self.font),
            alt,
            text_layer: self.text_layer,
            reuse_glyphs: self.reuse_glyphs,
            show_ink_bounds: self.show_ink_bounds,
            debug,
        })
    }

    fn render_inner(&self, mathml: &str, debug: bool) -> Result<Rendering, JsError> {
        let laid_out = self.lay_out(mathml, debug)?;
        let units_per_em = laid_out.units_per_em();
        let root = laid_out.document.root().expect("checked above");
        let root_layout = &laid_out.layouts[&root];
        let margin = svg_renderer::DEFAULT_MARGIN_EM * units_per_em;
        let view = svg_renderer::view_box(root_layout, margin);
        Ok(Rendering {
            width: view.size.width,
            height: view.size.height,
            baseline: root_layout.baseline - view.origin.y,
            // the root's box is at (0, 0) in the layout's coordinates
            formula_box: [
                -view.origin.x,
                -view.origin.y,
                root_layout.size.width,
                root_layout.size.height,
            ],
            units_per_em: units_per_em as u32,
            laid_out,
        })
    }
}

fn parse_font(data: &[u8]) -> Result<Shaper, JsError> {
    Shaper::from_slice(data, 0)
        .ok_or_else(|| JsError::new("not a valid font with an OpenType MATH table"))
}

/// The font of the constructor and the added faces, the last added first.
fn composite(
    primary: &Rc<Shaper>,
    added: &[FontFace<Rc<Shaper>>],
) -> Result<CompositeFont<Rc<Shaper>>, CompositeFontError> {
    let mut faces: Vec<_> = added.iter().rev().cloned().collect();
    faces.push(FontFace::new(primary.clone()));
    let primary = faces.len() - 1;
    CompositeFont::new(faces, primary)
}

/// The options of `add_font_face`, checked.
fn face_options(
    unicode_ranges: Option<&[u32]>,
    size_adjust: Option<f32>,
    font_features: Option<&str>,
) -> Result<(UnicodeRanges, f32, FontFeatures), String> {
    let unicode_ranges = match unicode_ranges {
        None | Some([]) => UnicodeRanges::all(),
        Some(numbers) => {
            if numbers.len() % 2 != 0 {
                return Err("unicode ranges are pairs of the first and the last codepoint".into());
            }
            let ranges: Vec<_> = numbers.chunks(2).map(|pair| pair[0]..=pair[1]).collect();
            if ranges
                .iter()
                .any(|range| range.start() > range.end() || *range.end() > 0x10FFFF)
            {
                return Err(
                    "a unicode range must go from a codepoint up to one at most U+10FFFF".into(),
                );
            }
            UnicodeRanges::new(ranges)
        }
    };
    let size_adjust = size_adjust.unwrap_or(1.0);
    if !(size_adjust.is_finite() && size_adjust > 0.0) {
        return Err("size adjust must be a positive number".into());
    }
    let font_features = match font_features.map(str::trim) {
        None | Some("") | Some("normal") => FontFeatures::default(),
        Some(settings) => formel::standalone::parse_font_feature_settings(settings)
            .ok_or("invalid font-feature-settings value")?,
    };
    Ok((unicode_ranges, size_adjust, font_features))
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn renderer() -> MathRenderer {
        MathRenderer::new(include_bytes!("../../tests/testfiles/latinmodern-math.otf"))
            .unwrap_or_else(|_| panic!("test font must load"))
    }

    #[test]
    fn renders_latex_text_size_changes() {
        let r = renderer();
        let markup = latex_to_mathml(r"\text{\large x}", false)
            .unwrap_or_else(|_| panic!("conversion failed"));
        assert!(markup.contains("font-size:120%"), "{markup}");

        let large = r
            .render(&markup, false)
            .unwrap_or_else(|_| panic!("render failed"));
        let normal = r
            .render_latex(r"\text{x}", false)
            .unwrap_or_else(|_| panic!("render failed"));
        assert!((large.box_width() / normal.box_width() - 1.2).abs() < 1e-5);
    }

    #[test]
    fn text_layer_can_be_turned_off() {
        let mathml = "<math><mi>x</mi><mo>+</mo><mn>1</mn></math>";
        let mut r = renderer();
        for svg in [
            r.render_svg(mathml).ok().unwrap(),
            r.render_inline(mathml).ok().unwrap(),
        ] {
            assert!(svg.contains("<text"), "on by default: {svg}");
        }
        r.set_text_layer(false);
        for svg in [
            r.render_svg(mathml).ok().unwrap(),
            r.render_inline(mathml).ok().unwrap(),
        ] {
            assert!(!svg.contains("<text"), "{svg}");
        }
    }

    #[test]
    fn repeated_glyphs_can_be_written_once() {
        let mathml = "<math><mi>x</mi><mo>+</mo><mi>x</mi></math>";
        let mut r = renderer();
        for svg in [
            r.render_svg(mathml).ok().unwrap(),
            r.render_inline(mathml).ok().unwrap(),
        ] {
            assert!(!svg.contains("<use"), "off by default: {svg}");
        }
        r.set_reuse_glyphs(true);
        for svg in [
            r.render_svg(mathml).ok().unwrap(),
            r.render_inline(mathml).ok().unwrap(),
        ] {
            assert!(
                svg.contains("<defs>") && svg.matches("<use").count() == 2,
                "{svg}"
            );
        }
        // a setting is kept with the rendering it was made for
        let rendering = r.render(mathml, false).ok().unwrap();
        r.set_reuse_glyphs(false);
        assert!(rendering.svg().contains("<use"));
    }

    #[test]
    fn renders_svg() {
        let svg = renderer()
            .render_svg("<math><mfrac><mi>x</mi><mn>2</mn></mfrac></math>")
            .unwrap_or_else(|_| panic!("render failed"));
        assert!(svg.starts_with("<svg"), "{svg}");
        assert!(svg.contains("<path"), "glyph outlines expected");
        assert!(svg.contains("<rect"), "fraction rule expected");
    }

    #[test]
    fn renders_latex_textcolor() {
        let r = renderer();
        let markup = latex_to_mathml(r"\textcolor{red}{x}+y", false)
            .unwrap_or_else(|_| panic!("conversion failed"));
        for svg in [
            r.render_svg(&markup).ok().unwrap(),
            r.render_inline(&markup).ok().unwrap(),
        ] {
            assert_eq!(svg.matches("fill=\"rgb(255, 0, 0)\"").count(), 1, "{svg}");
        }
    }

    #[test]
    fn paints_mathml_colors_and_backgrounds() {
        let svg = renderer()
            .render_svg(concat!(
                r##"<math mathcolor="blue"><mstyle mathbackground="#ffc">"##,
                r#"<mfrac mathcolor="orange" style="COLOR: red !important; color: lime; color: bogus">"#,
                r#"<mi mathcolor="green" style="color: bogus">x</mi>"#,
                r#"<mn mathbackground="orange" style="background: rgba(1, 2, 3, 0.5); color: currentColor; background-color: bogus">2</mn>"#,
                r#"</mfrac><menclose notation="updiagonalstrike"><mi>a</mi></menclose></mstyle>"#,
                r#"<mfenced mathcolor="purple"><mi>b</mi></mfenced>"#,
                r#"<mphantom mathbackground="orange"><mi mathbackground="orange">c</mi></mphantom></math>"#,
            ))
            .unwrap_or_else(|_| panic!("render failed"));

        let background = svg.find(r#"fill="rgb(255, 255, 204)""#).unwrap();
        let child_background = svg.find(r#"fill="rgba(1, 2, 3, 0.5)""#).unwrap();
        assert!(background < child_background && child_background < svg.find("<path").unwrap());
        assert_eq!(svg.matches(r#"fill="rgb(255, 0, 0)""#).count(), 2, "{svg}");
        assert_eq!(svg.matches(r#"fill="rgb(0, 128, 0)""#).count(), 1, "{svg}");
        assert_eq!(
            svg.matches(r#"fill="rgb(128, 0, 128)""#).count(),
            3,
            "{svg}"
        );
        assert!(svg.contains(r#"stroke="rgb(0, 0, 255)""#), "{svg}");
        assert!(!svg.contains(r#"fill="rgb(255, 165, 0)""#), "{svg}");
    }

    /// The formula's box is what the layout gave the root: inside the image, apart from the margin
    /// and the ink overhanging it.
    #[test]
    fn formula_box_leaves_out_margin_and_overhang() {
        let r = renderer();
        let margin = svg_renderer::DEFAULT_MARGIN_EM * r.units_per_em() as f32;
        let f = r
            .render(
                r#"<math><mpadded width="0.5width"><mi>f</mi></mpadded></math>"#,
                false,
            )
            .unwrap_or_else(|_| panic!("render failed"));
        assert!((f.box_y() - margin).abs() < 1e-3);
        assert!((f.height() - f.box_height() - 2.0 * margin).abs() < 1e-3);
        assert!(f.box_x() >= margin - 1e-3);
        // The reduced layout width leaves some ink outside the box.
        assert!(f.width() - f.box_width() > 2.0 * margin + 1.0);
    }

    /// The inline SVG goes into HTML as it is: fitted to the box, on the baseline or a block as
    /// the markup says, in the text colour, named.
    #[test]
    fn inline_svg_is_ready_for_html() {
        let r = renderer();
        let inline = r
            .render_latex_inline("\\frac{a}{b}", false)
            .unwrap_or_else(|_| panic!("render failed"));
        let inline = inline
            .strip_prefix("<span class=\"formel\">")
            .unwrap_or_else(|| panic!("{inline}"));
        let open = &inline[..inline.find('>').unwrap()];
        assert!(open.starts_with("<svg"), "{open}");
        assert!(open.contains("role=\"math\""), "{open}");
        assert!(open.contains("viewBox=\"0 0 "), "{open}");
        assert!(open.contains("overflow=\"visible\""), "{open}");
        assert!(open.contains("style=\"vertical-align:-0."), "{open}");
        assert!(open.contains("em\" "), "sized in em: {open}");
        assert!(inline.contains("fill=\"currentColor\""));
        assert!(inline.contains("<title>"), "{inline}");
        // the MathML follows, hidden, with the LaTeX in it
        let source = inline.split("</svg>").nth(1).unwrap();
        assert!(
            source.starts_with("<span class=\"formel-source\" aria-hidden=\"true\""),
            "{source}"
        );
        assert!(source.contains("<math"), "{source}");
        assert!(
            source.contains("<annotation encoding=\"application/x-tex\">\\frac{a}{b}</annotation>"),
            "{source}"
        );

        let block = r
            .render_latex_inline("\\frac{a}{b}", true)
            .unwrap_or_else(|_| panic!("render failed"));
        let open = &block[..block.find("<title>").unwrap()];
        assert!(open.starts_with("<span class=\"formel\"><svg "), "{block}");
        assert!(open.contains(" class=\"formel-display\""), "{block}");
        assert!(!open.contains("style="), "placed by the page: {open}");

        // a fragment comes back as a <math> element
        let fragment = r
            .render_inline("<mi>x</mi>")
            .unwrap_or_else(|_| panic!("render failed"));
        assert!(
            fragment.contains("\"><math><mi>x</mi></math></span></span>"),
            "{fragment}"
        );

        // the rendering carries the same element, placed inline
        let rendering = r
            .render("<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>", false)
            .unwrap_or_else(|_| panic!("render failed"));
        let size = format!(
            "height=\"{:.3}em\"",
            rendering.box_height() / r.units_per_em() as f32
        );
        assert!(
            rendering.inline_svg().contains(&size),
            "{}",
            rendering.inline_svg()
        );
    }

    #[test]
    fn alt_text_prefers_the_author() {
        assert_eq!(
            alt_text(r#"<math alttext="x squared"><msup><mi>x</mi><mn>2</mn></msup></math>"#),
            "x squared"
        );
        assert_eq!(
            alt_text(
                r#"<math><semantics><msup><mi>x</mi><mn>2</mn></msup><annotation encoding="text/plain">x squared</annotation></semantics></math>"#
            ),
            "x squared"
        );
        assert_eq!(alt_text("<math><mi>x</mi></math>"), "x");
        // Without an author's name, the formula is read from its structure.
        assert_eq!(
            alt_text("<math><mi>x</mi><mo>&#x2212;</mo><mn>1</mn></math>"),
            "x minus 1"
        );
        assert_eq!(
            alt_text("<math><msqrt><mi>x</mi><mo>+</mo><mn>1</mn></msqrt></math>"),
            "the square root of x plus 1"
        );
        // Markup that does not parse still gets its text content, with references decoded
        // ("x−1", not "x&#x2212;1").
        assert_eq!(
            alt_text("<math><mi>x</mi><mo>&#x2212;</mo><mn>1</mn></mrow>"),
            "x\u{2212}1"
        );
        assert_eq!(alt_text(""), "");
    }

    #[test]
    fn rendering_carries_an_accessible_name() {
        let out = renderer()
            .render(
                r#"<math alttext="x over two"><mfrac><mi>x</mi><mn>2</mn></mfrac></math>"#,
                false,
            )
            .unwrap_or_else(|_| panic!("render failed"));
        assert_eq!(out.alt(), "x over two");
        let svg = out.svg();
        assert!(svg.contains(r#"role="img""#), "{svg}");
        assert!(svg.contains("<title>x over two</title>"), "{svg}");
    }

    /// The SVGs are written when they are read, so each is what the one-call methods return, and
    /// reading one does not depend on having read the other.
    #[test]
    fn a_rendering_writes_each_svg_when_read() {
        let r = renderer();
        let markup = "<math><mfrac><mi>x</mi><mn>2</mn></mfrac></math>";
        let out = r
            .render(markup, false)
            .unwrap_or_else(|_| panic!("render failed"));
        // reading the inline SVG first, and twice, changes neither
        let inline = out.inline_svg();
        assert_eq!(out.inline_svg(), inline);
        let svg = out.svg();
        assert_eq!(svg, r.render_svg(markup).unwrap_or_else(|_| panic!()));
        assert_eq!(out.svg(), svg);
        assert!(
            svg.starts_with("<svg ") && !svg.contains("class=\"formel-display\""),
            "{svg}"
        );
        let page = r.render_inline(markup).unwrap_or_else(|_| panic!());
        assert!(page.contains(&inline), "{page}\n{inline}");
    }

    /// A rendering keeps the settings of the renderer from when it was made.
    #[test]
    fn a_rendering_keeps_the_settings_it_was_made_with() {
        let mut r = renderer();
        let markup = "<math><mi>x</mi></math>";
        let with_text = r.render(markup, false).unwrap_or_else(|_| panic!());
        r.set_text_layer(false);
        let without_text = r.render(markup, false).unwrap_or_else(|_| panic!());
        assert!(with_text.svg().contains("<text"));
        assert!(with_text.inline_svg().contains("<text"));
        assert!(!without_text.svg().contains("<text"));
        assert!(!without_text.inline_svg().contains("<text"));
    }

    /// The guard P0 asked for: whatever the input, a rendered SVG carries a name and declares itself
    /// an image. Runs over every demo equation, so a regression in the fallback shows up in CI
    /// rather than in a screen reader.
    #[test]
    fn every_demo_equation_renders_an_accessible_svg() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/equations");
        let r = renderer();
        let mut paths: Vec<_> = std::fs::read_dir(dir)
            .unwrap_or_else(|e| panic!("demo equations must be readable: {e}"))
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("xml"))
            .collect();
        paths.sort();
        assert!(!paths.is_empty(), "expected demo equations");
        for path in paths {
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            let mathml = std::fs::read_to_string(&path).unwrap();
            let out = r
                .render(&mathml, false)
                .unwrap_or_else(|_| panic!("{name}: render failed"));
            assert!(
                !out.alt().trim().is_empty(),
                "{name}: the accessible name is empty"
            );
            let svg = out.svg();
            assert!(svg.contains(r#"role="img""#), "{name}: no role: {svg}");
            let title = svg
                .find("<title>")
                .unwrap_or_else(|| panic!("{name}: no <title>"));
            // The title has to come before the drawing: some readers take the first child only.
            assert_eq!(
                svg[..title].matches('<').count(),
                1,
                "{name}: <title> is not the SVG's first child"
            );
        }
    }

    #[test]
    fn every_demo_font_loads_and_renders() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/fonts");
        let mut count = 0;
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if !matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("otf" | "ttf")
            ) {
                continue;
            }
            let name = path.display().to_string();
            let font = std::fs::read(&path).unwrap();
            let renderer =
                MathRenderer::new(&font).unwrap_or_else(|_| panic!("{name}: no MATH table"));
            let svg = convert_latex(r"\sum_{i=0}^n \frac{x_i}{\sqrt{2}} \left(a+b\right)", true)
                .and_then(|m| {
                    renderer
                        .render_svg(&m)
                        .map_err(|_| "render failed".to_string())
                })
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(svg.contains("<path"), "{name}");
            count += 1;
        }
        assert!(count >= 5, "expected the demo fonts, found {count}");
    }

    #[test]
    fn render_latex_is_one_call() {
        let r = renderer();
        let result = r
            .render_latex(r"\frac{a}{b}", false)
            .unwrap_or_else(|_| panic!("LaTeX should convert and render"));
        assert!(result.svg().starts_with("<svg"));
        assert!(result.svg().contains("<path"));
        // the em a caller needs for CSS comes with the rendering
        assert_eq!(result.units_per_em(), r.units_per_em());
        assert!(result.baseline() > 0.0 && result.baseline() < result.height());
        // the LaTeX error path is `reports_latex_errors` above: building a `JsError` needs a
        // JavaScript engine, so it cannot be asserted on the native target
    }

    #[test]
    fn rendering_reports_size_and_baseline() {
        let r = renderer();
        let result = r
            .render("<math><mfrac><mi>x</mi><mn>2</mn></mfrac></math>", false)
            .unwrap_or_else(|_| panic!());
        let svg = result.svg();
        let (w, h) = (result.width(), result.height());
        assert!(
            svg.contains(&format!("{} {}", w, h)),
            "viewBox should match: {svg}"
        );
        // sized in em, so the formula follows the font size of the text around it
        assert!(
            svg.contains("width=\"") && svg.contains("em\""),
            "the SVG should carry a width in em: {svg}"
        );
        // the baseline is inside the box, and a fraction has stuff below it
        assert!(result.baseline() > 0.0 && result.baseline() < h);
        // a lone `x` sits on the baseline, so there is hardly anything below it
        let x = r
            .render("<math><mi>x</mi></math>", false)
            .unwrap_or_else(|_| panic!());
        assert!(x.height() - x.baseline() < 0.3 * r.units_per_em() as f32);
    }

    #[test]
    fn math_is_inline_unless_display_block() {
        let r = renderer();
        let size = |mathml: &str| {
            let out = r
                .render(mathml, false)
                .unwrap_or_else(|_| panic!("{mathml}"));
            (out.width(), out.height())
        };
        let sum = "<munderover><mo>∑</mo><mi>a</mi><mi>b</mi></munderover>";
        let inline = size(&format!("<math>{sum}</math>"));
        let block = size(&format!("<math display=\"block\">{sum}</math>"));
        assert_eq!(
            inline,
            size(&format!("<math display=\"inline\">{sum}</math>"))
        );
        // inline: small operator with limits at the side; display: large with limits stacked
        assert!(
            inline.1 < block.1 && inline.0 > block.0,
            "{inline:?} {block:?}"
        );
        // and the LaTeX switch maps onto it (math-core sets the operator spacing, so compare
        // only the heights)
        let latex = |display| size(&convert_latex(r"\sum_a^b", display).unwrap()).1;
        assert_eq!(latex(false), inline.1);
        assert_eq!(latex(true), block.1);
    }

    #[test]
    fn debug_output_has_boxes() {
        let r = renderer();
        let mathml = "<math><mi>x</mi></math>";
        let plain = r.render_svg(mathml).unwrap_or_else(|_| panic!());
        let debug = r.render_svg_debug(mathml).unwrap_or_else(|_| panic!());
        assert!(debug.len() > plain.len());
    }

    #[test]
    fn renders_the_demo_formula() {
        let html = include_str!("../../web/index.html");
        let start = html.find("<math").expect("demo has MathML");
        let end = html.find("</math>").expect("demo has MathML") + "</math>".len();
        let svg = renderer()
            .render_svg(&html[start..end])
            .unwrap_or_else(|_| panic!("demo formula failed"));
        assert!(svg.contains("<path"));
    }
}

/// Converts LaTeX math (without surrounding `$`) to a MathML string.
///
/// With `display` set, the formula is typeset in display style (as in `\[ ... \]`).
#[wasm_bindgen]
pub fn latex_to_mathml(latex: &str, display: bool) -> Result<String, JsError> {
    convert_latex(latex, display).map_err(|e| JsError::new(&e))
}

fn convert_latex(latex: &str, display: bool) -> Result<String, String> {
    convert_latex_raw(latex, display)?
        .map(adapt_for_this_renderer)
        .map(|mathml| with_tex_annotation(mathml, latex))
        .map_err(|e| format!("LaTeX error: {e}"))
}

/// Keeps the LaTeX source in the MathML, the standard way: the content goes into
/// `<semantics>` with an `<annotation encoding="application/x-tex">`.
///
/// `<math display="block"><mi>x</mi></math>` becomes
/// `<math display="block"><semantics><mrow><mi>x</mi></mrow><annotation
/// encoding="application/x-tex">x</annotation></semantics></math>`.
///
/// Renderers (this one included) lay out only the first child of `<semantics>`, and the
/// accessible name ignores this annotation, which is not `text/plain`, so neither changes. An
/// empty formula is left alone.
fn with_tex_annotation(mathml: String, latex: &str) -> String {
    let Some(open_end) = mathml.find('>').map(|i| i + 1) else {
        return mathml;
    };
    let Some(close_start) = mathml.rfind("</math>") else {
        return mathml;
    };
    if !mathml.starts_with("<math") || close_start < open_end {
        return mathml;
    }
    let content = &mathml[open_end..close_start];
    if content.trim().is_empty() {
        return mathml;
    }
    let tex = latex
        .trim()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "{}<semantics><mrow>{content}</mrow><annotation encoding=\"application/x-tex\">{tex}</annotation></semantics></math>",
        &mathml[..open_end]
    )
}

/// Where in `latex` the conversion fails, as `[start, end]` in UTF-16 code units (the indices
/// of a JavaScript string, e.g. for `textarea.setSelectionRange`). `undefined` if it converts.
#[wasm_bindgen]
pub fn latex_error_range(latex: &str, display: bool) -> Option<Vec<u32>> {
    let error = convert_latex_raw(latex, display).ok()?.err()?;
    let utf16 = |byte: usize| {
        let byte = byte.min(latex.len());
        // a range may in principle end inside a character; round down to a boundary
        let byte = (0..=byte)
            .rev()
            .find(|&b| latex.is_char_boundary(b))
            .unwrap_or(0);
        latex[..byte].encode_utf16().count() as u32
    };
    Some(vec![utf16(error.0.start), utf16(error.0.end)])
}

/// The accessible name for a formula.
///
/// The author's own text wins: an `<annotation encoding="text/plain">` inside `<semantics>`, or an
/// `alttext` attribute on `<math>` — MathML defines both for exactly this. Failing that, the
/// formula is read aloud from its structure ([`formel::speech`]: "x plus 1", "the square root of
/// x"). Only markup that does not parse falls back to its bare text content, so even that gets a
/// name.
pub fn alt_text(mathml: &str) -> String {
    authored_alt_text(mathml)
        .or_else(|| {
            let document = mathmlparser::parse(mathml.as_bytes()).ok()?;
            let root = document.root()?;
            // Nothing to read: an empty name, not "blank".
            if document.node(root).children.is_empty() {
                return None;
            }
            Some(speech::speak_document(&document, root))
        })
        .unwrap_or_else(|| text_content(mathml))
}

/// The author's accessible name: a `text/plain` annotation or the `alttext` of `<math>`.
fn authored_alt_text(mathml: &str) -> Option<String> {
    annotation_text(mathml).or_else(|| attribute_value(mathml, "alttext"))
}

/// The body of the first `<annotation>` whose encoding is `text/plain`.
fn annotation_text(mathml: &str) -> Option<String> {
    let mut rest = mathml;
    while let Some(start) = rest.find("<annotation") {
        let after = &rest[start + "<annotation".len()..];
        let tag_end = after.find('>')?;
        let tag = &after[..tag_end];
        let body = &after[tag_end + 1..];
        let text_end = body.find("</annotation")?;
        rest = &body[text_end..];
        if tag.to_ascii_lowercase().contains("text/plain") {
            let text = collapse(&decode_entities(&body[..text_end]));
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    None
}

/// The value of an attribute on the root `<math>` element.
fn attribute_value(mathml: &str, name: &str) -> Option<String> {
    let start = mathml.find("<math")?;
    let tag = &mathml[start..];
    let tag = &tag[..tag.find('>')?];
    for quote in ['"', '\''] {
        let needle = format!("{name}={quote}");
        if let Some(i) = tag.find(&needle) {
            let rest = &tag[i + needle.len()..];
            if let Some(j) = rest.find(quote) {
                let text = collapse(&decode_entities(&rest[..j]));
                if !text.is_empty() {
                    return Some(text);
                }
            }
        }
    }
    None
}

/// Everything that is text rather than markup, with whitespace collapsed.
fn text_content(mathml: &str) -> String {
    let mut out = String::new();
    let mut rest = mathml;
    loop {
        match rest.find('<') {
            Some(i) => {
                out.push_str(&rest[..i]);
                rest = &rest[i..];
                if rest.starts_with("<!--") {
                    match rest.find("-->") {
                        Some(k) => {
                            rest = &rest[k + 3..];
                            continue;
                        }
                        None => break,
                    }
                }
                match rest.find('>') {
                    Some(k) => rest = &rest[k + 1..],
                    None => break,
                }
            }
            None => {
                out.push_str(rest);
                break;
            }
        }
    }
    collapse(&decode_entities(&out))
}

/// Decodes the character references that carry meaning in a name. Unknown named entities are left
/// as written rather than dropped, so a name that says `&minus;` is visibly wrong instead of silently
/// shorter than the markup.
fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        // A reference is short; `;` further away than this is ordinary text.
        let decoded = tail
            .find(';')
            .filter(|end| *end <= 10)
            .and_then(|end| decode_reference(&tail[1..end]).map(|c| (c, end + 1)));
        match decoded {
            Some((character, len)) => {
                out.push(character);
                rest = &tail[len..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// One character reference body: `#8722`, `#x2212` or a name.
fn decode_reference(body: &str) -> Option<char> {
    if let Some(number) = body.strip_prefix('#') {
        let code = match number
            .strip_prefix('x')
            .or_else(|| number.strip_prefix('X'))
        {
            Some(hexadecimal) => u32::from_str_radix(hexadecimal, 16).ok()?,
            None => number.parse::<u32>().ok()?,
        };
        return char::from_u32(code);
    }
    Some(match body {
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        "amp" => '&',
        _ => return None,
    })
}

/// One line, single spaces.
fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

type LatexResult = Result<String, Box<math_core::LatexError>>;

fn convert_latex_raw(latex: &str, display: bool) -> Result<LatexResult, String> {
    use math_core::{LatexToMathML, MathCoreConfig, MathDisplay};
    let config = MathCoreConfig {
        allow_unreliable_rendering: true,
        ..Default::default()
    };
    let converter = LatexToMathML::new(config, Vec::new())
        .map_err(|e| format!("invalid macro definition: {e:?}"))?;
    let display = if display {
        MathDisplay::Block
    } else {
        MathDisplay::Inline
    };
    Ok(converter
        .convert_with_local_state(latex, display)
        .map(|result| result.mathml))
}

/// math-core targets browsers implementing MathML Core. One detail differs from what this
/// renderer expects:
///
/// - TeX adds the italic correction of a letter before the next letter (`b` and `c` in `abc`).
///   MathML Core adds it before the next child of a row only if that child is not slanted, so
///   between two slanted letters there is none. [`separate_letters`] puts an empty `<mspace/>`
///   between them: it is not slanted, so it receives the correction, and it takes no room itself.
fn adapt_for_this_renderer(mathml: String) -> String {
    separate_letters(&mathml)
}

/// Puts `<mspace/>` between two neighbouring single-character `<mi>`s of a row, as in `abc`, so
/// that the first one's italic correction is applied (see [`adapt_for_this_renderer`]).
///
/// Only children of elements that lay out their children as a row are separated: in
/// `<msub><mi>x</mi><mi>i</mi></msub>` or `<munderover>` the two letters are the arguments of the
/// element, and a third child would break it. Only the bare `<mi>x</mi>` form is matched: letters
/// with attributes (`mathvariant="normal"`) are upright, and so are words like `<mi>sin</mi>`.
/// Whether a letter has a correction is up to the font; where it has none, the marker changes
/// nothing.
fn separate_letters(mathml: &str) -> String {
    /// Elements that lay all their children out in a row (`<msqrt>` and the rest by inferred
    /// `<mrow>`).
    const ROWS: [&str; 9] = [
        "math", "mrow", "mstyle", "msqrt", "mtd", "mpadded", "mphantom", "menclose", "merror",
    ];
    /// The length of the `<mi>x</mi>` at the start of `markup`, for one character `x` that is
    /// not markup or an entity.
    fn bare_letter(markup: &str) -> Option<usize> {
        let letter = markup.strip_prefix("<mi>")?.chars().next()?;
        let end = "<mi>".len() + letter.len_utf8();
        (!matches!(letter, '<' | '>' | '&') && markup[end..].starts_with("</mi>"))
            .then_some(end + "</mi>".len())
    }

    let mut out = String::with_capacity(mathml.len() + 32);
    // the open elements, each with whether its latest child is a bare letter
    let mut open: Vec<(&str, bool)> = vec![("", false)];
    let mut rest = mathml;
    while !rest.is_empty() {
        let Some(tag_start) = rest.find('<') else {
            out.push_str(rest);
            break;
        };
        if tag_start > 0 {
            // text between tags: not a letter element
            out.push_str(&rest[..tag_start]);
            open.last_mut().expect("root").1 = false;
            rest = &rest[tag_start..];
        }
        if let Some(len) = bare_letter(rest) {
            let (parent, after_letter) = open.last_mut().expect("root");
            if *after_letter && ROWS.contains(parent) {
                out.push_str("<mspace/>");
            }
            *after_letter = true;
            out.push_str(&rest[..len]);
            rest = &rest[len..];
            continue;
        }
        let Some(tag_end) = rest.find('>') else {
            out.push_str(rest);
            break;
        };
        let tag = &rest[..=tag_end];
        if tag.starts_with("</") {
            if open.len() > 1 {
                open.pop();
            }
            open.last_mut().expect("root").1 = false;
        } else {
            open.last_mut().expect("root").1 = false;
            if !tag.ends_with("/>") && !tag.starts_with("<!") && !tag.starts_with("<?") {
                let name = tag[1..]
                    .split(|c: char| c.is_whitespace() || c == '>')
                    .next();
                open.push((name.unwrap_or(""), false));
            }
        }
        out.push_str(tag);
        rest = &rest[tag_end + 1..];
    }
    out
}

#[cfg(test)]
mod latex_tests {
    use super::tests::renderer;
    use super::*;

    fn svg(renderer: &MathRenderer, latex: &str) -> String {
        let mathml = convert_latex(latex, true).unwrap_or_else(|e| panic!("{e}"));
        renderer
            .render_svg(&mathml)
            .unwrap_or_else(|_| panic!("render failed for {latex}"))
    }

    fn view_box(svg: &str) -> Vec<f32> {
        let start = svg.find("viewBox=\"").expect("viewBox") + "viewBox=\"".len();
        svg[start..]
            .split('"')
            .next()
            .unwrap()
            .split_whitespace()
            .map(|n| n.parse().unwrap())
            .collect()
    }

    fn view_box_width(svg: &str) -> f32 {
        view_box(svg)[2]
    }

    #[test]
    fn neighbouring_letters_are_separated_for_their_italic_correction() {
        assert_eq!(
            separate_letters("<math><mi>a</mi><mi>b</mi><mi>c</mi></math>"),
            "<math><mi>a</mi><mspace/><mi>b</mi><mspace/><mi>c</mi></math>"
        );
        // Greek and other multi-byte letters count as one, and so do rows of other elements
        assert_eq!(
            separate_letters("<msqrt><mi>f</mi><mi>α</mi></msqrt>"),
            "<msqrt><mi>f</mi><mspace/><mi>α</mi></msqrt>"
        );
        assert_eq!(
            separate_letters("<mrow><mi>a</mi><mi>b</mi><mo>+</mo><mi>c</mi><mi>d</mi></mrow>"),
            "<mrow><mi>a</mi><mspace/><mi>b</mi><mo>+</mo><mi>c</mi><mspace/><mi>d</mi></mrow>"
        );
        // not where the letters are arguments of an element rather than a row
        for unchanged in [
            "<msub><mi>x</mi><mi>i</mi></msub>",
            "<msubsup><mi>x</mi><mi>i</mi><mi>j</mi></msubsup>",
            "<mfrac><mi>a</mi><mi>b</mi></mfrac>",
            "<munderover><mo>∑</mo><mi>a</mi><mi>b</mi></munderover>",
            "<mroot><mi>x</mi><mi>n</mi></mroot>",
            // not between a letter and anything else, or around words and upright letters
            "<mrow><mi>f</mi><mn>2</mn></mrow>",
            "<mrow><mi>f</mi><mo>+</mo><mi>x</mi></mrow>",
            "<mrow><mi>f</mi><mrow><mi>x</mi></mrow></mrow>",
            "<mrow><mi>sin</mi><mi>x</mi></mrow>",
            "<mrow><mi>x</mi><mi>sin</mi></mrow>",
            "<mrow><mi mathvariant=\"normal\">n</mi><mi>x</mi></mrow>",
            "<mrow><mi>x</mi><mi mathvariant=\"normal\">n</mi></mrow>",
            "<mrow><mi>&amp;</mi><mi>x</mi></mrow>",
        ] {
            assert_eq!(separate_letters(unchanged), unchanged);
        }
    }

    #[test]
    fn converts_common_formulas() {
        let r = renderer();
        for latex in [
            r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}",
            r"\sum_{n=1}^\infty \frac1{n^2} = \frac{\pi^2}{6}",
            r"\int_0^\infty e^{-x^2}\,dx",
            r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
            r"\mathbb{R}\ \mathcal{L}\ \hat{x}\ \overline{AB}\ \left(\frac12\right)",
            r"\begin{aligned} a &= b + c \\ &= d \end{aligned}",
        ] {
            assert!(svg(&r, latex).contains("<path"), "{latex}");
        }
    }

    #[test]
    fn reports_latex_errors() {
        assert!(convert_latex(r"\frac{1", true).is_err());
        assert!(convert_latex(r"\notacommand", true).is_err());
    }

    #[test]
    fn error_range_points_into_the_source() {
        assert_eq!(latex_error_range(r"\frac{1}{2}", true), None);
        let src = r"x + \notacommand y";
        let range = latex_error_range(src, true).expect("error expected");
        assert_eq!(&src[range[0] as usize..range[1] as usize], r"\notacommand");
        // indices count UTF-16 code units, like JavaScript strings
        let src = "αβ + \\notacommand";
        let range = latex_error_range(src, true).expect("error expected");
        let units: Vec<u16> = src.encode_utf16().collect();
        let marked = String::from_utf16(&units[range[0] as usize..range[1] as usize]).unwrap();
        assert_eq!(marked, r"\notacommand");
    }

    #[test]
    fn overline_is_drawn_above_the_base() {
        // math-core writes `\overline` with U+0332, the one line MathML Core stretches
        // horizontally; the renderer draws it as U+0305 COMBINING OVERLINE.
        let r = renderer();
        let overline = svg(&r, r"\overline{AB}");
        let combining = r
            .render_svg(
                "<math display=\"block\"><mover accent=\"true\"><mrow><mi>A</mi><mi>B</mi></mrow>\
                 <mo stretchy=\"true\">\u{305}</mo></mover></math>",
            )
            .unwrap_or_else(|_| panic!());
        assert_eq!(view_box(&overline), view_box(&combining));
    }

    #[test]
    fn aligned_uses_the_cell_padding_from_the_inline_style() {
        // math-core writes `padding-left: 0` etc. into the cells of `aligned`; without it the
        // two columns would be 0.8em + 2 * 0.4em further apart.
        let r = renderer();
        let aligned = svg(&r, r"\begin{aligned} a &= b \end{aligned}");
        let padded = r
            .render_svg(
                "<math><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mo>=</mo><mi>b</mi></mtd></mtr></mtable></math>",
            )
            .unwrap_or_else(|_| panic!());
        assert!(view_box_width(&aligned) < view_box_width(&padded) - 500.0);
    }

    #[test]
    fn thin_space_between_a_function_and_a_left_right_group() {
        // Check conformance with TeX's behaviour:
        // 1. No space between Op and Open. Example: `\det(x)`
        // 2. Thin space between Op and Ord. Example: `\det x`
        // 3. Thin space between Op and Inner. Examples:
        //     `\det \left( … \right)`
        //     `\det \begin{pmatrix} a \\ c \end{pmatrix}`

        let r = renderer();
        let width = |latex: &str| view_box_width(&svg(&r, latex));
        let thin = r.units_per_em() as f32 / 6.0;
        let close = |a: f32, b: f32| (a - b).abs() < 1.0;

        assert!(close(width(r"\det(x)"), width(r"\mathrm{det}(x)")));

        // Calculate width of `det` + spacing added:
        let sp_op_ord = width(r"\det x") - width(r"x");
        let sp_op_open = width(r"\det(x)") - width(r"(x)");
        let sp_op_inner =
            width(r"\det \left( \frac{a}{c} \right)") - width(r"\left( \frac{a}{c} \right)");
        let sp_op_inner2 = width(r"\det \begin{pmatrix} a \\ c \end{pmatrix}")
            - width(r"\begin{pmatrix} a \\ c \end{pmatrix}");

        assert!(
            close(sp_op_ord - sp_op_open, thin),
            "{sp_op_ord} {sp_op_open}"
        );
        assert!(
            close(sp_op_inner - sp_op_open, thin),
            "{sp_op_inner} {sp_op_open}"
        );
        assert!(
            close(sp_op_inner2 - sp_op_open, thin),
            "{sp_op_inner2} {sp_op_open}"
        );
    }
}

#[cfg(test)]
mod latex_alt_tests {
    use super::*;

    /// LaTeX → math-core → speech, end to end. A change in math-core's output that breaks how a
    /// construct is recognised shows up here.
    #[test]
    fn latex_speech() {
        let cases = [
            (
                r"\sum_{n=1}^{\infty} \frac{1}{n^2} = \frac{\pi^2}{6}",
                "the sum from n equals 1 to infinity of 1 over n squared equals pi squared over 6",
            ),
            (
                r"\int_a^b f(x)\,dx = F(b) - F(a)",
                "the integral from a to b of f of x d x equals capital F of b minus capital F of a",
            ),
            (
                r"\lim_{x \to 0} \frac{\sin x}{x} = 1",
                "the limit as x approaches 0 of the fraction with numerator sine of x and denominator x equals 1",
            ),
            (
                r"\frac{d}{dx} f(x)",
                "the derivative with respect to x of f of x",
            ),
            (
                r"\frac{dy}{dx} = 2x",
                "the derivative of y with respect to x equals 2 x",
            ),
            (
                r"\frac{d^2 y}{dx^2}",
                "the second derivative of y with respect to x",
            ),
            (
                r"\frac{\partial^2 f}{\partial x \partial y}",
                "the second partial derivative of f with respect to x and y",
            ),
            (
                r"i\hbar \frac{\partial}{\partial t}\Psi = \hat H \Psi",
                "i h bar the partial derivative with respect to t of capital psi equals capital H hat capital psi",
            ),
            (r"\binom{n}{k}", "n choose k"),
            (
                r"E = \frac{1}{2} m v^2",
                "capital E equals one half m v squared",
            ),
            (
                r"\frac{1}{2} + \frac{3}{4} = \frac{5}{4}",
                "one half plus three quarters equals five quarters",
            ),
            (r"\tfrac{11}{12}", "11 over 12"),
            (
                r"|x| = \begin{cases} x & x \ge 0 \\ -x & x < 0 \end{cases}",
                "the absolute value of x equals 2 cases; case 1: x, if x is greater than or equal to 0; \
              case 2: negative x, if x is less than 0; end cases",
            ),
            (
                r"\begin{cases} 1 & \text{if } x > 0 \\ 0 & \text{otherwise} \end{cases}",
                "2 cases; case 1: 1, if x is greater than 0; case 2: 0, otherwise; end cases",
            ),
            (
                r"\{ x \in \mathbb{R} : x > 0 \}",
                "the set of all x in double-struck capital R such that x is greater than 0",
            ),
            (r"\{1, 2, 3\}", "the set 1 comma 2 comma 3"),
            (
                r"P(A \mid B)",
                "capital P open paren capital A given capital B close paren",
            ),
            (r"f(x) = \sin(2x)", "f of x equals sine of 2 x"),
            (r"g(f(x))", "g of open paren f of x close paren"),
            (r"a(b + c)", "a open paren b plus c close paren"),
            (
                r"a \equiv b \pmod{n}",
                "a is equivalent to b open paren mod n close paren",
            ),
            (
                r"f^{-1}(x) + A^T",
                "f inverse of x plus capital A transpose",
            ),
            (r"90^\circ", "90 degrees"),
            (
                r"x = \frac{-b \pm \sqrt{b^2-4ac}}{2a}",
                "x equals the fraction with numerator negative b plus or minus the square root of b \
              squared minus 4 a c and denominator 2 a",
            ),
            (
                r"\begin{pmatrix} a & b \\ c & d \end{pmatrix}",
                "the 2 by 2 matrix; row 1: a, b; row 2: c, d; end matrix",
            ),
        ];
        let mut failures = Vec::new();
        for (latex, expected) in cases {
            let spoken = alt_text(&convert_latex(latex, true).unwrap());
            if spoken != expected {
                failures.push(format!(
                    "{latex}\n  got:      {spoken}\n  expected: {expected}"
                ));
            }
        }
        assert!(failures.is_empty(), "\n{}", failures.join("\n"));
    }

    #[test]
    fn latex_source_is_kept_as_an_annotation() {
        assert_eq!(
            convert_latex("x", true).unwrap(),
            "<math display=\"block\"><semantics><mrow><mi>x</mi></mrow>\
             <annotation encoding=\"application/x-tex\">x</annotation></semantics></math>"
        );
        // escaped for XML, and parsed back to the original source
        let mathml = convert_latex(r" a < b \& c > d ", false).unwrap();
        assert!(
            mathml.ends_with(
                r#"<annotation encoding="application/x-tex">a &lt; b \&amp; c &gt; d</annotation></semantics></math>"#
            ),
            "{mathml}"
        );
        let document = mathmlparser::parse(mathml.as_bytes()).unwrap();
        assert!(document.root().is_some());
        // nothing to annotate
        assert_eq!(convert_latex("", false).unwrap(), "<math></math>");
    }

    /// The annotation changes neither the drawing nor the accessible name.
    #[test]
    fn annotation_changes_nothing_visible() {
        let r = tests::renderer();
        for latex in [
            r"\frac{a}{b}",
            r"\sum_{i=1}^n x_i",
            r"\begin{pmatrix}a&b\\c&d\end{pmatrix}",
        ] {
            let plain = convert_latex_raw(latex, true)
                .unwrap()
                .map(adapt_for_this_renderer)
                .unwrap();
            let annotated = convert_latex(latex, true).unwrap();
            let (a, b) = (r.render(&plain, false), r.render(&annotated, false));
            let (a, b) = (
                a.unwrap_or_else(|_| panic!()),
                b.unwrap_or_else(|_| panic!()),
            );
            assert_eq!(a.svg(), b.svg(), "{latex}");
            assert_eq!(a.alt(), b.alt(), "{latex}");
        }
    }

    /// LaTeX input is named by speech, not by its source.
    #[test]
    fn latex_formula_is_named_by_speech() {
        let mathml = convert_latex(r"\frac{-b \pm \sqrt{b^2 - 4ac}}{2a}", true).unwrap();
        let out = tests::renderer()
            .render(&mathml, false)
            .unwrap_or_else(|_| panic!("render failed"));
        assert_eq!(
            out.alt(),
            "the fraction with numerator negative b plus or minus the square root of b squared \
             minus 4 a c and denominator 2 a",
            "{mathml}"
        );
    }
}

#[cfg(test)]
mod font_face_tests {
    use super::*;

    /// STIX glyphs at 2048 units per em, without E, F, x and the plus sign.
    const SECOND: &[u8] = include_bytes!("../../tests/testfiles/stixtwo-math-subset-2048.otf");

    const A_AND_V: &str =
        r#"<math><mi mathvariant="normal">A</mi><mi mathvariant="normal">V</mi></math>"#;

    /// How often a glyph is drawn at `scale` (the scale of the face of 2048 units per em in a
    /// renderer of 1000 is 1000 / 2048, written with six decimals).
    fn drawn_at(svg: &str, scale: &str) -> usize {
        svg.matches(&format!("scale({scale} -{scale})")).count()
    }

    fn renderer() -> MathRenderer {
        let renderer = super::tests::renderer();
        assert_eq!(
            renderer.units_per_em(),
            1000,
            "the test font has 1000 units per em"
        );
        renderer
    }

    #[test]
    fn a_face_is_used_for_its_ranges() {
        let mut renderer = renderer();
        let before = renderer.render_svg(A_AND_V).unwrap();
        assert_eq!(drawn_at(&before, "0.488281"), 0);

        renderer
            .add_font_face(SECOND, Some(vec![0x41, 0x41]), None, None)
            .ok()
            .unwrap();
        let after = renderer.render_svg(A_AND_V).unwrap();
        assert_eq!(
            drawn_at(&after, "0.488281"),
            1,
            "A is drawn from the added font, V is not"
        );
        assert_eq!(
            renderer.units_per_em(),
            1000,
            "the font of the constructor is the primary"
        );

        // without ranges the font is used for every character it has: A and V
        let mut renderer = super::tests::renderer();
        renderer
            .add_font_face(SECOND, None, None, None)
            .ok()
            .unwrap();
        assert_eq!(
            drawn_at(&renderer.render_svg(A_AND_V).unwrap(), "0.488281"),
            2
        );
        // but not for the characters it lacks: E
        let e = r#"<math><mi mathvariant="normal">E</mi></math>"#;
        assert_eq!(drawn_at(&renderer.render_svg(e).unwrap(), "0.488281"), 0);
    }

    #[test]
    fn a_face_added_later_takes_precedence() {
        let mut renderer = renderer();
        renderer
            .add_font_face(SECOND, None, None, None)
            .ok()
            .unwrap();
        renderer
            .add_font_face(SECOND, Some(vec![0x41, 0x41]), Some(0.5), None)
            .ok()
            .unwrap();
        let svg = renderer.render_svg(A_AND_V).unwrap();
        assert_eq!(
            drawn_at(&svg, "0.244141"),
            1,
            "A: the face added last, at half the size"
        );
        assert_eq!(drawn_at(&svg, "0.488281"), 1, "V: the face added first");
    }

    #[test]
    fn a_font_without_a_math_table_is_refused_by_the_shaper() {
        assert!(Shaper::from_slice(b"not a font", 0).is_none());
    }

    #[test]
    fn the_options_of_a_face_are_checked() {
        let ok = |ranges: Option<&[u32]>, adjust, features| face_options(ranges, adjust, features);
        let (ranges, adjust, features) = ok(None, None, None).unwrap();
        assert_eq!(
            (ranges, adjust, features),
            (UnicodeRanges::all(), 1.0, FontFeatures::default())
        );
        assert_eq!(ok(Some(&[]), None, None).unwrap().0, UnicodeRanges::all());
        let (ranges, adjust, features) = ok(
            Some(&[0x41, 0x5A, 0x1D49C, 0x1D503]),
            Some(0.9),
            Some(r#""ss01", "cv02" 2"#),
        )
        .unwrap();
        assert!(ranges.contains('Q') && ranges.contains('\u{1D4D0}'));
        assert!(!ranges.contains('a') && !ranges.contains('\u{1D504}'));
        assert_eq!(adjust, 0.9);
        assert_eq!(features.iter().count(), 2);
        assert!(
            ok(Some(&[0x41, 0x41]), None, Some("normal"))
                .unwrap()
                .2
                .is_empty()
        );
        assert!(ok(None, None, Some("  ")).unwrap().2.is_empty());
        assert!(ok(Some(&[0x10FFFF, 0x10FFFF]), None, None).is_ok());

        let err =
            |ranges: Option<&[u32]>, adjust, features| face_options(ranges, adjust, features).err();
        assert!(err(Some(&[0x41]), None, None).is_some(), "an odd number");
        assert!(err(Some(&[0x5A, 0x41]), None, None).is_some(), "backwards");
        assert!(
            err(Some(&[0x41, 0x110000]), None, None).is_some(),
            "beyond Unicode"
        );
        for adjust in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert!(err(None, Some(adjust), None).is_some(), "{adjust}");
        }
        assert!(err(None, None, Some("not a feature")).is_some());
    }

    #[test]
    fn at_most_255_faces_can_be_added() {
        let primary = Rc::new(Shaper::from_slice(SECOND, 0).unwrap());
        let faces = |count| -> Vec<FontFace<Rc<Shaper>>> {
            (0..count).map(|_| FontFace::new(primary.clone())).collect()
        };
        assert!(composite(&primary, &faces(255)).is_ok());
        assert_eq!(
            composite(&primary, &faces(256)).err(),
            Some(CompositeFontError::TooManyFaces)
        );
    }
}
