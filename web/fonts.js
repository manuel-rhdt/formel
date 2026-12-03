// Paths verified against the MathFonts repository at this commit.
const CDN = "https://cdn.jsdelivr.net/gh/MathFonts/MathFonts.github.io@5e6e0e11dccc48e2e1f486a048ed98dcdd15b768/";
const paths = new Map(Object.entries({
  "texgyrepagella-math.otf": "TeXGyrePagella/texgyrepagella-math.woff2",
  "texgyretermes-math.otf": "TeXGyreTermes/texgyretermes-math.woff2",
  "texgyreschola-math.otf": "TeXGyreSchola/texgyreschola-math.woff2",
  "texgyrebonum-math.otf": "TeXGyreBonum/texgyrebonum-math.woff2",
  "libertinus-math.otf": "Libertinus/libertinusmath-regular.woff2",
  "stixtwo-math.otf": "STIXTwo/STIXTwoMath-Regular.woff2",
  "garamond-math.otf": "Garamond/Garamond-Math.woff2",
  "xcharter-math.otf": "XCharter/XCharter-Math.woff2",
  "firamath-regular.otf": "FiraMath/FiraMath-Regular.woff2",
  "notosans-math.ttf": "NotoSans/NotoSansMath-Regular.woff2",
  "euler-math.otf": "Euler/Euler-Math.woff2",
  "concrete-math.otf": "ConcMath/Concrete-Math.woff2",
}));

export function fontUrl(file) {
  if (file === "newcomputermodern-math.otf") return "./fonts/" + file;
  if (file === "lisnoti-regular.ttf") {
    return "https://cdn.jsdelivr.net/gh/Lisnoti/Lisnoti@lisnoti-v2.006/font-Lisnoti/Lisnoti-ttf/Lisnoti-Regular.ttf";
  }
  const path = paths.get(file);
  if (!path) throw new Error("Unknown font: " + file);
  return CDN + path;
}

let decoder;
function loadDecoder() {
  if (!decoder) {
    decoder = new Promise((resolve, reject) => {
      const script = document.createElement("script");
      script.src = "https://cdn.jsdelivr.net/npm/wawoff2@2.0.1/build/decompress_binding.js";
      window.Module = {
        onRuntimeInitialized() { resolve(window.Module); },
        onAbort(reason) { reject(new Error(String(reason))); },
      };
      script.onerror = () => {
        script.remove();
        reject(new Error("Could not load WOFF2 decoder"));
      };
      document.head.appendChild(script);
    });
    decoder.catch(() => { decoder = undefined; });
  }
  return decoder;
}

// Custom URLs are data, never script or CSS sources.
export function normalizeFontUrl(value) {
  if (typeof value !== "string" || value.length > 4096) return null;
  try {
    const url = new URL(value.trim());
    if (url.protocol !== "https:" || url.username || url.password) return null;
    url.hash = "";
    return url.href;
  } catch { return null; }
}

// Font names in shared links are untrusted display metadata, not verified identities.
export function normalizeFontName(value) {
  return typeof value === "string"
    ? value.replace(/[\u0000-\u001f\u007f-\u009f\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069]/g, " ").replace(/\s+/g, " ").trim().slice(0, 160)
    : "";
}

// Prefer Unicode full names (name ID 4), then typographic family or family.
export function readFontName(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (bytes.length < 12) return "";
  const count = view.getUint16(4);
  for (let i = 0; i < count; i++) {
    const at = 12 + i * 16;
    if (at + 16 > bytes.length) break;
    if (view.getUint32(at) !== 0x6e616d65) continue;
    const start = view.getUint32(at + 8), end = start + view.getUint32(at + 12);
    if (end > bytes.length || start + 6 > end) return "";
    const records = view.getUint16(start + 2), storage = start + view.getUint16(start + 4);
    let best = "", score = -1;
    for (let j = 0; j < records; j++) {
      const r = start + 6 + 12 * j;
      if (r + 12 > end) break;
      const platform = view.getUint16(r), lang = view.getUint16(r + 4), id = view.getUint16(r + 6);
      if (![0, 3].includes(platform) || ![4, 16, 1].includes(id)) continue;
      const length = view.getUint16(r + 8), pos = storage + view.getUint16(r + 10);
      if (pos + length > end || length % 2) continue;
      const name = normalizeFontName(new TextDecoder("utf-16be").decode(bytes.subarray(pos, pos + length)));
      const rank = (id === 4 ? 30 : id === 16 ? 20 : 10) + (lang === 0x409 ? 2 : 0);
      if (name && rank > score) { best = name; score = rank; }
    }
    return best;
  }
  return "";
}

export function fallbackFontName(url) {
  const path = new URL(url).pathname.split("/").pop();
  try { return normalizeFontName(decodeURIComponent(path).replace(/\.(otf|ttf|woff2)$/i, "")); }
  catch { return normalizeFontName(path); }
}

const MAX_DOWNLOAD = 10 * 1024 * 1024;
const MAX_FONT = 32 * 1024 * 1024;

async function readLimited(response) {
  if (Number(response.headers.get("content-length")) > MAX_DOWNLOAD) {
    await response.body?.cancel();
    throw new Error("Font download exceeds 10 MiB");
  }
  const reader = response.body.getReader();
  const chunks = [];
  let length = 0;
  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      length += value.length;
      if (length > MAX_DOWNLOAD) throw new Error("Font download exceeds 10 MiB");
      chunks.push(value);
    }
  } catch (error) {
    await reader.cancel().catch(() => {});
    throw error;
  } finally { reader.releaseLock(); }
  const bytes = new Uint8Array(length);
  let offset = 0;
  for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.length; }
  return bytes;
}

export async function decodeFont(bytes) {
  if (bytes.length < 12 || bytes.length > MAX_FONT) throw new Error("Invalid font size");
  let view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (view.getUint32(0) === 0x774f4632) {
    if (bytes.length < 48 || view.getUint32(16) > MAX_FONT || view.getUint32(16) < 12)
      throw new Error("Invalid or oversized WOFF2 font");
    const module = await loadDecoder();
    const decoded = module.decompress(bytes);
    if (!decoded || decoded.length < 12 || decoded.length > MAX_FONT)
      throw new Error("WOFF2 decompression failed or font exceeds 32 MiB");
    bytes = new Uint8Array(decoded);
    view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  }
  if (![0x00010000, 0x4f54544f, 0x74727565].includes(view.getUint32(0)))
    throw new Error("Expected an OTF, TTF or WOFF2 font");
  const count = view.getUint16(4);
  if (12 + 16 * count > bytes.length) throw new Error("Invalid font table directory");
  let math = false;
  for (let i = 0; i < count; i++) {
    const at = 12 + i * 16;
    const offset = view.getUint32(at + 8), length = view.getUint32(at + 12);
    if (offset + length > bytes.length) throw new Error("Invalid font table");
    if (view.getUint32(at) === 0x4d415448 && length >= 10) math = true;
  }
  if (!math) throw new Error("Font has no MATH table");
  return bytes;
}

export async function fetchExternalFont(value) {
  const url = normalizeFontUrl(value);
  if (!url) throw new Error("Enter a valid HTTPS font URL without credentials");
  const response = await fetch(url, {
    mode: "cors", credentials: "omit", referrerPolicy: "no-referrer",
    redirect: "error", signal: AbortSignal.timeout(15000),
  });
  if (!response.ok) throw new Error(`Font download failed (HTTP ${response.status})`);
  return decodeFont(await readLimited(response));
}

export async function fetchFont(file) {
  const response = await fetch(fontUrl(file));
  if (!response.ok) throw new Error(`could not load ${file} (HTTP ${response.status})`);
  return decodeFont(await readLimited(response));
}
