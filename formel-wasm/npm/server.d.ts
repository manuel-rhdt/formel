export interface ServerOptions {
  /**
   * The math font: a path, a `file:` URL, the bytes of an OpenType font with a MATH table, or
   * the name of a font of `@manuel-rhdt/formel-fonts`. Default `"stix-two-math"`.
   */
  font?:
    | "stix-two-math"
    | "new-computer-modern-math"
    | (string & {})
    | URL
    | Uint8Array
    | ArrayBuffer;
  /** The module's bytes or a compiled module, if the default path to it does not work. */
  wasm?: BufferSource | WebAssembly.Module;
  /** A formula that does not parse: `"throw"` (default) or `"source"`, which returns
   * `<span class="formel-error" title="reason">source</span>`. */
  onError?: "throw" | "source";
  /** Write each glyph a formula repeats once, in `<defs>`. Default `false`. */
  reuseGlyphs?: boolean;
  /** The invisible, selectable text over the glyphs. Default `true`. */
  textLayer?: boolean;
  /** CSS `font-feature-settings`, e.g. `"ss01"`. */
  fontFeatures?: string;
  /** How many formulas are remembered. Default 1000. */
  cacheSize?: number;
}

export interface FormulaOptions {
  /** A display formula rather than one in the text line. Default `false`. */
  display?: boolean;
}

export interface Renderer {
  /** LaTeX (without `$`) to `<span class="formel">…</span>`. */
  latex(latex: string, options?: FormulaOptions): string;
  /** A trusted `<math>` element to the same HTML. */
  mathml(mathml: string): string;
  readonly unitsPerEm: number;
  /** Releases the font; the renderer can not be used afterwards. */
  free(): void;
}

/** A renderer of its own, for another font or other settings. */
export function createRenderer(options?: ServerOptions): Renderer;
/** Replaces the renderer behind `renderLatex` and `renderMathml`. Call before the first render. */
export function configure(options?: ServerOptions): void;
/** LaTeX (without `$`) to HTML: the SVG as math, then the MathML, hidden. */
export function renderLatex(latex: string, options?: FormulaOptions): string;
/** A trusted `<math>` element to HTML. */
export function renderMathml(mathml: string): string;
