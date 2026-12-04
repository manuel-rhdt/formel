export interface EdgeOptions {
  /** The compiled module, from importing `@manuel-rhdt/formel-wasm/formel_wasm_bg.wasm`. */
  wasm: WebAssembly.Module;
  /** The bytes of an OpenType font with a MATH table. */
  font: Uint8Array | ArrayBuffer;
  onError?: "throw" | "source";
  reuseGlyphs?: boolean;
  textLayer?: boolean;
  fontFeatures?: string;
  cacheSize?: number;
}

export interface FormulaOptions {
  display?: boolean;
}

export interface Renderer {
  latex(latex: string, options?: FormulaOptions): string;
  mathml(mathml: string): string;
  readonly unitsPerEm: number;
  free(): void;
}

export function createRenderer(options: EdgeOptions): Renderer;
/** Sets the renderer behind `renderLatex` and `renderMathml`. Needed before the first render. */
export function configure(options: EdgeOptions): void;
export function renderLatex(latex: string, options?: FormulaOptions): string;
export function renderMathml(mathml: string): string;
