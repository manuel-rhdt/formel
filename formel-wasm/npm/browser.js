// Entry point for the `<script>` build: a classic script that puts everything on `window.formel`.
//
// `.github/workflows/npm.yml` bundles this file into `formel.min.js` (an IIFE, no ESM syntax), so a
// page without a bundler only needs
//
//     <script src="…/formel.min.js"></script>
//     <script>formel.init().then((f) => { /* f.MathRenderer, f.inlineHtml, … */ });</script>
//
// The WebAssembly module is not inlined: `init()` fetches `formel_wasm_bg.wasm` from the directory
// the script was loaded from, so the two files travel together and the module is cached separately
// by the browser.
import init, { MathRenderer, Rendering, latex_to_mathml, latex_error_range } from "./formel_wasm.js";
import * as dom from "./dom.js";

/// Where this script was loaded from, which is where the module sits next to it.
///
/// The package root URL on a CDN (`…/formel-wasm@0.3.0`) serves this file, so the script URL may
/// name no file at all. Then its last segment is the directory, not a file name, and the module is
/// inside it.
const script = document.currentScript || document.querySelector('script[src*="formel.min.js"]');
const scriptUrl = (script && script.src) || document.baseURI;
// A version suffix looks like a file extension (`…/formel-wasm@0.3.0`), so test for the script
// itself rather than for "a dot in the last segment".
const lastSegment = new URL(scriptUrl).pathname.split("/").pop() || "";
const base = /\.m?js$/i.test(lastSegment) ? scriptUrl : scriptUrl.replace(/\/*$/, "/");

const formel = {
  // everything the ESM entry points do
  ...dom,
  MathRenderer,
  Rendering,
  latex_to_mathml,
  latex_error_range,
  /// Set once the module has instantiated; `MathRenderer` throws before that.
  ready: false,
};

/**
 * Instantiates the module and resolves with this same object.
 *
 * @param {string} [wasmUrl] the module's URL; defaults to the file next to this script
 */
formel.init = function (wasmUrl) {
  if (formel.ready) return Promise.resolve(formel);
  return init({ module_or_path: new URL(wasmUrl || "formel_wasm_bg.wasm", base) }).then(() => {
    formel.ready = true;
    return formel;
  });
};

globalThis.formel = formel;
