// The part of the server entries that does not depend on the runtime: starting the module once, a
// renderer with a memo cache, and what to do with a formula that does not parse. `server.js` (Node)
// and `server-edge.js` (workers) load the module and the font their own way and pass them in.
// Not part of the package's exports.
import { initSync, MathRenderer } from "./formel_wasm.js";

let started = false;

/** Instantiates the module once. `module` is a `WebAssembly.Module` or the bytes of the .wasm. */
export function start(module) {
  if (started) return;
  // Next's edge sandbox hands over a module that was made in another realm: it is a real
  // WebAssembly.Module, but `instanceof` says no, and the glue then tries to compile it as bytes.
  if (
    !(module instanceof WebAssembly.Module) &&
    Object.prototype.toString.call(module) === "[object WebAssembly.Module]"
  ) {
    Object.setPrototypeOf(module, WebAssembly.Module.prototype);
  }
  initSync({ module });
  started = true;
}

const escapeHtml = (text) =>
  String(text).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

/** The HTML for a formula that did not render: the source, marked, with the reason as a tooltip. */
function failed(source, error) {
  const reason = error instanceof Error ? error.message : String(error);
  return `<span class="formel-error" title="${escapeHtml(reason)}">${escapeHtml(source)}</span>`;
}

/**
 * A renderer for one font. Results are remembered (the output depends only on the formula, the
 * font and these options), the oldest forgotten beyond `cacheSize`.
 */
export function makeRenderer(font, options = {}) {
  const {
    onError = "throw",
    reuseGlyphs = false,
    textLayer = true,
    fontFeatures,
    cacheSize = 1000,
  } = options;
  if (onError !== "throw" && onError !== "source") {
    throw new TypeError(`onError must be "throw" or "source", not ${JSON.stringify(onError)}`);
  }
  const renderer = new MathRenderer(font);
  renderer.set_text_layer(textLayer);
  renderer.set_reuse_glyphs(reuseGlyphs);
  if (fontFeatures) renderer.set_font_features(fontFeatures);

  const cache = new Map();
  const remember = (key, source, render) => {
    const hit = cache.get(key);
    if (hit !== undefined) {
      // most recently used last, so the first key is the one to forget
      cache.delete(key);
      cache.set(key, hit);
      return hit;
    }
    let html;
    try {
      html = render();
    } catch (error) {
      if (onError === "throw") throw error;
      html = failed(source, error);
    }
    cache.set(key, html);
    if (cache.size > cacheSize) cache.delete(cache.keys().next().value);
    return html;
  };

  return {
    /** LaTeX (without `$`) to `<span class="formel">…</span>`. */
    latex(latex, { display = false } = {}) {
      return remember(`${display ? "d" : "i"}:${latex}`, latex, () =>
        renderer.render_latex_inline(latex, display),
      );
    },
    /** A `<math>` element to `<span class="formel">…</span>`. The markup must be trusted. */
    mathml(mathml) {
      return remember(`m:${mathml}`, mathml, () => renderer.render_inline(mathml));
    },
    /** Font design units per em. */
    unitsPerEm: renderer.units_per_em(),
    /** Releases the font. The renderer can not be used afterwards. */
    free() {
      cache.clear();
      renderer.free();
    },
  };
}
