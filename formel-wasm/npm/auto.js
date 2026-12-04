// Entry point for the automatic build: a classic script that finds the LaTeX in the page's own text
// and renders it, so an author writes `\( … \)` and `\[ … \]` and nothing else.
//
//     <script src="…/formel-auto.min.js" data-font="…/stixtwo-math.otf"></script>
//
// Data attributes:
//   data-font     URL of an OpenType MATH font (default: STIX Two Math v2.13 from jsDelivr)
//   data-root     CSS selector to search (default: "body")
//   data-dollar   "true" to also take inline $…$ — off by default, because prose has prices
//   data-placeholder  "skeleton" shows a grey bar instead of the formula's source while loading
//   data-source   "false" to leave out the visually hidden MathML (with the LaTeX) after each formula
//   data-a11y     "speech" to have screen readers read the <svg>'s spoken title rather than the MathML
//   data-css      "false" to leave the pending styling to the page's own stylesheet
//
// Everything the manual build exposes is still there (`MathRenderer`, `inlineHtml`, …) plus
// `formel.renderAll(root?)` for content the page adds later.
import init, { MathRenderer, Rendering, latex_to_mathml, latex_error_range } from "./formel_wasm.js";
import * as dom from "./dom.js";

const DEFAULT_FONT = "https://cdn.jsdelivr.net/gh/stipub/stixfonts@v2.13/fonts/static_otf/STIXTwoMath-Regular.otf";
const SKIP = new Set(["CODE", "PRE", "SCRIPT", "STYLE", "TEXTAREA", "KBD", "SAMP", "SVG", "MATH"]);

/**
 * Splits text into literal pieces and formulas.
 *
 * The delimiters match MathJax's TeX defaults: `$$…$$` and `\[…\]` display, `\(…\)` inline.
 * A lone `$` is only recognized when asked for, since "costs $5 and $6" is prose.
 *
 * @param {string} text
 * @param {{dollar?: boolean}} [options]
 * @returns {Array<{text: string} | {tex: string, display: boolean, whole: string}>}
 */
export function splitText(text, { dollar = false } = {}) {
  const pairs = [
    { open: "$$", close: "$$", display: true },
    { open: "\\[", close: "\\]", display: true },
    { open: "\\(", close: "\\)", display: false },
  ];
  if (dollar) {
    pairs.push({ open: "$", close: "$", display: false });
  }
  // longest opener first, so $$ is not eaten by $
  pairs.sort((a, b) => b.open.length - a.open.length);

  const escape = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const pattern = new RegExp(
    pairs.map((p, i) => `(?<g${i}>${escape(p.open)}(?<c${i}>[\\s\\S]*?)${escape(p.close)})`).join("|"),
    "g",
  );

  const pieces = [];
  let at = 0;
  for (const match of text.matchAll(pattern)) {
    const index = pairs.findIndex((_, i) => match.groups[`g${i}`] !== undefined);
    if (index < 0) continue;
    if (text[match.index - 1] === "\\") continue; // \$ stays a dollar, \[ is a delimiter
    if (match.index > at) pieces.push({ text: text.slice(at, match.index) });
    pieces.push({ tex: match.groups[`c${index}`].trim(), display: pairs[index].display, whole: match[0] });
    at = match.index + match[0].length;
  }
  if (at < text.length) pieces.push({ text: text.slice(at) });
  return pieces;
}

/// A formula for a page: sized in em of the surrounding text, on its baseline or as a block.
function element(tex, display) {
  if (formel.source) return withSource(tex, display);
  const rendering = formel.renderer.render_latex(tex, display);
  const span = document.createElement("span");
  span.className = "formel";
  span.innerHTML = formel.inlineHtml(rendering, { size: "1em", display });
  rendering.free();
  return span;
}

/// The same with the MathML kept after the <svg>, hidden visually. Assistive technology reads the
/// MathML, or with `data-a11y="speech"` the SVG's title.
function withSource(tex, display) {
  const template = document.createElement("template");
  template.innerHTML = formel.renderer.render_latex_inline(tex, display);
  const span = template.content.firstElementChild;
  if (formel.a11y !== "speech") {
    // exactly one of the two is exposed, so that nothing is read twice
    span.querySelector(".formel-source").removeAttribute("aria-hidden");
    span.querySelector("svg").setAttribute("aria-hidden", "true");
  }
  // the renderer leaves a display formula unplaced; place it as `inlineHtml` does
  if (display) Object.assign(span.querySelector("svg").style, { display: "block", margin: "1em auto" });
  return span;
}

/// Puts a placeholder around every formula the page contains, so the reader sees the source rather
/// than a flash of unstyled text — and so a stylesheet can mark it while the engine loads.
function wrapPending(root) {
  const start = typeof root === "string" ? document.querySelector(root) : root || document.querySelector(formel.root);
  if (!start) return 0;

  const walker = document.createTreeWalker(start, NodeFilter.SHOW_TEXT, {
    acceptNode(node) {
      const value = node.nodeValue;
      if (value.indexOf("\\") < 0 && !value.includes(formel.dollar ? "$" : "$$")) return NodeFilter.FILTER_REJECT;
      for (let p = node.parentElement; p; p = p.parentElement) {
        if (SKIP.has(p.tagName) || p.classList.contains("formel") || p.classList.contains("formel-pending")) {
          return NodeFilter.FILTER_REJECT;
        }
      }
      return NodeFilter.FILTER_ACCEPT;
    },
  });

  const nodes = [];
  while (walker.nextNode()) nodes.push(walker.currentNode);

  let count = 0;
  for (const node of nodes) {
    const pieces = splitText(node.nodeValue, { dollar: formel.dollar });
    if (!pieces.some((p) => p.tex !== undefined)) continue;
    const fragment = document.createDocumentFragment();
    for (const piece of pieces) {
      if (piece.text !== undefined) {
        fragment.append(piece.text);
        continue;
      }
      const span = document.createElement("span");
      span.className = "formel-pending";
      span.dataset.tex = piece.tex;
      span.dataset.display = piece.display ? "1" : "0";
      span.textContent = piece.whole;
      fragment.append(span);
      count++;
    }
    node.replaceWith(fragment);
  }
  return count;
}

/// Replaces every placeholder below `root` with the typeset formula.
function renderPending(root) {
  const start = typeof root === "string" ? document.querySelector(root) : root || document.querySelector(formel.root);
  if (!start || !formel.renderer) return 0;

  let count = 0;
  for (const el of [...start.querySelectorAll(".formel-pending")]) {
    try {
      el.replaceWith(element(el.dataset.tex, el.dataset.display === "1"));
      count++;
    } catch (e) {
      // a broken formula stays on the page as its own source, without the pending marking
      console.warn("formel:", e.message, el.dataset.tex);
      el.classList.remove("formel-pending");
    }
  }
  return count;
}

/// Both passes: wrap anything new, then typeset what is waiting. Safe to call on new content.
function renderAll(root) {
  wrapPending(root);
  return renderPending(root);
}

const script = document.currentScript || document.querySelector('script[src*="formel-auto.min.js"]');
const scriptUrl = (script && script.src) || document.baseURI;
// A version suffix looks like a file extension (`…/formel-wasm@0.3.0`), so test for the script
// itself rather than for "a dot in the last segment".
const lastSegment = new URL(scriptUrl).pathname.split("/").pop() || "";
const base = /\.m?js$/i.test(lastSegment) ? scriptUrl : scriptUrl.replace(/\/*$/, "/");
const attr = (name, fallback) => (script && script.getAttribute(`data-${name}`)) ?? fallback;

const formel = {
  ...dom,
  MathRenderer,
  Rendering,
  latex_to_mathml,
  latex_error_range,
  splitText,
  wrapPending,
  renderPending,
  renderAll,
  ready: false,
  renderer: null,
  pending: null,
  root: attr("root", "body"),
  dollar: attr("dollar", "false") === "true",
  source: attr("source", "true") !== "false",
  a11y: attr("a11y", "mathml"),
};
// The invisible text over each formula that makes it selectable; `data-text-layer="false"` drops it.
const textLayer = attr("text-layer", "true") !== "false";
// Repeated glyphs written once in `<defs>`; `data-reuse-glyphs="true"` turns it on.
const reuseGlyphs = attr("reuse-glyphs", "false") === "true";

/// The module and the font, fetched as early as possible: the download starts while the parser is
/// still working through the page, not after `DOMContentLoaded`.
function load(wasmUrl, font) {
  const module = init({ module_or_path: new URL(wasmUrl || "formel_wasm_bg.wasm", base) });
  const bytes = fetch(font || attr("font", DEFAULT_FONT)).then((r) => r.arrayBuffer());
  return Promise.all([module, bytes]).then(([, buffer]) => {
    formel.renderer = new MathRenderer(new Uint8Array(buffer));
    formel.renderer.set_text_layer(textLayer);
    formel.renderer.set_reuse_glyphs(reuseGlyphs);
    formel.ready = true;
    return formel;
  });
}

/**
 * Instantiates the module, loads the font, renders the page and resolves with this object.
 *
 * @param {object} [options]
 * @param {string} [options.wasmUrl] the module's URL; defaults to the file next to this script
 * @param {string} [options.font] the font's URL; defaults to `data-font` or STIX Two Math v2.13
 */
formel.init = function (options) {
  formel.pending = formel.pending || load(options && options.wasmUrl, options && options.font);
  // The assets may already be ready when DOMContentLoaded wraps the page.
  return formel.pending.then((self) => {
    renderPending();
    document.documentElement.dataset.formel = "ready";
    return self;
  });
};

globalThis.formel = formel;

// The page shows the source of each formula, marked as pending, until the engine is up.
document.documentElement.dataset.formel = "pending";
if (attr("placeholder", "") === "skeleton") document.documentElement.dataset.placeholder = "skeleton";
if (attr("css", "true") !== "false" && !document.querySelector("style[data-formel]")) {
  const style = document.createElement("style");
  style.setAttribute("data-formel", "");
  style.textContent =
    // a selection should not pick up the hidden MathML on top of the formula's own text layer
    ".formel-source{-webkit-user-select:none;user-select:none}" +
    "[data-formel='pending'] .formel-pending{opacity:.45;transition:opacity .15s ease-out}" +
    "[data-placeholder='skeleton'] .formel-pending{color:transparent;background:currentColor;opacity:.12;border-radius:3px;padding:0 .1em}";
  (document.head || document.documentElement).append(style);
}

// fetch now, typeset when there is a document to typeset
formel.pending = load();
if (document.readyState === "loading") {
  document.addEventListener(
    "DOMContentLoaded",
    () => {
      wrapPending();
      formel.init();
    },
    { once: true },
  );
} else {
  wrapPending();
  formel.init();
}
