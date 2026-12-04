// Server-side rendering in Node: LaTeX or MathML in, HTML with an inline SVG out, with no setup.
//
//   import { renderLatex } from "@manuel-rhdt/formel-wasm/server";
//   const html = renderLatex("\\frac{a}{b}", { display: true });
//
// The first call loads the module and the font (STIX Two Math from @manuel-rhdt/formel-fonts unless
// `configure` says otherwise) and keeps one renderer for the process. Everything is synchronous.
//
// A bundler that rewrites `import.meta.url` breaks the path to the module. Keep the package out of
// the bundle (Next.js: `serverExternalPackages: ["@manuel-rhdt/formel-wasm"]`), or pass the
// module's bytes as `wasm`.
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { makeRenderer, start } from "./server-core.js";

const require = createRequire(import.meta.url);
const FONTS = "@manuel-rhdt/formel-fonts";
const BUNDLED = ["stix-two-math", "new-computer-modern-math"];

function bundledFont(name) {
  try {
    return require.resolve(`${FONTS}/${name}.otf`);
  } catch (error) {
    if (error?.code !== "MODULE_NOT_FOUND") throw error;
    throw new Error(
      `the font "${name}" is in ${FONTS}, which is not installed: add it to the project, ` +
        "or pass `font` as a path or the bytes of an OpenType font with a MATH table",
    );
  }
}

function fontBytes(font) {
  if (font instanceof Uint8Array) return font;
  if (font instanceof ArrayBuffer) return new Uint8Array(font);
  if (typeof font === "string" && BUNDLED.includes(font)) return readFileSync(bundledFont(font));
  if (typeof font === "string" || font instanceof URL) return readFileSync(font);
  throw new TypeError("font must be a path, a URL, a bundled font name or the bytes of a font");
}

/**
 * A renderer of its own, for a second font or different settings. See `configure` for the options.
 */
export function createRenderer(options = {}) {
  const { font = "stix-two-math", wasm, ...rest } = options;
  start(wasm ?? readFileSync(fileURLToPath(new URL("./formel_wasm_bg.wasm", import.meta.url))));
  return makeRenderer(fontBytes(font), rest);
}

let shared;
const renderer = () => (shared ??= createRenderer());

/**
 * Replaces the renderer that `renderLatex` and `renderMathml` use. Call it before the first render.
 *
 * Options: `font` (a path, a URL, the bytes, or "stix-two-math" / "new-computer-modern-math" from
 * @manuel-rhdt/formel-fonts; default "stix-two-math"), `onError` ("throw", the default, or "source":
 * a `<span class="formel-error">` with the formula and the reason), `reuseGlyphs` (smaller output
 * for formulas that repeat glyphs), `textLayer` (the invisible, selectable text; default true),
 * `fontFeatures` (CSS `font-feature-settings`), `cacheSize` (formulas remembered; default 1000)
 * and `wasm` (the module's bytes or a `WebAssembly.Module`, if the default path does not work).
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
