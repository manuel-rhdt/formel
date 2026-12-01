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

test("snippets does not add a second width and height", () => {
  const { svg } = snippets({
    svg: RENDERED,
    alt: "a over b",
    display: false,
    width: 3200,
    height: 1100,
    baseline: 900,
    unitsPerEm: 1000,
  });
  const open = svg.match(/^<svg[^>]*>/)[0];
  assert.equal((open.match(/width=/g) || []).length, 1, open);
  assert.equal((open.match(/height=/g) || []).length, 1, open);
  assert.match(open, /height="1\.1em" style="vertical-align:-0\.2em"/);
});

test("snippets aligns a display formula by centring it", () => {
  const { svg } = snippets({
    svg: RENDERED,
    alt: "",
    display: true,
    width: 3200,
    height: 1100,
    baseline: 900,
    unitsPerEm: 1000,
  });
  assert.match(svg, /style="display:block;margin:1em auto"/);
});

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

test("inlineHtml sizes the formula and keeps it on the baseline", () => {
  const rendering = {
    svg: RENDERED,
    width: 3200,
    height: 1100,
    baseline: 900,
    alt: "a over b",
    units_per_em: 1000,
  };
  // 3.2em and 1.1em at 1.5em, with 0.2em below the baseline
  const html = inlineHtml(rendering, { size: "1.5em" });
  assert.match(html, /width="4\.8em" height="1\.65em"/, html);
  assert.match(html, /style="vertical-align:-0\.3em"/, html);
  assert.equal((html.match(/^<svg[^>]*>/, "")[0].match(/width=/g) || []).length, 1);

  // a bare number is px
  const px = inlineHtml(rendering, { size: 18 });
  assert.match(px, /width="57\.6px" height="19\.8px"/, px);
  assert.match(px, /vertical-align:-3\.6px/, px);

  assert.throws(() => inlineHtml(rendering, { size: "wide" }), TypeError);
});

// A rendering whose image is larger than the formula's box: 50 units of margin on every side, and
// 30 more on the left for overhanging ink. The box is 3000 × 1000 with the baseline 800 below its top.
const OVERHANGING = {
  svg: '<svg width="3.130em" height="1.100em" role="img" viewBox="-80 -50 3130 1100">' +
    '<title>f</title><g fill="black" stroke="none"><path d="M0 0"/></g></svg>',
  width: 3130,
  height: 1100,
  baseline: 850,
  box_x: 80,
  box_y: 50,
  box_width: 3000,
  box_height: 1000,
  alt: "f",
  units_per_em: 1000,
};

test("inlineHtml takes exactly the formula's box and draws the overhang outside it", () => {
  const html = inlineHtml(OVERHANGING, { size: "1em" });
  const open = html.match(/^<svg[^>]*>/)[0];
  assert.match(open, /viewBox="0 0 3000 1000"/, open);
  assert.match(open, /overflow="visible"/, open);
  assert.equal((open.match(/viewBox=/g) || []).length, 1, open);
  assert.match(open, /width="3em" height="1em"/, open);
  // 200 units of the box below the baseline
  assert.match(open, /vertical-align:-0\.2em/, open);
});

test("snippets fit the inline svg to the box and give the img negative margins", () => {
  const { svg, img } = snippets({
    svg: OVERHANGING.svg,
    alt: "f",
    display: false,
    width: 3130,
    height: 1100,
    baseline: 850,
    boxX: 80,
    boxY: 50,
    boxWidth: 3000,
    boxHeight: 1000,
    unitsPerEm: 1000,
  });
  const open = svg.match(/^<svg[^>]*>/)[0];
  assert.match(open, /viewBox="0 0 3000 1000"/, open);
  assert.match(open, /overflow="visible"/, open);
  assert.match(open, /width="3em" height="1em" style="vertical-align:-0\.2em"/, open);

  // the image keeps its margin and overhang but takes only the box's room: the margin box of an
  // inline replaced element is what the line lays out, and its bottom edge sits on the baseline
  // shifted by vertical-align
  assert.match(img, /style="height:1\.1em;vertical-align:-0\.2em;margin:-0\.05em -0\.05em -0\.05em -0\.08em"/, img);
});

test("snippets lower a formula above the baseline with a negative length, not a double minus", () => {
  const { svg } = snippets({
    svg: RENDERED, alt: "", display: false, width: 3200, height: 1100, baseline: 1200, unitsPerEm: 1000,
  });
  assert.match(svg, /vertical-align:0\.1em/, svg);
  assert.doesNotMatch(svg, /--/);
});
