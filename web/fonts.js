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
  "lisnoti-regular.ttf": "lisnoti/Lisnoti-Regular.ttf",
  "euler-math.otf": "Euler/Euler-Math.woff2",
  "concrete-math.otf": "ConcMath/Concrete-Math.woff2",
}));

export function fontUrl(file) {
  if (file === "newcomputermodern-math.otf") return "./fonts/" + file;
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

export async function fetchFont(file) {
  const url = fontUrl(file);
  const response = await fetch(url);
  if (!response.ok) throw new Error(`could not load ${file} (HTTP ${response.status})`);
  const bytes = new Uint8Array(await response.arrayBuffer());
  if (bytes.length >= 4 && new DataView(bytes.buffer).getUint32(0) === 0x774f4632) {
    const module = await loadDecoder();
    const decoded = module.decompress(bytes);
    if (!decoded || !decoded.length) throw new Error("WOFF2 decompression failed: " + file);
    return new Uint8Array(decoded);
  }
  return bytes;
}
