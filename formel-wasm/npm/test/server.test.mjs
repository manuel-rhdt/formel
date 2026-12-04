// The server entry, the way an application uses it: the built package installed in a node_modules
// and imported through the export map.
//
// Run with: node --test formel-wasm/npm/test/server.test.mjs (after building into npm/dist, see
// package.test.mjs).
import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = fileURLToPath(new URL(".", import.meta.url));
const dist = join(here, "../dist");
const fonts = join(here, "../../../web/fonts");
const STIX = join(fonts, "stixtwo-math.otf");
const NCM = join(fonts, "newcomputermodern-math.otf");

// An application directory with the package in its node_modules, as `npm install` lays it out.
const app = mkdtempSync(join(tmpdir(), "formel-server-"));
const scope = join(app, "node_modules/@manuel-rhdt");
cpSync(dist, join(scope, "formel-wasm"), { recursive: true });
process.on("exit", () => rmSync(app, { recursive: true, force: true }));

const require = createRequire(join(app, "index.js"));
// `fresh` is a module instance of its own, with a shared renderer of its own
const load = (fresh = "") =>
  import(pathToFileURL(require.resolve("@manuel-rhdt/formel-wasm/server")).href + fresh);
const server = await load();
server.configure({ font: STIX });

test("the export map picks the Node entry", () => {
  assert.match(require.resolve("@manuel-rhdt/formel-wasm/server"), /server\.js$/);
  const html = server.renderLatex("\\frac{a}{b}", { display: true });
  assert.match(html, /^<span class="formel"><svg /);
  assert.match(html, /role="math"/);
  // the MathML travels with it, hidden, and keeps the LaTeX
  assert.match(html, /<span class="formel-source" aria-hidden="true"/);
  assert.match(html, /application\/x-tex">\\frac\{a\}\{b\}</);
  // a display formula is a block for the page's stylesheet
  assert.match(html, /class="formel-display"/);
  assert.doesNotMatch(server.renderLatex("x"), /formel-display/);
});

test("the same formula is rendered once and remembered", () => {
  const a = server.renderLatex("e^{i\\pi}+1=0");
  const b = server.renderLatex("e^{i\\pi}+1=0");
  assert.equal(a, b);
  // display and inline are different formulas
  assert.notEqual(server.renderLatex("e^{i\\pi}", { display: true }), server.renderLatex("e^{i\\pi}"));
});

test("MathML works too", () => {
  const html = server.renderMathml("<math><mi>x</mi><mo>+</mo><mn>1</mn></math>");
  assert.match(html, /^<span class="formel"><svg /);
});

test("a formula that does not parse throws, or is shown as source", () => {
  assert.throws(() => server.renderLatex("x + \\notacommand y"), /notacommand|unknown|undefined/i);
  const soft = server.createRenderer({ font: STIX, onError: "source" });
  const html = soft.latex("a < \\notacommand & b");
  assert.match(html, /^<span class="formel-error" title="[^"]+">a &#60; \\notacommand &#38; b<\/span>$/);
  // the source is escaped: nothing in it can open a tag
  assert.doesNotMatch(html, /<notacommand|< \\|& b/);
  assert.throws(() => server.createRenderer({ font: STIX, onError: "ignore" }), /onError/);
  soft.free();
});

test("fonts: by path, by bytes and by URL; a missing one is an error", () => {
  const stix = server.createRenderer({ font: STIX });
  const ncm = server.createRenderer({ font: NCM });
  assert.equal(stix.unitsPerEm, 1000);
  assert.notEqual(stix.latex("\\int_a^b f(x)\\,dx"), ncm.latex("\\int_a^b f(x)\\,dx"));
  const byBytes = server.createRenderer({ font: readFileSync(NCM) });
  const byUrl = server.createRenderer({ font: pathToFileURL(NCM) });
  const expected = ncm.latex("x^2");
  assert.equal(byBytes.latex("x^2"), expected);
  assert.equal(byUrl.latex("x^2"), expected);
  assert.throws(() => server.createRenderer({}), /`font` is required/);
  assert.throws(() => server.createRenderer({ font: 42 }), /`font` is required/);
  assert.throws(() => server.createRenderer({ font: join(fonts, "no-such-font.otf") }), /ENOENT/);
  // a WOFF file is not an OpenType font to formel
  assert.throws(() => server.createRenderer({ font: new Uint8Array(100) }), /MATH/);
  for (const r of [stix, ncm, byBytes, byUrl]) r.free();
});

test("options reach the renderer", () => {
  const plain = server.createRenderer({ font: STIX });
  const reuse = server.createRenderer({ font: STIX, reuseGlyphs: true, textLayer: false });
  const polynomial = "x^2 + x^2 + x^2";
  const a = plain.latex(polynomial);
  const b = reuse.latex(polynomial);
  assert.doesNotMatch(a, /<use/);
  assert.match(b, /<defs>/);
  assert.match(b, /<use /);
  assert.ok(b.length < a.length, `${b.length} should be shorter than ${a.length}`);
  assert.match(a, /<text/);
  assert.doesNotMatch(b.split('<span class="formel-source"')[0], /<text/);
  plain.free();
  reuse.free();
});

test("the cache is bounded and keeps what was used last", () => {
  const small = server.createRenderer({ font: STIX, cacheSize: 2 });
  const first = small.latex("a");
  small.latex("b");
  small.latex("a"); // a is now the most recent, b the oldest
  small.latex("c"); // forgets b
  assert.equal(small.latex("a"), first);
  small.free();
});

test("configure replaces the shared renderer", async () => {
  const other = await load("?configure");
  other.configure({ font: NCM, onError: "source" });
  assert.match(other.renderLatex("\\notacommand"), /formel-error/);
  // a fresh instance has no renderer until it is configured
  const unconfigured = await load("?unconfigured");
  assert.throws(() => unconfigured.renderLatex("x"), /configure/);
});

test("the edge entry takes the compiled module and the font, and renders the same", async () => {
  const edge = await import(
    pathToFileURL(join(scope, "formel-wasm/server-edge.js")).href
  );
  const wasm = new WebAssembly.Module(readFileSync(join(scope, "formel-wasm/formel_wasm_bg.wasm")));
  const font = readFileSync(STIX);
  assert.throws(() => edge.renderLatex("x"), /configure/);
  assert.throws(() => edge.createRenderer({ font }), /wasm/);
  edge.configure({ wasm, font });
  assert.equal(edge.renderLatex("\\frac{a}{b}"), server.renderLatex("\\frac{a}{b}"));
  assert.equal(
    edge.renderMathml("<math><mi>x</mi></math>"),
    server.renderMathml("<math><mi>x</mi></math>"),
  );
});

// Next.js's edge sandbox makes the module in another realm: it is a WebAssembly.Module, but
// `instanceof` in the code's realm says no, and the glue would compile it as if it were bytes. A
// separate process, because the glue starts only once.
test("a module from another realm is accepted", () => {
  const script = `
    import vm from "node:vm";
    import { readFileSync } from "node:fs";
    import { configure, renderLatex } from ${JSON.stringify(
      pathToFileURL(join(scope, "formel-wasm/server-edge.js")).href,
    )};
    const bytes = readFileSync(${JSON.stringify(join(scope, "formel-wasm/formel_wasm_bg.wasm"))});
    const wasm = vm.runInNewContext("new WebAssembly.Module(bytes)", { bytes });
    if (wasm instanceof WebAssembly.Module) throw new Error("the test needs a module from another realm");
    configure({ wasm, font: readFileSync(${JSON.stringify(STIX)}) });
    process.stdout.write(renderLatex("x^2"));
  `;
  const html = execFileSync(process.execPath, ["--input-type=module", "-e", script], {
    encoding: "utf8",
  });
  assert.match(html, /^<span class="formel"><svg /);
});

test("the other runtimes' conditions point at the edge entry", () => {
  const manifest = JSON.parse(readFileSync(join(dist, "package.json"), "utf8"));
  const entry = manifest.exports["./server"];
  assert.equal(entry.node.default, "./server.js");
  for (const condition of ["workerd", "edge-light", "worker", "deno"]) {
    assert.equal(entry[condition].default, "./server-edge.js", condition);
  }
  // every file the map names is in the package
  for (const target of Object.values(entry).flatMap((v) => (typeof v === "string" ? [v] : Object.values(v)))) {
    assert.ok(manifest.files.includes(target.slice(2)), `${target} is not in "files"`);
  }
});
