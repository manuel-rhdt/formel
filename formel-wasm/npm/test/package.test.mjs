// Checks the package as it will be published: a directory built by formel-wasm/build-wasm.sh
// --typescript with package.json and README.md copied in (see .github/workflows/npm.yml).
//
// Run with: node --test formel-wasm/npm/test/package.test.mjs
//
// The point is to exercise the shipped artifact, not the crate: the glue is the wasm-bindgen
// `--target web` output, the module is the wasm-opt'ed one, and the font is the test font from the
// repository (the package ships no font, the user supplies one).
import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const dist = new URL("../dist/", import.meta.url);
const at = (name) => new URL(name, dist);

const glue = await import(at("formel_wasm.js").href);
const wasm = await readFile(at("formel_wasm_bg.wasm"));
// Node's fetch cannot read `file:` URLs, so hand the glue the bytes wrapped in a Response: that is
// the streaming path a browser takes when the server sends `application/wasm`.
await glue.default(
  new Response(wasm, { headers: { "content-type": "application/wasm" } }),
);

const font = new Uint8Array(
  await readFile(new URL("../../../tests/testfiles/latinmodern-math.otf", import.meta.url)),
);

test("the module instantiates and renders MathML to SVG", () => {
  const renderer = new glue.MathRenderer(font);
  assert.ok(renderer.units_per_em() === 1000 || renderer.units_per_em() > 0);

  const rendering = renderer.render("<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>", false);
  assert.ok(rendering.svg.startsWith("<svg"), `not an SVG: ${rendering.svg.slice(0, 40)}`);
  assert.match(rendering.svg, /viewBox=/);
  assert.ok(rendering.width > 0 && rendering.height > 0);
  // the baseline is inside the box, which is what makes the result placeable inline
  assert.ok(rendering.baseline >= 0 && rendering.baseline <= rendering.height);

  assert.ok(renderer.render_svg("<math><mi>x</mi></math>").startsWith("<svg"));
});

test("LaTeX converts to MathML, and a syntax error reports its range", () => {
  const mathml = glue.latex_to_mathml("\\det \\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}", true);
  assert.match(mathml, /<mtable/);
  assert.match(mathml, /application\/x-tex/);

  // the README's "LaTeX in, SVG out" path
  const renderer = new glue.MathRenderer(font);
  assert.ok(renderer.render_svg(mathml).startsWith("<svg"));

  assert.equal(glue.latex_error_range("\\frac{a}{b}", true), undefined);
  // `\notacommand` is what the crate's own test uses as a certain error; the range is a typed array
  const range = Array.from(glue.latex_error_range("x + \\notacommand y", true) ?? []);
  assert.equal(range.length, 2, `expected a range, got ${range}`);
  // the command starts after "x + "
  assert.deepEqual(range, [4, 16]);
});

test("the ./dom helpers work on a real rendering", async () => {
  const dom = await import(at("dom.js").href);
  const renderer = new glue.MathRenderer(font);
  const rendering = renderer.render("<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>", false);

  // the one-call path from LaTeX to an element for a page
  const fromLatex = renderer.render_latex("\\frac{a}{b}", false);
  const inline = dom.inlineHtml(fromLatex, { size: "1.2em" });
  assert.match(inline, /^<svg /, inline);
  assert.match(inline, /style="font-size:1\.2em;vertical-align:-\d/, inline);
  // the element takes the formula's box: no margin in the viewBox, overhanging ink drawn outside
  assert.match(inline, /^<svg [^>]*viewBox="0 0 [\d.]+ [\d.]+"/, inline);
  assert.match(inline, /^<svg [^>]*overflow="visible"/, inline);

  const styled = dom.styleSvg(rendering.svg, { fg: "#336699", alt: "a over b" });
  // the renderer already named the SVG, so its title is kept rather than a second one added
  assert.equal((styled.match(/<title/g) || []).length, 1, styled);
  assert.match(styled, /fill="#336699"/);

  // the renderer's HTML: the <svg> as math, then the MathML (with its LaTeX) hidden
  const element = renderer.render_latex_inline("\\frac{a}{b}", false);
  assert.match(element, /^<span class="formel"><svg [^>]*role="math"[^>]*style="vertical-align:-\d/, element);
  assert.match(element, /fill="currentColor"/, element);
  assert.match(element, /<\/svg><span class="formel-source" aria-hidden="true" style="[^"]*"><math/, element);
  assert.match(element, /application\/x-tex">\\frac\{a\}\{b\}</, element);

  const snippets = dom.snippets({
    inlineSvg: rendering.inline_svg,
    imgSvg: styled,
    alt: "a over b",
    display: false,
    width: rendering.width,
    height: rendering.height,
    baseline: rendering.baseline,
    boxX: rendering.box_x,
    boxY: rendering.box_y,
    boxWidth: rendering.box_width,
    boxHeight: rendering.box_height,
    unitsPerEm: renderer.units_per_em(),
  });
  // one size and one style on the root element (a fraction's rule has its own `width`, so look at
  // the root element only)
  const open = snippets.svg.match(/^<svg[^>]*>/)[0];
  assert.equal((open.match(/width=/g) || []).length, 1, open);
  assert.equal((open.match(/height=/g) || []).length, 1, open);
  assert.match(open, /style="vertical-align:-\d/);
  assert.ok(snippets.img.startsWith('<img src="data:image/svg+xml,'));
});

// The `<script>` build: one classic script that puts the same API on a global and fetches the
// module from its own directory. Evaluated the way a browser would run it, with a stubbed DOM, so
// the test also covers the URL resolution that a typo in the entry would break.
test("the <script> bundle instantiates from the script's own directory", async () => {
  const code = await readFile(at("formel.min.js"), "utf8");
  // A classic script: module syntax here and the browser refuses to run the file at all. (The glue's
  // own default-URL path still mentions import.meta, but `init()` always passes a URL, so it cannot
  // be reached; the fetch below is what proves the resolution works.)
  assert.doesNotMatch(code, /^\s*(import|export)\s/m, "an IIFE must contain no module syntax");

  // Runs the bundle the way a page does, from a chosen script URL, and returns what it fetched.
  const boot = async (scriptUrl) => {
    const requested = [];
    const sandbox = {
      URL,
      Response,
      TextDecoder,
      TextEncoder,
      console,
      fetch: async (input) => {
        const url = typeof input === "string" ? input : (input && input.url) || String(input);
        requested.push(url);
        return new Response(wasm, { headers: { "content-type": "application/wasm" } });
      },
      document: { currentScript: { src: scriptUrl }, querySelector: () => null, baseURI: "https://cdn.example/" },
    };
    vm.runInNewContext(code, sandbox);
    const formel = sandbox.formel;
    assert.ok(formel, "the bundle must define a global `formel`");
    assert.equal(formel.ready, false);
    assert.equal(typeof formel.MathRenderer, "function");
    assert.equal(typeof formel.inlineHtml, "function", "the dom helpers travel with it");
    await formel.init();
    assert.equal(formel.ready, true);
    return { formel, requested };
  };

  // the module beside the script
  const file = await boot("https://cdn.example/lib/formel.min.js");
  assert.deepEqual(file.requested, ["https://cdn.example/lib/formel_wasm_bg.wasm"]);

  // the package root URL, which is what `jsdelivr`/`unpkg` point at: there is no file name to strip
  const root = await boot("https://cdn.jsdelivr.net/npm/@manuel-rhdt/formel-wasm@0.3.0");
  assert.deepEqual(root.requested, [
    "https://cdn.jsdelivr.net/npm/@manuel-rhdt/formel-wasm@0.3.0/formel_wasm_bg.wasm",
  ]);

  const renderer = new root.formel.MathRenderer(font);
  const rendering = renderer.render_latex("\\frac{a}{b}", false);
  assert.ok(rendering.svg.startsWith("<svg"), rendering.svg.slice(0, 40));
  assert.match(root.formel.inlineHtml(rendering, { size: "1em" }), /^<svg /);
});

test("the automatic build splits text into maths the way the page expects", async () => {
  const code = await readFile(at("formel-auto.min.js"), "utf8");
  assert.doesNotMatch(code, /^\s*(import|export)\s/m, "an IIFE must contain no module syntax");

  const documentElement = { dataset: {} };
  const sandbox = {
    URL,
    console,
    // nothing ever settles: this test exercises splitText, not the loading
    fetch: () => new Promise(() => {}),
    document: {
      readyState: "loading", // so init() waits for a DOMContentLoaded that never comes
      documentElement,
      head: { append: () => {} },
      createElement: () => ({ setAttribute: () => {}, textContent: "" }),
      addEventListener: () => {},
      currentScript: { src: "https://cdn.example/lib/formel-auto.min.js", getAttribute: () => null },
      querySelector: () => null,
      baseURI: "https://cdn.example/",
    },
  };
  vm.runInNewContext(code, sandbox);
  const formel = sandbox.formel;
  assert.equal(typeof formel.renderAll, "function");
  assert.equal(typeof formel.splitText, "function");
  // the page is marked as pending from the first moment, which is what the placeholder CSS keys on
  assert.equal(documentElement.dataset.formel, "pending");

  // objects made inside the vm have that realm's prototypes, so compare plain data
  const split = (text, options) => JSON.parse(JSON.stringify(formel.splitText(text, options)));

  // The delimiters MathJax's TeX input uses by default.
  assert.deepEqual(split("a \\(x^2\\) b"), [
    { text: "a " },
    { tex: "x^2", display: false, whole: "\\(x^2\\)" },
    { text: " b" },
  ]);
  assert.deepEqual(split("\\[\\frac{a}{b}\\]"), [
    { tex: "\\frac{a}{b}", display: true, whole: "\\[\\frac{a}{b}\\]" },
  ]);

  for (const options of [undefined, { dollar: true }]) {
    assert.deepEqual(split("$$x^2$$", options), [
      { tex: "x^2", display: true, whole: "$$x^2$$" },
    ]);
  }

  // a lone $ is prose unless asked for, and then it still skips an escaped one
  assert.deepEqual(split("costs $5 and $6"), [{ text: "costs $5 and $6" }]);
  assert.equal(split("$x$", { dollar: true }).length, 1);
  assert.deepEqual(split("\\$5 and $6", { dollar: true }).map((p) => p.text ?? p.tex), [
    "\\$5 and $6",
  ]);

  // an unclosed delimiter is text, not a formula
  assert.deepEqual(split("a \\(\\frac{1}{ b"), [{ text: "a \\(\\frac{1}{ b" }]);
});

/// Just enough of a `<template>` to see what the automatic build does to the renderer's HTML.
function fakeTemplate() {
  const part = () => ({
    style: {},
    set: {},
    removed: [],
    setAttribute(name, value) { this.set[name] = value; },
    removeAttribute(name) { this.removed.push(name); },
  });
  const element = { svg: part(), source: part() };
  element.querySelector = (selector) => (selector === "svg" ? element.svg : element.source);
  return {
    set innerHTML(html) { element.html = html; },
    content: { firstElementChild: element },
  };
}

for (const assetsFirst of [true, false]) {
  const order = assetsFirst ? "assets load before" : "assets load after";
  test("the automatic build typesets when " + order + " DOMContentLoaded", async () => {
    const code = await readFile(at("formel-auto.min.js"), "utf8");
    const documentElement = { dataset: {} };
    const placeholders = [];
    const rendered = [];
    const text = {
      nodeValue: assetsFirst ? "\\(x^2\\)" : "$$x^2$$",
      replaceWith(fragment) { placeholders.push(...fragment.children); },
    };
    const root = { querySelectorAll: () => placeholders };
    let onDOMContentLoaded;
    let releaseAssets;
    const assets = new Promise((resolve) => { releaseAssets = resolve; });
    const sandbox = {
      URL,
      Response,
      TextDecoder,
      TextEncoder,
      console,
      fetch: async (url) => {
        await assets;
        return String(url).endsWith(".wasm")
          ? new Response(wasm, { headers: { "content-type": "application/wasm" } })
          : new Response(font);
      },
      NodeFilter: { SHOW_TEXT: 4, FILTER_ACCEPT: 1 },
      document: {
        readyState: "loading",
        documentElement,
        currentScript: {
          src: "https://cdn.example/lib/formel-auto.min.js",
          getAttribute: (name) => name === "data-css" ? "false" : null,
        },
        querySelector: () => root,
        addEventListener: (name, callback) => {
          assert.equal(name, "DOMContentLoaded");
          onDOMContentLoaded = callback;
        },
        createTreeWalker: (_root, _filter, { acceptNode }) => {
          const nodes = [text].filter((node) => acceptNode(node) === 1);
          return { nextNode() { return (this.currentNode = nodes.shift()); } };
        },
        createDocumentFragment: () => ({
          children: [],
          append(child) { this.children.push(child); },
        }),
        createElement: (tag) => tag === "template" ? fakeTemplate() : {
          dataset: {},
          replaceWith(element) { rendered.push(element); },
        },
      },
    };
    vm.runInNewContext(code, sandbox);
    if (assetsFirst) {
      releaseAssets();
      await sandbox.formel.pending;
    }
    onDOMContentLoaded();
    if (!assetsFirst) releaseAssets();
    await sandbox.formel.pending;

    assert.equal(documentElement.dataset.formel, "ready");
    assert.equal(rendered.length, 1);
    assert.match(rendered[0].html, /^<span class="formel"><svg /);
    // by default the MathML is what assistive technology reads, and only that
    assert.deepEqual(rendered[0].source.removed, ["aria-hidden"]);
    assert.deepEqual(rendered[0].svg.set, { "aria-hidden": "true" });
  });
}

test("the tarball contains what the export map points at", async () => {
  const output = execFileSync("npm", ["pack", "--dry-run", "--json"], {
    cwd: fileURLToPath(dist),
    encoding: "utf8",
    stdio: ["ignore", "pipe", "ignore"],
  });
  const parsed = JSON.parse(output);
  // npm >= 11 keys the report by package name, older versions return a one-element array
  const report = Array.isArray(parsed) ? parsed[0] : Object.values(parsed)[0];
  const packed = new Set(report.files.map((file) => file.path));

  for (const required of [
    "package.json",
    "README.md",
    "LICENSE",
    "THIRD_PARTY.md",
    "formel_wasm.js",
    "formel_wasm.d.ts",
    "formel_wasm_bg.wasm",
    "formel_wasm_bg.wasm.d.ts",
    "dom.js",
    "dom.d.ts",
    "server.js",
    "server-core.js",
    "server-edge.js",
    "server.d.ts",
    "server-edge.d.ts",
    "formel.min.js",
    "formel-auto.min.js",
  ]) {
    assert.ok(packed.has(required), `${required} is missing from the published files`);
  }
  // npm shows the licence from the tarball; a package without one is a licence violation, not a style nit
  const manifest = JSON.parse(await readFile(at("package.json"), "utf8"));
  assert.equal(manifest.license, "MIT");
  assert.ok(packed.has("LICENSE"), "the MIT text has to travel with the binary");
  // nothing from the build directory leaks in
  for (const file of packed) {
    assert.ok(!file.includes("..") && !file.startsWith("/"), `unexpected path ${file}`);
  }
});
