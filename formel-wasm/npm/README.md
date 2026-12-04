# @manuel-rhdt/formel-wasm

> [!TIP]
> See [below](#formel-as-a-replacement-for-mathjax) for how formel can be set up as a replacement for MathJax, instead of loading a npm package.

Typeset MathML and LaTeX to SVG in the browser with any OpenType **MATH** font, using formel.

The package uses [math-core](https://github.com/tmke8/math-core) for LaTeX-to-MathML conversion and Formel for mathematical layout and rendering.

MathJax and KaTeX are self-contained JavaScript typesetters: they position glyphs from their own
bundled fonts and leave the rest of the layout to the browser. Here the layout is computed in
WebAssembly directly using a OpenType MATH font file, aiming to match
what LuaTeX or XeTeX produce with that same font. The output is an SVG with fixed glyph positions.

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
- **`Rendering`**: `{ svg, inline_svg, alt, width, height, baseline, box_x, box_y, box_width, box_height, units_per_em }`, with lengths in font design units. `inline_svg` is the `<svg>` that `render_inline` makes, alone and placed inline. `svg` is the image, fitted to the formula's ink with a small margin, for files and `<img>`; `width`, `height` and `baseline` describe it, and the `box_*` fields give the formula's own box within it. `svg` and `inline_svg` are written when you read them, not when you call `render`, so reading only one costs only that one; each read writes it again, so read it once and keep the string. Call `free()` on the `Rendering` when you are done.
- **`latex_to_mathml(latex, display)`**: converts LaTeX to MathML via [math-core](https://github.com/tmke8/math-core) without rendering.
- **`latex_error_range(latex, display)`**: returns `[start, end]` in UTF-16 code units when `latex` has a syntax error, or `undefined` if valid.

### `@manuel-rhdt/formel-wasm/dom`

- **`inlineHtml(rendering, { size, display, color, alt })`**: the rendering's `inline_svg`, at a size and colour. `size` sets 1em of the formula (`"1em"`, `"1.2em"`, `"18px"`, or a number in px) and becomes the element's `font-size`; `display: true` centers it as a block instead of aligning to the text baseline; `color` defaults to `"currentColor"`.
- **`styleSvg(svg, { fg, bg, alt, mathml })`**: sets foreground/background colors, accessible title, and optional embedded MathML `<metadata>`.
- **`sizeSvg(svg, pxPerEm, unitsPerEm)`** / **`svgInPoints(svg, textSizePt, unitsPerEm)`**: produces standalone SVGs with explicit `px` or `pt` dimensions.
- **`svgDataUri(svg)`** / **`svgDataUriEncoded(svg)`**: encodes an SVG as a base64 or percent-encoded `data:image/svg+xml` URI.
- **`setPngResolution(pngBytes, dpi)`** / **`pixelsPerEm(textSizePt, dpi)`**: writes a PNG `pHYs` DPI chunk for hi-DPI raster exports.

## Server-side rendering

`@manuel-rhdt/formel-wasm/server` renders on the server, so the page ships finished SVG and no
JavaScript, no wasm and no font. Give it a font once; rendering is then synchronous:

```js
import { configure, renderLatex } from "@manuel-rhdt/formel-wasm/server";

configure({ font: "fonts/stixtwo-math.otf" }); // a path, a URL, or a Uint8Array
const html = renderLatex("\\int_0^1 x^2\\,dx", { display: true });
// <span class="formel"><svg …role="math"…>…</svg><span class="formel-source" aria-hidden="true">…
```

The result is the same HTML the browser build makes: the SVG in `em` units and `currentColor`, then
the formula's MathML and LaTeX, hidden. Put it into the page without escaping it, and render on the
server only, so that nothing needs hydrating. `renderMathml(mathml)` takes a `<math>` element
instead; it is copied into the output, so it has to be trusted markup.

The font has to be a plain `.otf` or `.ttf` file with a `MATH` table. WOFF and WOFF2 files are
rejected, and be careful with web-font packages: some are subsets that lack the `ssty` alternates
for script sizes, and formulas with sub- and superscripts then come out differently from the real
font. The fonts of the demo, with their licences, are in [`web/fonts`](https://github.com/manuel-rhdt/formel/tree/master/web/fonts).

`configure` takes more options:

```js
configure({
  font,
  onError: "source",  // a formula that does not parse becomes <span class="formel-error">, not an exception
  reuseGlyphs: true,  // smaller HTML for formulas that repeat glyphs
  textLayer: false,   // no invisible, selectable text
  fontFeatures: "ss01",
  cacheSize: 1000,    // formulas remembered; repeated ones cost nothing
});
```

`createRenderer(options)` makes a renderer of its own, for a second font.

### Next.js

Render in a Server Component (or in a build step that replaces the math nodes of your Markdown),
and keep the package out of the server bundle, because the bundler would break the path to the
`.wasm` file:

```js
// next.config.mjs
export default { serverExternalPackages: ["@manuel-rhdt/formel-wasm"] };
```

```jsx
// app/math.js
import { configure, renderLatex } from "@manuel-rhdt/formel-wasm/server";

configure({ font: "fonts/stixtwo-math.otf" }); // relative to the working directory of the server

export function Math({ latex, display = false }) {
  return <span dangerouslySetInnerHTML={{ __html: renderLatex(latex, { display }) }} />;
}
```

This works with Turbopack and webpack, for dynamic pages, static prerendering and
`output: "standalone"` (tested with Next.js 16). Without `serverExternalPackages` the build fails.
Anything that keeps `node_modules` packages external (Node itself, Vite's SSR) needs no such setting.
For a font file that the page's code reads at run time, check that your deployment includes it
(`outputFileTracingIncludes` in Next.js).

### Next.js on the edge runtime

A route or a page with `export const runtime = "edge"` runs in Next's edge sandbox, which has no
file system: the module has to be imported as a compiled module and the font fetched. Two things in
the setup are not obvious.

- Import the `.wasm` with `?module` from a copy inside your project. The `?module` import does not
  resolve through the package's export map, so copy the file in (for example with a `postinstall`
  script: `cp node_modules/@manuel-rhdt/formel-wasm/formel_wasm_bg.wasm wasm/`).
- Put the font in `public/` and fetch it from your own origin. In a page, a
  `new URL("./font.otf", import.meta.url)` fetch fails with an invalid relative URL.

```js
// lib/math.js
import wasm from "../wasm/formel_wasm_bg.wasm?module";
import { configure, renderLatex } from "@manuel-rhdt/formel-wasm/server";

let ready;

// Renders LaTeX to HTML. The font is fetched once per isolate, from public/.
export async function math(latex, origin, options) {
  ready ??= fetch(new URL("/stixtwo-math.otf", origin))
    .then((response) => response.arrayBuffer())
    .then((font) => configure({ wasm, font, onError: "source" }));
  await ready;
  return renderLatex(latex, options);
}
```

An endpoint that returns the equation for `/api/math?tex=\frac{a}{b}`:

```js
// app/api/math/route.js
import { math } from "../../../lib/math";

export const runtime = "edge";

export async function GET(request) {
  const url = new URL(request.url);
  const html = await math(url.searchParams.get("tex") ?? "", url.origin, { display: true });
  return new Response(html, { headers: { "content-type": "text/html; charset=utf-8" } });
}
```

And a page that typesets whatever its query says, such as `/equation?tex=\sum_{k=1}^n k^2`:

```jsx
// app/equation/page.js
import { headers } from "next/headers";
import { math } from "../../lib/math";

export const runtime = "edge";

export default async function Page({ searchParams }) {
  const { tex = "e^{i\\pi}+1=0" } = await searchParams;
  const host = (await headers()).get("host");
  const origin = `${host.startsWith("localhost") ? "http" : "https"}://${host}`;
  return <main dangerouslySetInnerHTML={{ __html: await math(tex, origin, { display: true }) }} />;
}
```

Both were run with Next.js 16 (`next build` and `next start`, which uses Next's edge sandbox), with
Turbopack and with webpack. They have not been deployed to Vercel or another edge host. The first
request in a new isolate also fetches the font and warms up the renderer, so it costs more than
later ones; cache what you can.

### Workers and edge runtimes

Without a file system, the export map gives you `server-edge.js` instead (the `workerd`,
`edge-light`, `worker` and `deno` conditions): the same functions, but `configure({ wasm, font })`
needs a precompiled `WebAssembly.Module` and the font's bytes.

On Cloudflare Workers, import both as modules. `wrangler.toml` needs a rule that loads `.otf` files
as binary data:

```toml
rules = [{ type = "Data", globs = ["**/*.otf"], fallthrough = false }]
```

```js
// src/index.js
import wasm from "@manuel-rhdt/formel-wasm/formel_wasm_bg.wasm";
import font from "../fonts/stixtwo-math.otf";
import { configure, renderLatex } from "@manuel-rhdt/formel-wasm/server";

configure({ wasm, font: new Uint8Array(font), onError: "source" }); // once per isolate

export default {
  async fetch(request) {
    const tex = new URL(request.url).searchParams.get("tex") ?? "";
    return new Response(renderLatex(tex), { headers: { "content-type": "text/html; charset=utf-8" } });
  },
};
```

This was run in `workerd` through `wrangler dev` (formula in, HTML with the SVG out, and the error
span for a bad formula); it has not been deployed. The first render in a new isolate costs more
than later ones (about 18 ms against 0.8 ms in Node, probably warm-up), which can matter under a
tight CPU limit, so cache the results in front of the worker. The module (about 1.5 MB) and a font
(0.8 to 1.4 MB) count towards the platform's size limit for a worker. Vercel Edge, Next's edge
runtime and Deno were not tried.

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

Each formula carries an invisible text layer, so it can be selected, copied and found, and its text
stays in printed PDFs. Set `data-text-layer="false"` to leave it out, or call
`renderer.set_text_layer(false)` when using `MathRenderer` directly.

Set `data-reuse-glyphs="true"` (or `renderer.set_reuse_glyphs(true)`) to write each glyph that a formula repeats once, in a `<defs>` block, and draw it with `<use>`. Formulas that repeat glyphs get smaller (about a sixth on the test corpus); others are unchanged. The ids are hashes of the outlines, so several formulas on one page can share them.

Each formula keeps its MathML, with the LaTeX as an annotation, hidden after its `<svg>`, and screen readers read that MathML. Set `data-a11y="speech"` to have them read the SVG's spoken title instead, or `data-source="false"` to leave the MathML out (the title is then read).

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
