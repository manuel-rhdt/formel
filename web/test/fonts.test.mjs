import test from "node:test";
import assert from "node:assert/strict";
import { encodeState, decodeState } from "../export.js";
import { normalizeFontUrl, fetchExternalFont, decodeFont, readFontName } from "../fonts.js";

test("external font URLs round trip without fetching", () => {
  const url = "https://example.org/math.woff2?version=1&x=2";
  const hash = encodeState({ source: "x", font: "external", fontUrl: url, fontName: "Latin Modern Math" });
  const { state } = decodeState(hash);
  assert.equal(state.font, "external");
  assert.equal(state.fontUrl, url);
  assert.equal(state.fontName, "Latin Modern Math");
  assert.equal(decodeState("n=Fake").state.fontName, null);
  assert.equal(decodeState("u=" + encodeURIComponent(url)).state.fontName, null);
  assert.equal(decodeState(encodeState({ ...state, font: "newcomputermodern-math.otf", fontUrl: null })).state.fontUrl, null);
});

test("reject non-HTTPS and credentials", () => {
  for (const url of ["http://example.org/f", "file:///tmp/font", "data:font/otf,x", "javascript:alert(1)", "https://user:pass@example.org/f", "//example.org/f"]) {
    assert.equal(normalizeFontUrl(url), null);
    assert.equal(decodeState("u=" + encodeURIComponent(url)).state.fontUrl, null);
  }
  assert.equal(normalizeFontUrl("https://example.org/font#fragment"), "https://example.org/font");
});

test("reject malformed fonts and oversized WOFF2 before decoder loads", async () => {
  await assert.rejects(decodeFont(new Uint8Array(4)));
  await assert.rejects(decodeFont(new Uint8Array(12)), /Expected/);
  const bytes = new Uint8Array(48);
  const view = new DataView(bytes.buffer);
  view.setUint32(0, 0x774f4632);
  view.setUint32(16, 33 * 1024 * 1024);
  await assert.rejects(decodeFont(bytes), /oversized/);
});

test("custom font fetch omits credentials and refuses redirects", async (t) => {
  const bytes = new Uint8Array(38);
  const v = new DataView(bytes.buffer);
  v.setUint32(0, 0x4f54544f);
  v.setUint16(4, 1);
  v.setUint32(12, 0x4d415448);
  v.setUint32(20, 28);
  v.setUint32(24, 10);
  const mock = t.mock.method(globalThis, "fetch", async (url, options) => {
    assert.equal(url, "https://example.org/font");
    assert.equal(options.credentials, "omit");
    assert.equal(options.redirect, "error");
    assert.equal(options.referrerPolicy, "no-referrer");
    assert.equal(options.mode, "cors");
    assert.ok(options.signal);
    return new Response(bytes);
  });
  assert.deepEqual(await fetchExternalFont("https://example.org/font"), bytes);
  assert.equal(mock.mock.callCount(), 1);
  await assert.rejects(fetchExternalFont("http://example.org/font"));
  assert.equal(mock.mock.callCount(), 1);
});

test("read Unicode full font name from sfnt name table", () => {
  const name = "Latin Modern Math";
  const bytes = new Uint8Array(46 + name.length * 2);
  const v = new DataView(bytes.buffer);
  v.setUint32(0, 0x4f54544f);
  v.setUint16(4, 1);
  v.setUint32(12, 0x6e616d65);
  v.setUint32(20, 28);
  v.setUint32(24, bytes.length - 28);
  v.setUint16(30, 1);
  v.setUint16(32, 18);
  v.setUint16(34, 3);
  v.setUint16(36, 1);
  v.setUint16(38, 0x409);
  v.setUint16(40, 4);
  v.setUint16(42, name.length * 2);
  for (let i = 0; i < name.length; i++) v.setUint16(46 + i * 2, name.charCodeAt(i));
  assert.equal(readFontName(bytes), name);
  assert.equal(readFontName(bytes.subarray(0, 40)), "");
});
