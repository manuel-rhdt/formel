# @manuel-rhdt/formel-wasm

Typeset MathML and LaTeX to SVG in the browser with any OpenType **MATH** font, using the layout
engine of [formel](https://github.com/manuel-rhdt/formel). It implements the OpenType MATH
specification and [MathML Core](https://www.w3.org/TR/mathml-core/): script and fraction placement,
stretchy operators, radicals, tables, accents, italic corrections, and math kerning.

The package uses [math-core](https://github.com/tmke8/math-core) for LaTeX-to-MathML conversion and Formel for mathematical layout and rendering.

MathJax and KaTeX are self-contained JavaScript typesetters: they position glyphs from their own
bundled fonts and leave the rest of the layout to the browser. Here the layout is computed in
WebAssembly from the OpenType MATH font **you** load, under the MathML Core rules, aiming to match
what LuaTeX or XeTeX produce with that same font. The output is an SVG with fixed glyph positions,
and any OpenType MATH font works so formulas can match the surrounding text. Because of that, **you
supply the font**.

## Install

```sh
npm install @manuel-rhdt/formel-wasm
```

## Quick start

```js
import init, { MathRenderer } from "@manuel-rhdt/formel-wasm";
import { inlineHtml } from "@manuel-rhdt/formel-wasm/dom";

await init();
const font = await fetch("/fonts/latinmodern-math.otf").then((r) => r.arrayBuffer());
const renderer = new MathRenderer(new Uint8Array(font));

// Inline math (scaled to 1em, aligned to the text baseline, colored with currentColor):
const eq = renderer.render_latex(String.raw`\frac{-b \pm \sqrt{b^2 - 4ac}}{2a}`, false);
document.querySelector("#inline").innerHTML = inlineHtml(eq, { size: "1em" });

// Display math (centered block):
const block = renderer.render_latex(String.raw`\int_{-\infty}^{\infty} e^{-x^2}\,\mathrm{d}x = \sqrt{\pi}`, true);
document.querySelector("#block").innerHTML = inlineHtml(block, { display: true });
```

All free OpenType MATH fonts work (New Computer Modern, Latin Modern, STIX Two, TeX Gyre, Asana,
Fira Math, Noto Sans Math, …). Cambria Math works too, though its license does not allow web
redistribution.

## API

### `@manuel-rhdt/formel-wasm`

- **`await init()`**: initializes the WebAssembly module.
- **`new MathRenderer(fontBytes)`**: loads an OpenType MATH font from a `Uint8Array`.
  - **`renderer.render_latex(latex, display)`**: converts LaTeX (without `$` delimiters) and renders it, returning a `Rendering`.
  - **`renderer.render(mathml, debug)`**: renders a MathML string, returning a `Rendering`.
  - **`renderer.render_latex_inline(latex, display)`** / **`renderer.render_inline(mathml)`**: renders straight to HTML for a page: an `<svg>` sized in em of the surrounding text, on its baseline, in `currentColor`, taking exactly the formula's room, with `role="math"` and the spoken formula as its title. `display` (or `display="block"` on `<math>`) marks it `class="formel-display"` without placing it: give that class e.g. `display: block; margin: 1em auto; max-width: 100%; height: auto` in your stylesheet. Set `font-size` on the `<svg>` to scale it. After it comes the MathML itself (with the LaTeX as an `application/x-tex` annotation), in a `<span class="formel-source" aria-hidden="true">` hidden visually, as Wikipedia does, so search engines and scrapers still read the formula; both are wrapped in `<span class="formel">`. The MathML is copied in as it is, so pass trusted markup.
  - **`renderer.render_svg(mathml)`**: renders MathML to an SVG image fitted to the ink with a small margin, for a file or an `<img>`.
  - **`renderer.set_font_features("'ss03'")`**: sets CSS `font-feature-settings` (such as stylistic sets) for subsequent renders.
  - **`renderer.add_font_face(fontBytes, unicodeRanges?, sizeAdjust?, fontFeatures?)`**: uses another font for some characters, like a CSS `@font-face` with a `unicode-range`. `unicodeRanges` is a `Uint32Array` of pairs (the first and last codepoint of each range, e.g. `[0x1D49C, 0x1D503]` for the script letters), `sizeAdjust` a factor (`0.9` is 90%) and `fontFeatures` a `font-feature-settings` value. The font is used for a character in its ranges that it has a glyph for; otherwise the faces added before are tried, and last the font of the constructor, which gives the layout constants. Later calls take precedence over earlier ones. The font needs a `MATH` table. See [Mixed fonts](https://github.com/manuel-rhdt/formel#mixed-fonts).
  - **`renderer.units_per_em()`**: returns the font's design units per em.
- **`Rendering`**: `{ svg, inline_svg, alt, width, height, baseline, box_x, box_y, box_width, box_height, units_per_em }`, with lengths in font design units. `inline_svg` is the `<svg>` that `render_inline` makes, alone and placed inline. `svg` is the image, fitted to the formula's ink with a small margin, for files and `<img>`; `width`, `height` and `baseline` describe it, and the `box_*` fields give the formula's own box within it.
- **`latex_to_mathml(latex, display)`**: converts LaTeX to MathML via [math-core](https://github.com/tmke8/math-core) without rendering.
- **`latex_error_range(latex, display)`**: returns `[start, end]` in UTF-16 code units when `latex` has a syntax error, or `undefined` if valid.

### `@manuel-rhdt/formel-wasm/dom`

- **`inlineHtml(rendering, { size, display, color, alt })`**: the rendering's `inline_svg`, at a size and colour. `size` sets 1em of the formula (`"1em"`, `"1.2em"`, `"18px"`, or a number in px) and becomes the element's `font-size`; `display: true` centers it as a block instead of aligning to the text baseline; `color` defaults to `"currentColor"`.
- **`styleSvg(svg, { fg, bg, alt, mathml })`**: sets foreground/background colors, accessible title, and optional embedded MathML `<metadata>`.
- **`sizeSvg(svg, pxPerEm, unitsPerEm)`** / **`svgInPoints(svg, textSizePt, unitsPerEm)`**: produces standalone SVGs with explicit `px` or `pt` dimensions.
- **`svgDataUri(svg)`** / **`svgDataUriEncoded(svg)`**: encodes an SVG as a base64 or percent-encoded `data:image/svg+xml` URI.
- **`setPngResolution(pngBytes, dpi)`** / **`pixelsPerEm(textSizePt, dpi)`**: writes a PNG `pHYs` DPI chunk for hi-DPI raster exports.

## Bundlers and CDN

The package is built with `wasm-bindgen --target web` and resolves its `.wasm` binary via
`import.meta.url`, which Vite, webpack, Rollup, and esbuild handle out of the box. If you host the
files yourself, serve the `.wasm` file with `Content-Type: application/wasm`.

Without a bundler, load the ESM bundle from jsDelivr or unpkg:

```js
import init, { MathRenderer } from "https://cdn.jsdelivr.net/npm/@manuel-rhdt/formel-wasm@0.1/+esm";
```

### formel as a replacement for MathJax

If your MathJax page uses standard delimiters in ordinary page text and TeX commands that Formel
supports, replace the MathJax script tag with the automatic build. Replace `VERSION` with a published
package version that includes the browser builds.

```html
<script src="https://cdn.jsdelivr.net/npm/@manuel-rhdt/formel-wasm@VERSION/formel-auto.min.js"></script>
```

> [!WARNING]
> On a first visit, Formel’s current WebAssembly bundle and math font typically require visitors
> to download more data than a standard MathJax setup.

> [!NOTE]
> The larger download is the trade-off for supporting arbitrary OpenType MATH fonts.

Formel typesets the page on load and shares MathJax’s default TeX delimiters. Use `\( … \)` for
inline math and `\[ … \]` or `$$ … $$` for display math. Add `data-dollar="true"` to also recognize
inline `$ … $`, or use `data-root` to limit scanning to a CSS selector.

Keep each formula and its delimiters in a single text node. The scan skips elements such as `code`,
`pre`, `script`, and `style`. In handwritten HTML, escape `&`, `<`, and `>` as `&amp;`, `&lt;`,
and `&gt;`. Formulas that fail to render remain visible as source.

Pages that depend on MathJax configuration, extensions, or JavaScript APIs need migration. For
content added after startup, call `formel.renderAll()` after inserting it into the page.

Formulas show dimmed source while the renderer loads. Set `data-placeholder="skeleton"` to show a
placeholder instead, or `data-css="false"` to supply your own styles for `.formel-pending`.

#### Choose a math font

If you omit `data-font`, Formel fetches the official STIX Two Math v2.13 font via jsDelivr.
[Default font file](https://cdn.jsdelivr.net/gh/stipub/stixfonts@v2.13/fonts/static_otf/STIXTwoMath-Regular.otf)

To choose another font, set `data-font` on the same script tag to a direct URL for an OpenType
MATH font (`.otf` or `.ttf`).

- For a font hosted on your site, use `data-font="/fonts/latinmodern-math.otf"`. Relative URLs
  resolve against the page’s base URL.
- For a CDN-hosted font, use an absolute URL. The CDN must allow cross-origin fetches from your
  page (for example, with `Access-Control-Allow-Origin: *`). This example selects TeX Gyre Termes
  Math from jsDelivr.

```html
<script src="https://cdn.jsdelivr.net/npm/@manuel-rhdt/formel-wasm@VERSION/formel-auto.min.js"
        data-font="https://cdn.jsdelivr.net/gh/manuel-rhdt/formel@master/web/fonts/texgyretermes-math.otf"></script>
```

### Manual setup with a classic script

`formel.min.js` exposes the JavaScript API on `window.formel` and requires an explicit call to
`formel.init()`. The jsDelivr and unpkg package-root URLs serve this build. If you self-host it,
keep it next to `formel_wasm_bg.wasm`.

```html
<script src="https://cdn.jsdelivr.net/npm/@manuel-rhdt/formel-wasm@VERSION/formel.min.js"></script>
<script>
  formel.init().then(async (formel) => {
    const font = await fetch("/fonts/latinmodern-math.otf").then((r) => r.arrayBuffer());
    const renderer = new formel.MathRenderer(new Uint8Array(font));
    document.querySelector("#eq").innerHTML =
      formel.inlineHtml(renderer.render_latex("x^2", false), { size: "1em" });
  });
</script>
```

`formel.init(url)` takes an explicit module URL when the two files cannot sit side by side.

## License

MIT for the engine ([LICENSE](https://github.com/manuel-rhdt/formel/blob/master/LICENSE)). Third-party
Rust crates compiled into the WebAssembly binary are listed in
[THIRD_PARTY.md](https://github.com/manuel-rhdt/formel/blob/master/formel-wasm/npm/THIRD_PARTY.md).
Fonts are not included and keep their own licenses.
