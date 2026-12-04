// Server-side rendering in Node: LaTeX or MathML in, HTML with an inline SVG out.
//
//   import { configure, renderLatex } from "@manuel-rhdt/formel-wasm/server";
//   configure({ font: "fonts/stixtwo-math.otf" });
//   const html = renderLatex("\\frac{a}{b}", { display: true });
//
// `configure({ font })` loads the module and the font once and keeps one renderer for the process.
// Everything is synchronous.
//
// A bundler that rewrites `import.meta.url` breaks the path to the module. Keep the package out of
// the bundle (Next.js: `serverExternalPackages: ["@manuel-rhdt/formel-wasm"]`), or pass the
// module's bytes as `wasm`.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { makeRenderer, start } from "./server-core.js";

function fontBytes(font) {
  if (font instanceof Uint8Array) return font;
  if (font instanceof ArrayBuffer) return new Uint8Array(font);
  if (typeof font === "string" || font instanceof URL) return readFileSync(font);
  throw new TypeError(
    "`font` is required: the path or URL of an OpenType font with a MATH table, or its bytes",
  );
}

/**
 * A renderer of its own, for a second font or different settings. See `configure` for the options.
 */
export function createRenderer(options) {
  const { font, wasm, ...rest } = options ?? {};
  const bytes = fontBytes(font);
  start(wasm ?? readFileSync(fileURLToPath(new URL("./formel_wasm_bg.wasm", import.meta.url))));
  return makeRenderer(bytes, rest);
}

let shared;
function renderer() {
  if (!shared) throw new Error("call configure({ font }) before rendering");
  return shared;
}

/**
 * Sets the renderer that `renderLatex` and `renderMathml` use. Call it once, before the first
 * render.
 *
 * Options: `font` (required: a path, a URL or the bytes of an OpenType font with a MATH table),
 * `onError` ("throw", the default, or "source": a `<span class="formel-error">` with the formula
 * and the reason), `reuseGlyphs` (smaller output for formulas that repeat glyphs), `textLayer`
 * (the invisible, selectable text; default true), `fontFeatures` (CSS `font-feature-settings`),
 * `cacheSize` (formulas remembered; default 1000) and `wasm` (the module's bytes or a
 * `WebAssembly.Module`, if the default path does not work).
 */
export function configure(options) {
  shared?.free();
  shared = createRenderer(options);
}

/** LaTeX (without `$`) to `<span class="formel">…</span>`: the SVG, then the MathML, hidden. */
export function renderLatex(latex, options) {
  return renderer().latex(latex, options);
}

/** A `<math>` element to the same HTML. The markup is copied into the result: trust it. */
export function renderMathml(mathml) {
  return renderer().mathml(mathml);
}
