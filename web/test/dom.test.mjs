// The package's `./dom` subpath: the helpers `web/dom.js` ships as `@manuel-rhdt/formel-wasm/dom`.
//
// Run with: node --test web/test/dom.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { snippets, styleSvg, sizeSvg, svgDataUriEncoded, htmlImage, inlineHtml } from "../dom.js";

// What the renderer writes now: a viewBox in font units and a size in em.
const RENDERED =
  '<svg width="3.200em" height="1.100em" role="img" viewBox="-50 -50 3200 1100">' +
  '<title>a over b</title><g fill="black" stroke="none"><path d="M0 0"/></g></svg>';

test("sizeSvg replaces the em size the renderer wrote", () => {
  const { svg, width, height } = sizeSvg(RENDERED, 48, 1000);
  assert.ok(Math.abs(width - 153.6) < 1e-9, String(width));
  assert.ok(Math.abs(height - 52.8) < 1e-9, String(height));
  assert.equal((svg.match(/width=/g) || []).length, 1);
});

test("styleSvg keeps the title the renderer wrote", () => {
  const styled = styleSvg(RENDERED, { fg: "#336699", alt: "a over b" });
  assert.equal((styled.match(/<title/g) || []).length, 1);
  assert.match(styled, /fill="#336699"/);
});

test("htmlImage escapes the alt text", () => {
  const img = htmlImage({ src: "x.svg", alt: 'a < b "c"', width: 10.4, height: 5 });
  assert.match(img, /alt="a &lt; b &quot;c&quot;"/);
  assert.match(img, /width="10" height="5"/);
});

test("svgDataUriEncoded escapes what breaks an attribute, not everything", () => {
  const uri = svgDataUriEncoded('<svg viewBox="0 0 1 1"><path d="M0 0"/></svg>');
  assert.ok(
    uri.startsWith('data:image/svg+xml,%3Csvg viewBox=%220 0 1 1%22%3E%3Cpath d=%22M0 0%22'),
    uri,
  );
  // letters, digits and the path data stay readable, unlike base64
  assert.ok(uri.includes("M0"), uri);
});

// What the renderer writes for HTML (`Rendering.inline_svg`): fitted to the formula's box, in em,
// lowered onto the baseline, in the text colour.
const INLINE =
  '<svg height="1em" overflow="visible" role="img" style="vertical-align:-0.2em" viewBox="0 0 3000 1000" ' +
  'width="3em" xmlns="http://www.w3.org/2000/svg"><title>f</title>' +
  '<g fill="currentColor" stroke="none"><path d="M0 0"/></g></svg>';

const RENDERING = { inline_svg: INLINE, alt: "f" };

test("inlineHtml is the renderer's inline svg at 1em, in the text colour", () => {
  const html = inlineHtml(RENDERING);
  const open = html.match(/^<svg[^>]*>/)[0];
  assert.match(open, /style="vertical-align:-0\.2em"/, open);
  assert.match(open, /viewBox="0 0 3000 1000"/, open);
  assert.match(open, /overflow="visible"/, open);
  assert.match(open, /width="3em" /, open);
  assert.equal((open.match(/style=/g) || []).length, 1, open);
  assert.match(html, /fill="currentColor"/);
  assert.equal((html.match(/<title/g) || []).length, 1, html);
});

test("inlineHtml scales through the element's font size and recolours", () => {
  const html = inlineHtml(RENDERING, { size: "1.5em", color: "#336699" });
  assert.match(html, /style="font-size:1\.5em;vertical-align:-0\.2em"/, html);
  assert.match(html, /fill="#336699"/, html);
  assert.doesNotMatch(html, /currentColor/);

  // a bare number is px
  assert.match(inlineHtml(RENDERING, { size: 18 }), /style="font-size:18px;vertical-align:-0\.2em"/);
  assert.throws(() => inlineHtml(RENDERING, { size: "wide" }), TypeError);
  assert.throws(() => inlineHtml({ svg: INLINE, alt: "" }), TypeError);
});

test("inlineHtml makes a display formula a centred block", () => {
  const html = inlineHtml(RENDERING, { display: true });
  assert.match(html, /^<svg style="display:block;margin:1em auto;max-width:100%;height:auto"/, html);
  assert.doesNotMatch(html, /vertical-align/);
});

// The image for an <img>: 50 units of margin on every side and 30 more on the left for
// overhanging ink, around a box of 3000 × 1000 with the baseline 800 below its top.
const IMAGE = {
  imgSvg: '<svg width="3.130em" height="1.100em" viewBox="-80 -50 3130 1100"><path d="M0 0"/></svg>',
  width: 3130,
  height: 1100,
  baseline: 850,
  boxX: 80,
  boxY: 50,
  boxWidth: 3000,
  boxHeight: 1000,
  unitsPerEm: 1000,
};

test("snippets use the inline svg as it is and give the img negative margins", () => {
  const { svg, img } = snippets({ ...IMAGE, inlineSvg: INLINE, alt: "f", display: false });
  assert.equal(svg, INLINE);
  // the image keeps its margin and overhang but takes only the box's room: the margin box of an
  // inline replaced element is what the line lays out, and its bottom edge sits on the baseline
  // shifted by vertical-align
  assert.match(img, /style="height:1\.1em;vertical-align:-0\.2em;margin:-0\.05em -0\.05em -0\.05em -0\.08em"/, img);
});

test("snippets centre a display formula", () => {
  const { svg, img } = snippets({ ...IMAGE, inlineSvg: INLINE, alt: "f", display: true });
  assert.match(svg, /^<svg style="display:block;margin:1em auto;max-width:100%;height:auto"/, svg);
  assert.match(img, /display:block;margin:0\.95em auto 0\.95em/, img);
});

test("snippets lower a formula above the baseline with a negative length, not a double minus", () => {
  const { img } = snippets({ ...IMAGE, baseline: 1200, inlineSvg: INLINE, alt: "", display: false });
  assert.match(img, /vertical-align:0\.15em/, img);
  assert.doesNotMatch(img, /--/);
});
