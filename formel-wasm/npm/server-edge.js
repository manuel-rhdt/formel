// Server-side rendering where there is no file system (Cloudflare Workers, Vercel Edge, Deno): the
// same functions as `server.js`, but the module and the font have to be handed over.
//
//   import wasm from "@manuel-rhdt/formel-wasm/formel_wasm_bg.wasm"; // a precompiled module
//   import { configure, renderLatex } from "@manuel-rhdt/formel-wasm/server";
//   configure({ wasm, font: new Uint8Array(fontBytes) });
//
// How a `.wasm` file becomes a `WebAssembly.Module` is up to the platform and its bundler; a
// worker can not compile bytes at run time.
import { makeRenderer, start } from "./server-core.js";

/** A renderer of its own. `wasm` is a `WebAssembly.Module`, `font` the bytes of an OpenType font. */
export function createRenderer(options) {
  const { font, wasm, ...rest } = options ?? {};
  if (!wasm || !font) {
    throw new TypeError("the edge entry needs `wasm` (a WebAssembly.Module) and `font` (the bytes)");
  }
  start(wasm);
  return makeRenderer(font instanceof ArrayBuffer ? new Uint8Array(font) : font, rest);
}

let shared;
function renderer() {
  if (!shared) throw new Error("call configure({ wasm, font }) before rendering");
  return shared;
}

/** Sets the renderer that `renderLatex` and `renderMathml` use. Options as in `server.js`. */
export function configure(options) {
  shared?.free();
  shared = createRenderer(options);
}

export function renderLatex(latex, options) {
  return renderer().latex(latex, options);
}

export function renderMathml(mathml) {
  return renderer().mathml(mathml);
}
