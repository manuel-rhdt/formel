# formel

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/hero-dark.svg"><img alt="The Rogers–Ramanujan continued fraction R(q) and its infinite product formula" src="docs/img/hero-light.svg" height="170"></picture></p>

<details>
<summary>MathML source</summary>

```xml
<math display="block" alttext="Rogers–Ramanujan continued fraction: R of q equals q to the one fifth over one plus q over one plus q squared over one plus and so on, equals q to the one fifth times the product over n from 1 to infinity of (1 minus q to the 5n minus 1)(1 minus q to the 5n minus 4) over (1 minus q to the 5n minus 2)(1 minus q to the 5n minus 3)">
  <mrow>
    <mi>R</mi><mo stretchy="false">(</mo><mi>q</mi><mo stretchy="false">)</mo>
    <mo>=</mo>
    <mfrac>
      <msup><mi>q</mi><mrow><mn>1</mn><mo>/</mo><mn>5</mn></mrow></msup>
      <mstyle displaystyle="true" scriptlevel="0">
        <mn>1</mn><mo>+</mo>
        <mfrac>
          <mi>q</mi>
          <mstyle displaystyle="true" scriptlevel="0">
            <mn>1</mn><mo>+</mo>
            <mfrac>
              <msup><mi>q</mi><mn>2</mn></msup>
              <mstyle displaystyle="true" scriptlevel="0">
                <mn>1</mn><mo>+</mo>
                <mfrac>
                  <msup><mi>q</mi><mn>3</mn></msup>
                  <mstyle displaystyle="true" scriptlevel="0">
                    <mn>1</mn><mo>+</mo><mo>&dtdot;</mo>
                  </mstyle>
                </mfrac>
              </mstyle>
            </mfrac>
          </mstyle>
        </mfrac>
      </mstyle>
    </mfrac>
    <mo>=</mo>
    <msup><mi>q</mi><mrow><mn>1</mn><mo>/</mo><mn>5</mn></mrow></msup>
    <munder>
      <munder>
        <mrow>
          <munderover>
            <mo>&prod;</mo>
            <mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow>
            <mi>&infin;</mi>
          </munderover>
          <mfrac>
            <mrow>
              <mo stretchy="false">(</mo><mn>1</mn><mo>&minus;</mo><msup><mi>q</mi><mrow><mn>5</mn><mi>n</mi><mo>&minus;</mo><mn>1</mn></mrow></msup><mo stretchy="false">)</mo>
              <mo stretchy="false">(</mo><mn>1</mn><mo>&minus;</mo><msup><mi>q</mi><mrow><mn>5</mn><mi>n</mi><mo>&minus;</mo><mn>4</mn></mrow></msup><mo stretchy="false">)</mo>
            </mrow>
            <mrow>
              <mo stretchy="false">(</mo><mn>1</mn><mo>&minus;</mo><msup><mi>q</mi><mrow><mn>5</mn><mi>n</mi><mo>&minus;</mo><mn>2</mn></mrow></msup><mo stretchy="false">)</mo>
              <mo stretchy="false">(</mo><mn>1</mn><mo>&minus;</mo><msup><mi>q</mi><mrow><mn>5</mn><mi>n</mi><mo>&minus;</mo><mn>3</mn></mrow></msup><mo stretchy="false">)</mo>
            </mrow>
          </mfrac>
        </mrow>
        <mo>&UnderBrace;</mo>
      </munder>
      <mstyle displaystyle="true">
        <mfrac>
          <mrow><msub><mrow><mo stretchy="false">(</mo><mi>q</mi><mo>;</mo><msup><mi>q</mi><mn>5</mn></msup><mo stretchy="false">)</mo></mrow><mi>&infin;</mi></msub><msub><mrow><mo stretchy="false">(</mo><msup><mi>q</mi><mn>4</mn></msup><mo>;</mo><msup><mi>q</mi><mn>5</mn></msup><mo stretchy="false">)</mo></mrow><mi>&infin;</mi></msub></mrow>
          <mrow><msub><mrow><mo stretchy="false">(</mo><msup><mi>q</mi><mn>2</mn></msup><mo>;</mo><msup><mi>q</mi><mn>5</mn></msup><mo stretchy="false">)</mo></mrow><mi>&infin;</mi></msub><msub><mrow><mo stretchy="false">(</mo><msup><mi>q</mi><mn>3</mn></msup><mo>;</mo><msup><mi>q</mi><mn>5</mn></msup><mo stretchy="false">)</mo></mrow><mi>&infin;</mi></msub></mrow>
        </mfrac>
      </mstyle>
    </munder>
  </mrow>
</math>
```

</details>

---

[![crates.io](https://img.shields.io/crates/v/formel.svg)](https://crates.io/crates/formel)
[![docs.rs](https://docs.rs/formel/badge.svg)](https://docs.rs/formel)
[![npm](https://img.shields.io/npm/v/@manuel-rhdt/formel-wasm.svg)](https://www.npmjs.com/package/@manuel-rhdt/formel-wasm)

A Rust library that lays out mathematical formulas specified in **MathML** using
OpenType MATH font technology and [harfrust](https://github.com/harfbuzz/harfrust) and
[read-fonts](https://github.com/googlefonts/fontations) (the pure-Rust fontations stack).
It implements a wide variety of mathematical typesetting features: script and fraction placement, stretchy operators,
radicals, tables, accents, italic corrections, math kerning and more, comparable in quality to
modern TeX engines like LuaTeX and XeTeX.

**Formel is designed to be easy to embed.** Through [`formel::host`][host-api], a host application
supplies its own DOM and computed styles, and Formel lays out the math for the host to draw.
The optional MathML parser and SVG renderer also work together for standalone rendering.

[host-api]: https://docs.rs/formel/latest/formel/host/

## Playground

**[Try it in the browser →](https://manuel-rhdt.github.io/formel/)** Type LaTeX or MathML, compare the
bundled fonts (or drop in your own), and copy or download the result as SVG or PNG. The demo is this crate
compiled to WebAssembly, resulting in a **small WebAssembly bundle of ~1 MB**.

> [!NOTE]
> The playground and the WebAssembly package use [_math-core_](https://github.com/tmke8/math-core), a small Rust LaTeX-to-MathML 
> converter to handle a subset of latex syntax. _formel_ itself only accepts MathML input.

## Contents

- [Usage](#usage)
  - [MathJax / KaTeX replacement](#mathjax--katex-replacement)
  - [Rust](#rust)
  - [JavaScript](#javascript)
- [Supported features](#supported-features)
  - [`mi`](#mi)
  - [`msub, msup, msubsup`](#msub-msup-msubsup)
  - [`mfrac`](#mfrac)
  - [`msqrt, mroot`](#msqrt-mroot)
  - [`mover, munder, munderover`](#mover-munder-munderover)
  - [`mo`](#mo)
  - [`mspace`](#mspace)
  - [`mtable`](#mtable)
  - [`mmultiscripts`](#mmultiscripts)
  - [`menclose`](#menclose)
  - [`flac`](#flac)
  - [`font-size`](#font-size)
  - [`font-feature-settings`](#font-feature-settings)
  - [Color](#color)
  - [`alttext`](#alttext)
- [Gallery](#gallery)
  - [Fractions, radicals & continued fractions](#fractions-radicals--continued-fractions)
  - [Big operators with limits, integrals](#big-operators-with-limits-integrals)
  - [Stretchy operators & bold vectors](#stretchy-operators--bold-vectors)
  - [Tables, stretchy delimiters & cases](#tables-stretchy-delimiters--cases)
  - [Fractions, brackets, accents](#fractions-brackets-accents)
  - [Prescripts (`mmultiscripts`)](#prescripts-mmultiscripts)
- [Mixed fonts](#mixed-fonts)
- [License](#license)

## Usage

### MathJax / KaTeX replacement

Use formel to typeset equations in any website. Just add this script tag:

```
<script src="https://cdn.jsdelivr.net/npm/@manuel-rhdt/formel-wasm@0.4.0/formel-auto.min.js"></script>
```

This works by loading formel as WebAssembly, as well as an OpenType math font, and typesetting all equations
on the fly.

> [!NOTE]
> Unless you want rendering with a custom math font, MathJax or KaTeX probably remain the better default choice as they have less
> download size. The rendering quality of formel should be competitive, though.
>
> More information about this setup and how to choose math fonts can be found [in the formel-wasm docs](formel-wasm/npm/README.md#formel-as-a-replacement-for-mathjax).

### Rust

```sh
cargo add formel --features mathml_parser,svg
```

```rust
use formel::{host::MathFont, mathmlparser, shaper::Shaper, standalone::StyleOptions, svg_renderer};

let doc = mathmlparser::parse("<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>".as_bytes())?;
let font_bytes = std::fs::read("latinmodern-math.otf")?;
let font = Shaper::from_slice(&font_bytes, 0).expect("OpenType MATH font");
let upem = font.units_per_em() as f32;

let typeset = formel::layout(&doc, &font, StyleOptions {
    font_size: upem,
    ..Default::default()
});
let svg = svg_renderer::render_to_string(&doc, &typeset.layouts, &font, upem, Default::default());
```

See [docs.rs/formel](https://docs.rs/formel)
and [`examples/render_svg.rs`](examples/render_svg.rs).

### JavaScript

```sh
npm install @manuel-rhdt/formel-wasm
```

Load an OpenType MATH font (`.otf` or `.ttf`) once, then render LaTeX or MathML:

```js
import init, { MathRenderer } from "@manuel-rhdt/formel-wasm";
import { inlineHtml } from "@manuel-rhdt/formel-wasm/dom";

await init();
const font = await fetch("/fonts/latinmodern-math.otf").then((r) => r.arrayBuffer());
const renderer = new MathRenderer(new Uint8Array(font));

// false = inline math, true = display math
const eq = renderer.render_latex(String.raw`\frac{-b \pm \sqrt{b^2 - 4ac}}{2a}`, false);
document.querySelector("#formula").innerHTML = inlineHtml(eq, { size: "1em" });
```

Full JavaScript docs are in
[`formel-wasm/npm/README.md`](formel-wasm/npm/README.md).

## Supported features

### `mi`

Letters from the math alphanumeric blocks: bold, double-struck, script, fraktur, sans-serif, bold-italic.

`\mathbf{v},\quad \mathbb{R},\quad \mathcal{L},\quad \mathfrak{g},\quad \mathsf{A},\quad \boldsymbol{\alpha}`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-variants-dark.svg"><img alt="variants example" src="docs/img/feature-variants-light.svg" height="63"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=%5Cmathbf%7Bv%7D%2C%5Cquad+%5Cmathbb%7BR%7D%2C%5Cquad+%5Cmathcal%7BL%7D%2C%5Cquad+%5Cmathfrak%7Bg%7D%2C%5Cquad+%5Cmathsf%7BA%7D%2C%5Cquad+%5Cboldsymbol%7B%5Calpha%7D)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <mi>𝐯</mi>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mi>ℝ</mi>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mrow>
        <mspace></mspace>
        <mi>ℒ︀</mi>
      </mrow>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mi>𝔤</mi>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mi>𝖠</mi>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mi>𝜶</mi>
    </mrow>
    <annotation encoding="application/x-tex">\mathbf{v},\quad \mathbb{R},\quad \mathcal{L},\quad \mathfrak{g},\quad \mathsf{A},\quad \boldsymbol{\alpha}</annotation>
  </semantics>
</math>
```

</details>

---

### `msub, msup, msubsup`

Sub- and superscripts, also as side scripts on a large operator.

`x_i,\quad x^2,\quad x_i^2,\quad f'(x),\quad \int_a^b f(x)\,dx`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-scripts-dark.svg"><img alt="scripts example" src="docs/img/feature-scripts-light.svg" height="110"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=x_i%2C%5Cquad+x%5E2%2C%5Cquad+x_i%5E2%2C%5Cquad+f%27%28x%29%2C%5Cquad+%5Cint_a%5Eb+f%28x%29%5C%2Cdx)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <msub>
        <mi>x</mi>
        <mi>i</mi>
      </msub>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <msup>
        <mi>x</mi>
        <mn>2</mn>
      </msup>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <msubsup>
        <mi>x</mi>
        <mi>i</mi>
        <mn>2</mn>
      </msubsup>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <msup>
        <mi>f</mi>
        <mo>′</mo>
      </msup>
      <mo stretchy="false">(</mo>
      <mi>x</mi>
      <mo stretchy="false">)</mo>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <msubsup>
        <mo lspace="0">∫</mo>
        <mi>a</mi>
        <mi>b</mi>
      </msubsup>
      <mi>f</mi>
      <mo stretchy="false">(</mo>
      <mi>x</mi>
      <mo stretchy="false">)</mo>
      <mspace width="0.16666667em"></mspace>
      <mi>d</mi>
      <mspace></mspace>
      <mi>x</mi>
    </mrow>
    <annotation encoding="application/x-tex">x_i,\quad x^2,\quad x_i^2,\quad f'(x),\quad \int_a^b f(x)\,dx</annotation>
  </semantics>
</math>
```

</details>

---

### `mfrac`

Display and compact styles, binomials, nesting.

`\frac{a+b}{c+d},\quad \tfrac{1}{2},\quad \binom{n}{k},\quad \frac{1}{1+\frac{1}{1+\frac{1}{x}}}`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-fractions-dark.svg"><img alt="fractions example" src="docs/img/feature-fractions-light.svg" height="110"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=%5Cfrac%7Ba%2Bb%7D%7Bc%2Bd%7D%2C%5Cquad+%5Ctfrac%7B1%7D%7B2%7D%2C%5Cquad+%5Cbinom%7Bn%7D%7Bk%7D%2C%5Cquad+x+%3D+%5Cfrac%7B-b+%5Cpm+%5Csqrt%7Bb%5E2-4ac%7D%7D%7B2a%7D)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <mfrac>
        <mrow>
          <mi>a</mi>
          <mo>+</mo>
          <mi>b</mi>
        </mrow>
        <mrow>
          <mi>c</mi>
          <mo>+</mo>
          <mi>d</mi>
        </mrow>
      </mfrac>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mfrac displaystyle="false">
        <mn>1</mn>
        <mn>2</mn>
      </mfrac>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mrow>
        <mo>(</mo>
        <mfrac linethickness="0">
          <mi>n</mi>
          <mi>k</mi>
        </mfrac>
        <mo>)</mo>
      </mrow>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mfrac>
        <mn>1</mn>
        <mrow>
          <mn>1</mn>
          <mo>+</mo>
          <mfrac>
            <mn>1</mn>
            <mrow>
              <mn>1</mn>
              <mo lspace="0" rspace="0">+</mo>
              <mfrac>
                <mn>1</mn>
                <mi>x</mi>
              </mfrac>
            </mrow>
          </mfrac>
        </mrow>
      </mfrac>
    </mrow>
    <annotation encoding="application/x-tex">\frac{a+b}{c+d},\quad \tfrac{1}{2},\quad \binom{n}{k},\quad \frac{1}{1+\frac{1}{1+\frac{1}{x}}}</annotation>
  </semantics>
</math>
```

</details>

---

### `msqrt, mroot`

Square roots and indexed roots, stretched to their content.

`\sqrt{x},\quad \sqrt[3]{x^2+y^2},\quad \sqrt{1+\sqrt{1+\sqrt{1+\cdots}}}`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-radicals-dark.svg"><img alt="radicals example" src="docs/img/feature-radicals-light.svg" height="78"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=%5Csqrt%7Bx%7D%2C%5Cquad+%5Csqrt%5B3%5D%7Bx%5E2%2By%5E2%7D%2C%5Cquad+%5Csqrt%7B1%2B%5Csqrt%7B1%2B%5Csqrt%7B1%2B%5Ccdots%7D%7D%7D)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <msqrt>
        <mi>x</mi>
      </msqrt>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mroot>
        <mrow>
          <msup>
            <mi>x</mi>
            <mn>2</mn>
          </msup>
          <mo>+</mo>
          <msup>
            <mi>y</mi>
            <mn>2</mn>
          </msup>
        </mrow>
        <mn>3</mn>
      </mroot>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <msqrt>
        <mrow>
          <mn>1</mn>
          <mo>+</mo>
          <msqrt>
            <mrow>
              <mn>1</mn>
              <mo>+</mo>
              <msqrt>
                <mrow>
                  <mn>1</mn>
                  <mo>+</mo>
                  <mo lspace="0" rspace="0">⋯</mo>
                </mrow>
              </msqrt>
            </mrow>
          </msqrt>
        </mrow>
      </msqrt>
    </mrow>
    <annotation encoding="application/x-tex">\sqrt{x},\quad \sqrt[3]{x^2+y^2},\quad \sqrt{1+\sqrt{1+\sqrt{1+\cdots}}}</annotation>
  </semantics>
</math>
```

</details>

---

### `mover, munder, munderover`

Accents over and under a base, and limits over and under a large operator.

`\hat{x},\quad \bar{x},\quad \vec{v},\quad \widehat{ABC},\quad \overbrace{a+b}^{n},\quad \underbrace{a+b}_{m}`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-accents-dark.svg"><img alt="accents example" src="docs/img/feature-accents-light.svg" height="110"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=%5Chat%7Bx%7D%2C%5Cquad+%5Cbar%7Bx%7D%2C%5Cquad+%5Cvec%7Bv%7D%2C%5Cquad+%5Cwidehat%7BABC%7D%2C%5Cquad+%5Coverbrace%7Ba%2Bb%7D%5E%7Bn%7D%2C%5Cquad+%5Cunderbrace%7Ba%2Bb%7D_%7Bm%7D)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <mover accent="true">
        <mi>x</mi>
        <mo stretchy="false">ˆ</mo>
      </mover>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mover accent="true">
        <mi>x</mi>
        <mo stretchy="false">¯</mo>
      </mover>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mover accent="true">
        <mi>v</mi>
        <mo stretchy="false">⃗</mo>
      </mover>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mover accent="true">
        <mrow>
          <mi>A</mi>
          <mspace></mspace>
          <mi>B</mi>
          <mspace></mspace>
          <mi>C</mi>
        </mrow>
        <mo stretchy="true">̂</mo>
      </mover>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mover>
        <mover accent="true">
          <mrow>
            <mi>a</mi>
            <mo>+</mo>
            <mi>b</mi>
          </mrow>
          <mo>⏞</mo>
        </mover>
        <mi>n</mi>
      </mover>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <munder>
        <munder accentunder="true">
          <mrow>
            <mi>a</mi>
            <mo>+</mo>
            <mi>b</mi>
          </mrow>
          <mo>⏟</mo>
        </munder>
        <mi>m</mi>
      </munder>
    </mrow>
    <annotation encoding="application/x-tex">\hat{x},\quad \bar{x},\quad \vec{v},\quad \widehat{ABC},\quad \overbrace{a+b}^{n},\quad \underbrace{a+b}_{m}</annotation>
  </semantics>
</math>
```

</details>


Display-size operators with limits above and below.

`\prod_{k=1}^{n} k = n!,\quad \bigcup_{i\in I} A_i,\quad \sum_{i=1}^{n} a_i b_i`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-big-operators-dark.svg"><img alt="big-operators example" src="docs/img/feature-big-operators-light.svg" height="110"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=%5Cprod_%7Bk%3D1%7D%5E%7Bn%7D+k+%3D+n%21%2C%5Cquad+%5Cbigcup_%7Bi%5Cin+I%7D+A_i%2C%5Cquad+%5Csum_%7Bi%3D1%7D%5E%7Bn%7D+a_i+b_i)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <munderover>
        <mo lspace="0">∏</mo>
        <mrow>
          <mi>k</mi>
          <mo lspace="0" rspace="0">=</mo>
          <mn>1</mn>
        </mrow>
        <mi>n</mi>
      </munderover>
      <mi>k</mi>
      <mo>=</mo>
      <mi>n</mi>
      <mo form="postfix">!</mo>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <munder>
        <mo lspace="0">⋃</mo>
        <mrow>
          <mi>i</mi>
          <mo lspace="0" rspace="0">∈</mo>
          <mi>I</mi>
        </mrow>
      </munder>
      <msub>
        <mi>A</mi>
        <mi>i</mi>
      </msub>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <munderover>
        <mo lspace="0">∑</mo>
        <mrow>
          <mi>i</mi>
          <mo lspace="0" rspace="0">=</mo>
          <mn>1</mn>
        </mrow>
        <mi>n</mi>
      </munderover>
      <msub>
        <mi>a</mi>
        <mi>i</mi>
      </msub>
      <msub>
        <mi>b</mi>
        <mi>i</mi>
      </msub>
    </mrow>
    <annotation encoding="application/x-tex">\prod_{k=1}^{n} k = n!,\quad \bigcup_{i\in I} A_i,\quad \sum_{i=1}^{n} a_i b_i</annotation>
  </semantics>
</math>
```

</details>

Horizontal stretch: the shaft of an arrow grows to fit the label above it.

`\begin{array}{l} A \xrightarrow{n\to\infty} B,\quad C \xleftarrow{f} D\\ E \xleftrightarrow{g} F,\quad G \xRightarrow{h} H \end{array}`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-stretch-dark.svg"><img alt="four arrows stretched to fit their labels" src="docs/img/feature-stretch-light.svg" height="110"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=%5Cbegin%7Barray%7D%7Bl%7D+A+%5Cxrightarrow%7Bn%5Cto%5Cinfty%7D+B%2C%5Cquad+C+%5Cxleftarrow%7Bf%7D+D%5C%5C+E+%5Cxleftrightarrow%7Bg%7D+F%2C%5Cquad+G+%5CxRightarrow%7Bh%7D+H+%5Cend%7Barray%7D)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <mtable displaystyle="false" scriptlevel="0" columnalign="left">
        <mtr>
          <mtd style="text-align: left;justify-items: start;">
            <mi>A</mi>
            <mrow>
              <mspace width="0.2777778em"></mspace>
              <mover>
                <mo>→</mo>
                <mover>
                  <mrow>
                    <mspace width="0.4286em"></mspace>
                    <mrow>
                      <mi>n</mi>
                      <mo stretchy="false" lspace="0" rspace="0">→</mo>
                      <mi>∞</mi>
                    </mrow>
                    <mspace width="0.4286em"></mspace>
                  </mrow>
                  <mspace width="3.5em"></mspace>
                </mover>
              </mover>
              <mspace width="0.2777778em"></mspace>
            </mrow>
            <mi>B</mi>
            <mo>,</mo>
            <mspace width="1em"></mspace>
            <mi>C</mi>
            <mrow>
              <mspace width="0.2777778em"></mspace>
              <mover>
                <mo>←</mo>
                <mover>
                  <mrow>
                    <mspace width="0.4286em"></mspace>
                    <mi>f</mi>
                    <mspace width="0.4286em"></mspace>
                  </mrow>
                  <mspace width="3.5em"></mspace>
                </mover>
              </mover>
              <mspace width="0.2777778em"></mspace>
            </mrow>
            <mi>D</mi>
          </mtd>
        </mtr>
        <mtr>
          <mtd style="text-align: left;justify-items: start;">
            <mi>E</mi>
            <mrow>
              <mspace width="0.2777778em"></mspace>
              <mover>
                <mo>↔</mo>
                <mover>
                  <mrow>
                    <mspace width="0.4286em"></mspace>
                    <mi>g</mi>
                    <mspace width="0.4286em"></mspace>
                  </mrow>
                  <mspace width="3.5em"></mspace>
                </mover>
              </mover>
              <mspace width="0.2777778em"></mspace>
            </mrow>
            <mi>F</mi>
            <mo>,</mo>
            <mspace width="1em"></mspace>
            <mi>G</mi>
            <mrow>
              <mspace width="0.2777778em"></mspace>
              <mover>
                <mo>⇒</mo>
                <mover>
                  <mrow>
                    <mspace width="0.4286em"></mspace>
                    <mi>h</mi>
                    <mspace width="0.4286em"></mspace>
                  </mrow>
                  <mspace width="3.5em"></mspace>
                </mover>
              </mover>
              <mspace width="0.2777778em"></mspace>
            </mrow>
            <mi>H</mi>
          </mtd>
        </mtr>
      </mtable>
    </mrow>
    <annotation encoding="application/x-tex">\begin{array}{l} A \xrightarrow{n\to\infty} B,\quad C \xleftarrow{f} D\\ E \xleftrightarrow{g} F,\quad G \xRightarrow{h} H \end{array}</annotation>
  </semantics>
</math>
```

</details>

---

### `mo`

Fences grown from the font's variants and assemblies.

`\left(\frac{a}{b}\right),\quad \left[\frac{a}{b}\right],\quad \left\{\frac{a}{b}\right\},\quad \left\langle\frac{a}{b}\right\rangle,\quad \left|\frac{a}{b}\right|`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-delimiters-dark.svg"><img alt="delimiters example" src="docs/img/feature-delimiters-light.svg" height="86"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=%5Cleft%28%5Cfrac%7Ba%7D%7Bb%7D%5Cright%29%2C%5Cquad+%5Cleft%5B%5Cfrac%7Ba%7D%7Bb%7D%5Cright%5D%2C%5Cquad+%5Cleft%5C%7B%5Cfrac%7Ba%7D%7Bb%7D%5Cright%5C%7D%2C%5Cquad+%5Cleft%5Clangle%5Cfrac%7Ba%7D%7Bb%7D%5Cright%5Crangle%2C%5Cquad+%5Cleft%7C%5Cfrac%7Ba%7D%7Bb%7D%5Cright%7C)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <mrow>
        <mo>(</mo>
        <mfrac>
          <mi>a</mi>
          <mi>b</mi>
        </mfrac>
        <mo rspace="0.1667em">)</mo>
      </mrow>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mrow>
        <mo>[</mo>
        <mfrac>
          <mi>a</mi>
          <mi>b</mi>
        </mfrac>
        <mo rspace="0.1667em">]</mo>
      </mrow>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mrow>
        <mo>{</mo>
        <mfrac>
          <mi>a</mi>
          <mi>b</mi>
        </mfrac>
        <mo rspace="0.1667em">}</mo>
      </mrow>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mrow>
        <mo>⟨</mo>
        <mfrac>
          <mi>a</mi>
          <mi>b</mi>
        </mfrac>
        <mo rspace="0.1667em">⟩</mo>
      </mrow>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mrow>
        <mo>|</mo>
        <mfrac>
          <mi>a</mi>
          <mi>b</mi>
        </mfrac>
        <mo>|</mo>
      </mrow>
    </mrow>
    <annotation encoding="application/x-tex">\left(\frac{a}{b}\right),\quad \left[\frac{a}{b}\right],\quad \left\{\frac{a}{b}\right\},\quad \left\langle\frac{a}{b}\right\rangle,\quad \left|\frac{a}{b}\right|</annotation>
  </semantics>
</math>
```

</details>

---

### `mspace`

Explicit spaces: thin, medium, thick, quad and double quad.

`\begin{array}{l} a\,b,\quad a\:b,\quad a\;b\\ a\quad b,\quad a\qquad b \end{array}`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-mspace-dark.svg"><img alt="mspace example" src="docs/img/feature-mspace-light.svg" height="110"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=%5Cbegin%7Barray%7D%7Bl%7D+a%5C%2Cb%2C%5Cquad+a%5C%3Ab%2C%5Cquad+a%5C%3Bb%5C%5C+a%5Cquad+b%2C%5Cquad+a%5Cqquad+b+%5Cend%7Barray%7D)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <mtable displaystyle="false" scriptlevel="0" columnalign="left">
        <mtr>
          <mtd style="text-align: left;justify-items: start;">
            <mi>a</mi>
            <mspace width="0.16666667em"></mspace>
            <mi>b</mi>
            <mo>,</mo>
            <mspace width="1em"></mspace>
            <mi>a</mi>
            <mspace width="0.22222222em"></mspace>
            <mi>b</mi>
            <mo>,</mo>
            <mspace width="1em"></mspace>
            <mi>a</mi>
            <mspace width="0.2777778em"></mspace>
            <mi>b</mi>
          </mtd>
        </mtr>
        <mtr>
          <mtd style="text-align: left;justify-items: start;">
            <mi>a</mi>
            <mspace width="1em"></mspace>
            <mi>b</mi>
            <mo>,</mo>
            <mspace width="1em"></mspace>
            <mi>a</mi>
            <mspace width="2em"></mspace>
            <mi>b</mi>
          </mtd>
        </mtr>
      </mtable>
    </mrow>
    <annotation encoding="application/x-tex">\begin{array}{l} a\,b,\quad a\:b,\quad a\;b\\ a\quad b,\quad a\qquad b \end{array}</annotation>
  </semantics>
</math>
```

</details>

---

### `mtable`

Matrices and cases, with aligned columns.

`A=\begin{pmatrix} a_{11} & a_{12} \\ a_{21} & a_{22} \end{pmatrix},\quad \begin{cases} x=1 \\ y=2 \end{cases}`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-tables-dark.svg"><img alt="tables example" src="docs/img/feature-tables-light.svg" height="110"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=A%3D%5Cbegin%7Bpmatrix%7D+a_%7B11%7D+%26+a_%7B12%7D+%5C%5C+a_%7B21%7D+%26+a_%7B22%7D+%5Cend%7Bpmatrix%7D%2C%5Cquad+%5Cbegin%7Bcases%7D+x%3D1+%5C%5C+y%3D2+%5Cend%7Bcases%7D)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <mi>A</mi>
      <mo>=</mo>
      <mrow>
        <mo>(</mo>
        <mtable displaystyle="false" scriptlevel="0">
          <mtr>
            <mtd>
              <msub>
                <mi>a</mi>
                <mn>11</mn>
              </msub>
            </mtd>
            <mtd>
              <msub>
                <mi>a</mi>
                <mn>12</mn>
              </msub>
            </mtd>
          </mtr>
          <mtr>
            <mtd>
              <msub>
                <mi>a</mi>
                <mn>21</mn>
              </msub>
            </mtd>
            <mtd>
              <msub>
                <mi>a</mi>
                <mn>22</mn>
              </msub>
            </mtd>
          </mtr>
        </mtable>
        <mo rspace="0.1667em">)</mo>
      </mrow>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mrow>
        <mo>{</mo>
        <mtable displaystyle="false" scriptlevel="0">
          <mtr>
            <mtd style="text-align: left;justify-items: start;padding-right: 0;">
              <mi>x</mi>
              <mo>=</mo>
              <mn>1</mn>
            </mtd>
          </mtr>
          <mtr>
            <mtd style="text-align: left;justify-items: start;padding-right: 0;">
              <mi>y</mi>
              <mo>=</mo>
              <mn>2</mn>
            </mtd>
          </mtr>
        </mtable>
        <mo>⁣</mo>
      </mrow>
    </mrow>
    <annotation encoding="application/x-tex">A=\begin{pmatrix} a_{11} &amp; a_{12} \\ a_{21} &amp; a_{22} \end{pmatrix},\quad \begin{cases} x=1 \\ y=2 \end{cases}</annotation>
  </semantics>
</math>
```

</details>


An augmented matrix from a Gaussian elimination, with the pivots boxed. `columnlines="none none solid"` draws the rule before the right-hand side and no other.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-table-lines-dark.svg"><img alt="an augmented matrix in row echelon form with boxed pivots" src="docs/img/feature-table-lines-light.svg" height="110"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=mathml&s=%3Cmath+display%3D%22block%22%3E%3Cmrow%3E%3Cmo%3E%28%3C%2Fmo%3E%3Cmtable+columnlines%3D%22none+none+solid%22%3E%3Cmtr%3E%3Cmtd%3E%3Cmenclose+notation%3D%22box%22%3E%3Cmn%3E1%3C%2Fmn%3E%3C%2Fmenclose%3E%3C%2Fmtd%3E%3Cmtd%3E%3Cmn%3E2%3C%2Fmn%3E%3C%2Fmtd%3E%3Cmtd%3E%3Cmn%3E3%3C%2Fmn%3E%3C%2Fmtd%3E%3Cmtd%3E%3Cmn%3E4%3C%2Fmn%3E%3C%2Fmtd%3E%3C%2Fmtr%3E%3Cmtr%3E%3Cmtd%3E%3Cmn%3E0%3C%2Fmn%3E%3C%2Fmtd%3E%3Cmtd%3E%3Cmenclose+notation%3D%22box%22%3E%3Cmn%3E1%3C%2Fmn%3E%3C%2Fmenclose%3E%3C%2Fmtd%3E%3Cmtd%3E%3Cmn%3E5%3C%2Fmn%3E%3C%2Fmtd%3E%3Cmtd%3E%3Cmn%3E6%3C%2Fmn%3E%3C%2Fmtd%3E%3C%2Fmtr%3E%3Cmtr%3E%3Cmtd%3E%3Cmn%3E0%3C%2Fmn%3E%3C%2Fmtd%3E%3Cmtd%3E%3Cmn%3E0%3C%2Fmn%3E%3C%2Fmtd%3E%3Cmtd%3E%3Cmenclose+notation%3D%22box%22%3E%3Cmn%3E1%3C%2Fmn%3E%3C%2Fmenclose%3E%3C%2Fmtd%3E%3Cmtd%3E%3Cmn%3E7%3C%2Fmn%3E%3C%2Fmtd%3E%3C%2Fmtr%3E%3C%2Fmtable%3E%3Cmo%3E%29%3C%2Fmo%3E%3C%2Fmrow%3E%3C%2Fmath%3E)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <mrow>
    <mo>(</mo>
    <mtable columnlines="none none solid">
      <mtr>
        <mtd><menclose notation="box"><mn>1</mn></menclose></mtd>
        <mtd><mn>2</mn></mtd>
        <mtd><mn>3</mn></mtd>
        <mtd><mn>4</mn></mtd>
      </mtr>
      <mtr>
        <mtd><mn>0</mn></mtd>
        <mtd><menclose notation="box"><mn>1</mn></menclose></mtd>
        <mtd><mn>5</mn></mtd>
        <mtd><mn>6</mn></mtd>
      </mtr>
      <mtr>
        <mtd><mn>0</mn></mtd>
        <mtd><mn>0</mn></mtd>
        <mtd><menclose notation="box"><mn>1</mn></menclose></mtd>
        <mtd><mn>7</mn></mtd>
      </mtr>
    </mtable>
    <mo>)</mo>
  </mrow>
</math>
```

</details>

---

### `mmultiscripts`

Scripts on all four corners of a base.

`\prescript{14}{6}{\mathrm{C}},\quad \prescript{\rho\sigma}{\mu\nu}{F},\quad \sideset{_a^b}{_c^d}\sum`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-prescripts-dark.svg"><img alt="prescripts example" src="docs/img/feature-prescripts-light.svg" height="110"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=%5Cprescript%7B14%7D%7B6%7D%7B%5Cmathrm%7BC%7D%7D%2C%5Cquad+%5Cprescript%7B%5Crho%5Csigma%7D%7B%5Cmu%5Cnu%7D%7BF%7D%2C%5Cquad+%5Csideset%7B_a%5Eb%7D%7B_c%5Ed%7D%5Csum)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <mmultiscripts>
        <mrow>
          <mspace></mspace>
          <mi mathvariant="normal">C</mi>
        </mrow>
        <mprescripts></mprescripts>
        <mn>6</mn>
        <mn>14</mn>
      </mmultiscripts>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mmultiscripts>
        <mi>F</mi>
        <mprescripts></mprescripts>
        <mrow>
          <mi>μ</mi>
          <mspace></mspace>
          <mi>ν</mi>
        </mrow>
        <mrow>
          <mi>ρ</mi>
          <mspace></mspace>
          <mi>σ</mi>
        </mrow>
      </mmultiscripts>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <mmultiscripts>
        <mo movablelimits="false" lspace="0" rspace="0">∑</mo>
        <mi>c</mi>
        <mi>d</mi>
        <mprescripts></mprescripts>
        <mi>a</mi>
        <mi>b</mi>
      </mmultiscripts>
    </mrow>
    <annotation encoding="application/x-tex">\prescript{14}{6}{\mathrm{C}},\quad \prescript{\rho\sigma}{\mu\nu}{F},\quad \sideset{_a^b}{_c^d}\sum</annotation>
  </semantics>
</math>
```

</details>

---

### `menclose`

Boxes and strikes.

`\boxed{E=mc^2},\quad \cancel{x+y},\quad \xcancel{z}`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-menclose-dark.svg"><img alt="menclose example" src="docs/img/feature-menclose-light.svg" height="98"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=%5Cboxed%7BE%3Dmc%5E2%7D%2C%5Cquad+%5Ccancel%7Bx%2By%7D%2C%5Cquad+%5Cxcancel%7Bz%7D)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <menclose notation="box">
        <mrow>
          <mi>E</mi>
          <mo>=</mo>
          <mi>m</mi>
          <msup>
            <mi>c</mi>
            <mn>2</mn>
          </msup>
        </mrow>
      </menclose>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <menclose notation="updiagonalstrike">
        <mrow>
          <mi>x</mi>
          <mo>+</mo>
          <mi>y</mi>
        </mrow>
        <mrow class="menclose-updiagonalstrike"></mrow>
      </menclose>
      <mo>,</mo>
      <mspace width="1em"></mspace>
      <menclose notation="updiagonalstrike downdiagonalstrike">
        <mi>z</mi>
        <mrow class="menclose-updiagonalstrike"></mrow>
        <mrow class="menclose-downdiagonalstrike"></mrow>
      </menclose>
    </mrow>
    <annotation encoding="application/x-tex">\boxed{E=mc^2},\quad \cancel{x+y},\quad \xcancel{z}</annotation>
  </semantics>
</math>
```

</details>

### `flac`

Flattened accent forms over a tall base: the same seven accents sit flatter on `f` than on `x`.
These are the accents Cambria Math ships a flattened form for; New Computer Modern Math has none,
so this example is set in Cambria Math.

`\begin{array}{l} \hat{x},\;\tilde{x},\;\check{x},\;\breve{x},\;\acute{x},\;\grave{x},\;\mathring{x}\\ \hat{f},\;\tilde{f},\;\check{f},\;\breve{f},\;\acute{f},\;\grave{f},\;\mathring{f} \end{array}`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-flat-accents-dark.svg"><img alt="seven accents over x and over f, flattened over the tall f" src="docs/img/feature-flat-accents-light.svg" height="110"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=%5Cbegin%7Barray%7D%7Bl%7D+%5Chat%7Bx%7D%2C%5C%3B%5Ctilde%7Bx%7D%2C%5C%3B%5Ccheck%7Bx%7D%2C%5C%3B%5Cbreve%7Bx%7D%2C%5C%3B%5Cacute%7Bx%7D%2C%5C%3B%5Cgrave%7Bx%7D%2C%5C%3B%5Cmathring%7Bx%7D%5C%5C+%5Chat%7Bf%7D%2C%5C%3B%5Ctilde%7Bf%7D%2C%5C%3B%5Ccheck%7Bf%7D%2C%5C%3B%5Cbreve%7Bf%7D%2C%5C%3B%5Cacute%7Bf%7D%2C%5C%3B%5Cgrave%7Bf%7D%2C%5C%3B%5Cmathring%7Bf%7D+%5Cend%7Barray%7D&f=stixtwo-math.otf)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <mtable displaystyle="false" scriptlevel="0" columnalign="left">
        <mtr>
          <mtd style="text-align: left;justify-items: start;">
            <mover accent="true">
              <mi>x</mi>
              <mo stretchy="false">ˆ</mo>
            </mover>
            <mo>,</mo>
            <mspace width="0.2777778em"></mspace>
            <mover accent="true">
              <mi>x</mi>
              <mo stretchy="false">˜</mo>
            </mover>
            <mo>,</mo>
            <mspace width="0.2777778em"></mspace>
            <mover accent="true">
              <mi>x</mi>
              <mo stretchy="false">ˇ</mo>
            </mover>
            <mo>,</mo>
            <mspace width="0.2777778em"></mspace>
            <mover accent="true">
              <mi>x</mi>
              <mo>˘</mo>
            </mover>
            <mo>,</mo>
            <mspace width="0.2777778em"></mspace>
            <mover accent="true">
              <mi>x</mi>
              <mo>´</mo>
            </mover>
            <mo>,</mo>
            <mspace width="0.2777778em"></mspace>
            <mover accent="true">
              <mi>x</mi>
              <mo>`</mo>
            </mover>
            <mo>,</mo>
            <mspace width="0.2777778em"></mspace>
            <mover accent="true">
              <mi>x</mi>
              <mo>˚</mo>
            </mover>
          </mtd>
        </mtr>
        <mtr>
          <mtd style="text-align: left;justify-items: start;">
            <mover accent="true">
              <mi>f</mi>
              <mo stretchy="false">ˆ</mo>
            </mover>
            <mo>,</mo>
            <mspace width="0.2777778em"></mspace>
            <mover accent="true">
              <mi>f</mi>
              <mo stretchy="false">˜</mo>
            </mover>
            <mo>,</mo>
            <mspace width="0.2777778em"></mspace>
            <mover accent="true">
              <mi>f</mi>
              <mo stretchy="false">ˇ</mo>
            </mover>
            <mo>,</mo>
            <mspace width="0.2777778em"></mspace>
            <mover accent="true">
              <mi>f</mi>
              <mo>˘</mo>
            </mover>
            <mo>,</mo>
            <mspace width="0.2777778em"></mspace>
            <mover accent="true">
              <mi>f</mi>
              <mo>´</mo>
            </mover>
            <mo>,</mo>
            <mspace width="0.2777778em"></mspace>
            <mover accent="true">
              <mi>f</mi>
              <mo>`</mo>
            </mover>
            <mo>,</mo>
            <mspace width="0.2777778em"></mspace>
            <mover accent="true">
              <mi>f</mi>
              <mo>˚</mo>
            </mover>
          </mtd>
        </mtr>
      </mtable>
    </mrow>
    <annotation encoding="application/x-tex">\begin{array}{l} \hat{x},\;\tilde{x},\;\check{x},\;\breve{x},\;\acute{x},\;\grave{x},\;\mathring{x}\\ \hat{f},\;\tilde{f},\;\check{f},\;\breve{f},\;\acute{f},\;\grave{f},\;\mathring{f} \end{array}</annotation>
  </semantics>
</math>
```

</details>

---

### `font-size`

Standalone MathML supports inline font sizes such as
`<mtext style="font-size: 120%">large</mtext>`. Percentages and `em` are relative
to the parent’s computed font size. An explicit size overrides `mathsize` and
automatic script scaling on that element. Absolute lengths such as `px` and
`pt` use the caller’s layout units.

### `font-feature-settings`

OpenType features switch on with the CSS `font-feature-settings` property. With New Computer
Modern Math, `ss03` selects its own double-struck letters instead of the AMS-style ones,
which are based on Times and look mismatched next to the rest of the font.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-stylistic-sets-dark.svg"><img alt="stylistic-sets example" src="docs/img/feature-stylistic-sets-light.svg" height="101"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=mathml&s=%3Cmath+display%3D%22block%22%3E%3Cmtable+columnalign%3D%22left%22%3E%3Cmtr%3E%3Cmtd%3E%3Cmtext%3Edefault%3C%2Fmtext%3E%3C%2Fmtd%3E%3Cmtd%3E%3Cmrow%3E%3Cmi%3E%26%23x2115%3B%3C%2Fmi%3E%3Cmo%3E%26subset%3B%3C%2Fmo%3E%3Cmi%3E%26%23x2124%3B%3C%2Fmi%3E%3Cmo%3E%26subset%3B%3C%2Fmo%3E%3Cmi%3E%26%23x211A%3B%3C%2Fmi%3E%3Cmo%3E%26subset%3B%3C%2Fmo%3E%3Cmi%3E%26%23x211D%3B%3C%2Fmi%3E%3Cmo%3E%26subset%3B%3C%2Fmo%3E%3Cmi%3E%26%23x2102%3B%3C%2Fmi%3E%3Cmo%3E%2C%3C%2Fmo%3E%3Cmspace+width%3D%221em%22%2F%3E%3Cmi%3E%26%23x1D538%3B%3C%2Fmi%3E%3Cmo%3E%26times%3B%3C%2Fmo%3E%3Cmi%3E%26%23x1D539%3B%3C%2Fmi%3E%3C%2Fmrow%3E%3C%2Fmtd%3E%3C%2Fmtr%3E%3Cmtr%3E%3Cmtd%3E%3Cmtext%3Ess03%3C%2Fmtext%3E%3C%2Fmtd%3E%3Cmtd%3E%3Cmrow+style%3D%22font-feature-settings%3A+%27ss03%27%22%3E%3Cmi%3E%26%23x2115%3B%3C%2Fmi%3E%3Cmo%3E%26subset%3B%3C%2Fmo%3E%3Cmi%3E%26%23x2124%3B%3C%2Fmi%3E%3Cmo%3E%26subset%3B%3C%2Fmo%3E%3Cmi%3E%26%23x211A%3B%3C%2Fmi%3E%3Cmo%3E%26subset%3B%3C%2Fmo%3E%3Cmi%3E%26%23x211D%3B%3C%2Fmi%3E%3Cmo%3E%26subset%3B%3C%2Fmo%3E%3Cmi%3E%26%23x2102%3B%3C%2Fmi%3E%3Cmo%3E%2C%3C%2Fmo%3E%3Cmspace+width%3D%221em%22%2F%3E%3Cmi%3E%26%23x1D538%3B%3C%2Fmi%3E%3Cmo%3E%26times%3B%3C%2Fmo%3E%3Cmi%3E%26%23x1D539%3B%3C%2Fmi%3E%3C%2Fmrow%3E%3C%2Fmtd%3E%3C%2Fmtr%3E%3C%2Fmtable%3E%3C%2Fmath%3E)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <mtable columnalign="left">
    <mtr>
      <mtd><mtext>default</mtext></mtd>
      <mtd><mrow><mi>&#x2115;</mi><mo>&subset;</mo><mi>&#x2124;</mi><mo>&subset;</mo><mi>&#x211A;</mi><mo>&subset;</mo><mi>&#x211D;</mi><mo>&subset;</mo><mi>&#x2102;</mi><mo>,</mo><mspace width="1em"/><mi>&#x1D538;</mi><mo>&times;</mo><mi>&#x1D539;</mi></mrow></mtd>
    </mtr>
    <mtr>
      <mtd><mtext>ss03</mtext></mtd>
      <mtd><mrow style="font-feature-settings: 'ss03'"><mi>&#x2115;</mi><mo>&subset;</mo><mi>&#x2124;</mi><mo>&subset;</mo><mi>&#x211A;</mi><mo>&subset;</mo><mi>&#x211D;</mi><mo>&subset;</mo><mi>&#x2102;</mi><mo>,</mo><mspace width="1em"/><mi>&#x1D538;</mi><mo>&times;</mo><mi>&#x1D539;</mi></mrow></mtd>
    </mtr>
  </mtable>
</math>
```

</details>

The property is inherited, so it can be set on `<math>`, on `<mstyle>` or on a single token, and
`normal` resets it. From Rust, set `StyleOptions::font_features` for the whole formula, or
`MathComputedStyle::font_features` per node when you implement `MathTree` yourself. In JavaScript,
call `renderer.set_font_features("'ss03'")`.

---

### Color

`x = \frac{-\textcolor{CornflowerBlue}{b} \pm \sqrt{\textcolor{CornflowerBlue}{b}^2 - 4\textcolor{RedOrange}{a}\textcolor{ForestGreen}{c}}}{2\textcolor{RedOrange}{a}}`

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-color-dark.svg"><img alt="the quadratic formula with a, b and c each in its own colour" src="docs/img/feature-color-light.svg" height="98"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=x+%3D+%5Cfrac%7B-%5Ctextcolor%7BCornflowerBlue%7D%7Bb%7D+%5Cpm+%5Csqrt%7B%5Ctextcolor%7BCornflowerBlue%7D%7Bb%7D%5E2+-+4%5Ctextcolor%7BRedOrange%7D%7Ba%7D%5Ctextcolor%7BForestGreen%7D%7Bc%7D%7D%7D%7B2%5Ctextcolor%7BRedOrange%7D%7Ba%7D%7D)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <mi>x</mi>
      <mo>=</mo>
      <mfrac>
        <mrow>
          <mo lspace="0" rspace="0">−</mo>
          <mrow style="color:#48BBE8;">
            <mi>b</mi>
          </mrow>
          <mo>±</mo>
          <msqrt>
            <mrow>
              <msup>
                <mrow style="color:#48BBE8;">
                  <mi>b</mi>
                </mrow>
                <mn>2</mn>
              </msup>
              <mo>−</mo>
              <mn>4</mn>
              <mrow style="color:#FF5C31;">
                <mi>a</mi>
              </mrow>
              <mrow style="color:#129F57;">
                <mi>c</mi>
              </mrow>
            </mrow>
          </msqrt>
        </mrow>
        <mrow>
          <mn>2</mn>
          <mrow style="color:#FF5C31;">
            <mi>a</mi>
          </mrow>
        </mrow>
      </mfrac>
    </mrow>
    <annotation encoding="application/x-tex">x = \frac{-\textcolor{CornflowerBlue}{b} \pm \sqrt{\textcolor{CornflowerBlue}{b}^2 - 4\textcolor{RedOrange}{a}\textcolor{ForestGreen}{c}}}{2\textcolor{RedOrange}{a}}</annotation>
  </semantics>
</math>
```

</details>

—-

### `alttext`

Support for automatic generation of English `alt` text for equations. The equation below gets the alt
text
`e to the power i pi, end exponent plus 1 equals 0`.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/feature-alttext-dark.svg"><img alt="Euler's identity" src="docs/img/feature-alttext-light.svg" height="60"></picture>

[Open in the playground →](https://manuel-rhdt.github.io/formel/#m=latex&s=e%5E%7Bi%5Cpi%7D+%2B+1+%3D+0)

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <semantics>
    <mrow>
      <msup>
        <mi>e</mi>
        <mrow>
          <mi>i</mi>
          <mspace/>
          <mi>π</mi>
        </mrow>
      </msup>
      <mo>+</mo>
      <mn>1</mn>
      <mo>=</mo>
      <mn>0</mn>
    </mrow>
    <annotation encoding="application/x-tex">e^{i\pi} + 1 = 0</annotation>
  </semantics>
</math>
```

</details>

## Gallery

Any math font that is compatible with LuaTeX or XeTeX (or MS Word) can be used with *formel*.

### Fractions, radicals & continued fractions

<table>
<tr><td width="150"><sub>New Computer Modern Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/quadratic-newcm-dark.svg"><img alt="quadratic in New Computer Modern Math" src="docs/img/quadratic-newcm-light.svg" height="102"></picture></td></tr>
<tr><td width="150"><sub>STIX Two Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/quadratic-stix-dark.svg"><img alt="quadratic in STIX Two Math" src="docs/img/quadratic-stix-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Termes Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/quadratic-termes-dark.svg"><img alt="quadratic in TeX Gyre Termes Math" src="docs/img/quadratic-termes-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Pagella Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/quadratic-pagella-dark.svg"><img alt="quadratic in TeX Gyre Pagella Math" src="docs/img/quadratic-pagella-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>Asana Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/quadratic-asana-dark.svg"><img alt="quadratic in Asana Math" src="docs/img/quadratic-asana-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Schola Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/quadratic-schola-dark.svg"><img alt="quadratic in TeX Gyre Schola Math" src="docs/img/quadratic-schola-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Bonum Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/quadratic-bonum-dark.svg"><img alt="quadratic in TeX Gyre Bonum Math" src="docs/img/quadratic-bonum-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>Cambria Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/quadratic-cambria-dark.svg"><img alt="quadratic in Cambria Math" src="docs/img/quadratic-cambria-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre DejaVu Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/quadratic-dejavu-dark.svg"><img alt="quadratic in TeX Gyre DejaVu Math" src="docs/img/quadratic-dejavu-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>Noto Sans Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/quadratic-noto-dark.svg"><img alt="quadratic in Noto Sans Math" src="docs/img/quadratic-noto-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>Fira Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/quadratic-fira-dark.svg"><img alt="quadratic in Fira Math" src="docs/img/quadratic-fira-light.svg" height="110"></picture></td></tr>
</table>

For comparison, the same formula as LaTeX, rendered live by GitHub (MathJax) in your browser:

$$
x = \frac{-b \pm \sqrt{b^2-4ac}}{2a}, \qquad \varphi = 1 + \cfrac{1}{1 + \cfrac{1}{1 + \cfrac{1}{1 + \dots}}}
$$

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <mi>x</mi><mo>=</mo>
  <mfrac>
    <mrow><mo>&minus;</mo><mi>b</mi><mo>&pm;</mo>
      <msqrt><msup><mi>b</mi><mn>2</mn></msup><mo>&minus;</mo><mn>4</mn><mi>a</mi><mi>c</mi></msqrt>
    </mrow>
    <mrow><mn>2</mn><mi>a</mi></mrow>
  </mfrac>
  <mo>,</mo><mspace width="1em"/>
  <mi>&phi;</mi><mo>=</mo>
  <mn>1</mn><mo>+</mo>
  <mfrac><mn>1</mn><mrow><mn>1</mn><mo>+</mo><mfrac><mn>1</mn><mrow><mn>1</mn><mo>+</mo><mfrac><mn>1</mn><mrow><mn>1</mn><mo>+</mo><mo>&hellip;</mo></mrow></mfrac></mrow></mfrac></mrow></mfrac>
</math>
```

</details>

### Big operators with limits, integrals

Display-style `∑` is enlarged and gets under/over limits, while `∫` takes its limits as scripts and is italic-corrected.

<table>
<tr><td width="150"><sub>New Computer Modern Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/basel-newcm-dark.svg"><img alt="basel in New Computer Modern Math" src="docs/img/basel-newcm-light.svg" height="103"></picture></td></tr>
<tr><td width="150"><sub>STIX Two Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/basel-stix-dark.svg"><img alt="basel in STIX Two Math" src="docs/img/basel-stix-light.svg" height="108"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Termes Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/basel-termes-dark.svg"><img alt="basel in TeX Gyre Termes Math" src="docs/img/basel-termes-light.svg" height="106"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Pagella Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/basel-pagella-dark.svg"><img alt="basel in TeX Gyre Pagella Math" src="docs/img/basel-pagella-light.svg" height="101"></picture></td></tr>
<tr><td width="150"><sub>Asana Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/basel-asana-dark.svg"><img alt="basel in Asana Math" src="docs/img/basel-asana-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Schola Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/basel-schola-dark.svg"><img alt="basel in TeX Gyre Schola Math" src="docs/img/basel-schola-light.svg" height="104"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Bonum Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/basel-bonum-dark.svg"><img alt="basel in TeX Gyre Bonum Math" src="docs/img/basel-bonum-light.svg" height="93"></picture></td></tr>
<tr><td width="150"><sub>Cambria Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/basel-cambria-dark.svg"><img alt="basel in Cambria Math" src="docs/img/basel-cambria-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre DejaVu Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/basel-dejavu-dark.svg"><img alt="basel in TeX Gyre DejaVu Math" src="docs/img/basel-dejavu-light.svg" height="97"></picture></td></tr>
<tr><td width="150"><sub>Noto Sans Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/basel-noto-dark.svg"><img alt="basel in Noto Sans Math" src="docs/img/basel-noto-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>Fira Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/basel-fira-dark.svg"><img alt="basel in Fira Math" src="docs/img/basel-fira-light.svg" height="110"></picture></td></tr>
</table>

For comparison, the same formula as LaTeX, rendered live by GitHub (MathJax) in your browser:

$$
\sum_{n=1}^{\infty} \frac{1}{n^2} = \frac{\pi^2}{6}, \qquad \int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi}
$$

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <munderover><mo>&Sum;</mo><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow><mi>&infin;</mi></munderover>
  <mfrac><mn>1</mn><msup><mi>n</mi><mn>2</mn></msup></mfrac>
  <mo>=</mo>
  <mfrac><msup><mi>&pi;</mi><mn>2</mn></msup><mn>6</mn></mfrac>
  <mo>,</mo><mspace width="1em"/>
  <msubsup><mo>&int;</mo><mrow><mo>&minus;</mo><mi>&infin;</mi></mrow><mi>&infin;</mi></msubsup>
  <msup><mi>e</mi><mrow><mo>&minus;</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></msup>
  <mi>d</mi><mi>x</mi>
  <mo>=</mo>
  <msqrt><mi>&pi;</mi></msqrt>
</math>
```

</details>

### Stretchy operators & bold vectors

Contour and surface integrals with the correct glyph variants, plus bold math alphanumerics.

<table>
<tr><td width="150"><sub>New Computer Modern Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/stokes-newcm-dark.svg"><img alt="stokes in New Computer Modern Math" src="docs/img/stokes-newcm-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>STIX Two Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/stokes-stix-dark.svg"><img alt="stokes in STIX Two Math" src="docs/img/stokes-stix-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Termes Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/stokes-termes-dark.svg"><img alt="stokes in TeX Gyre Termes Math" src="docs/img/stokes-termes-light.svg" height="82"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Pagella Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/stokes-pagella-dark.svg"><img alt="stokes in TeX Gyre Pagella Math" src="docs/img/stokes-pagella-light.svg" height="97"></picture></td></tr>
<tr><td width="150"><sub>Asana Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/stokes-asana-dark.svg"><img alt="stokes in Asana Math" src="docs/img/stokes-asana-light.svg" height="86"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Schola Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/stokes-schola-dark.svg"><img alt="stokes in TeX Gyre Schola Math" src="docs/img/stokes-schola-light.svg" height="75"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Bonum Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/stokes-bonum-dark.svg"><img alt="stokes in TeX Gyre Bonum Math" src="docs/img/stokes-bonum-light.svg" height="75"></picture></td></tr>
<tr><td width="150"><sub>Cambria Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/stokes-cambria-dark.svg"><img alt="stokes in Cambria Math" src="docs/img/stokes-cambria-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>Noto Sans Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/stokes-noto-dark.svg"><img alt="stokes in Noto Sans Math" src="docs/img/stokes-noto-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>Fira Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/stokes-fira-dark.svg"><img alt="stokes in Fira Math" src="docs/img/stokes-fira-light.svg" height="110"></picture></td></tr>
</table>

For comparison, the same formula as LaTeX, rendered live by GitHub (MathJax) in your browser:

$$
\oint_{\partial S} \mathbf{F}\cdot d\mathbf{s} = \iint_S \nabla\times\mathbf{F}\cdot d\mathbf{s}
$$

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <msub><mo>&conint;</mo><mrow><mi>&part;</mi><mi>S</mi></mrow></msub>
  <mi mathvariant="bold">F</mi><mo>&sdot;</mo><mrow><mi>d</mi><mi mathvariant="bold">s</mi></mrow>
  <mo>=</mo>
  <msub><mo>&Int;</mo><mi>S</mi></msub>
  <mo>&Del;</mo><mo>&times;</mo><mi mathvariant="bold">F</mi><mo>&sdot;</mo><mrow><mi>d</mi><mi mathvariant="bold">s</mi></mrow>
</math>
```

</details>

### Tables, stretchy delimiters & cases

`mtable` layout with ellipsis glyphs; parentheses and braces stretch to the height of the content via glyph variants and assemblies.

<table>
<tr><td width="150"><sub>New Computer Modern Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/matrix-newcm-dark.svg"><img alt="matrix in New Computer Modern Math" src="docs/img/matrix-newcm-light.svg" height="105"></picture></td></tr>
<tr><td width="150"><sub>STIX Two Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/matrix-stix-dark.svg"><img alt="matrix in STIX Two Math" src="docs/img/matrix-stix-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Termes Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/matrix-termes-dark.svg"><img alt="matrix in TeX Gyre Termes Math" src="docs/img/matrix-termes-light.svg" height="95"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Pagella Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/matrix-pagella-dark.svg"><img alt="matrix in TeX Gyre Pagella Math" src="docs/img/matrix-pagella-light.svg" height="95"></picture></td></tr>
<tr><td width="150"><sub>Asana Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/matrix-asana-dark.svg"><img alt="matrix in Asana Math" src="docs/img/matrix-asana-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Schola Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/matrix-schola-dark.svg"><img alt="matrix in TeX Gyre Schola Math" src="docs/img/matrix-schola-light.svg" height="108"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Bonum Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/matrix-bonum-dark.svg"><img alt="matrix in TeX Gyre Bonum Math" src="docs/img/matrix-bonum-light.svg" height="87"></picture></td></tr>
<tr><td width="150"><sub>Cambria Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/matrix-cambria-dark.svg"><img alt="matrix in Cambria Math" src="docs/img/matrix-cambria-light.svg" height="108"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre DejaVu Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/matrix-dejavu-dark.svg"><img alt="matrix in TeX Gyre DejaVu Math" src="docs/img/matrix-dejavu-light.svg" height="89"></picture></td></tr>
<tr><td width="150"><sub>Noto Sans Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/matrix-noto-dark.svg"><img alt="matrix in Noto Sans Math" src="docs/img/matrix-noto-light.svg" height="110"></picture></td></tr>
</table>

For comparison, the same formula as LaTeX, rendered live by GitHub (MathJax) in your browser:

$$
A = \begin{pmatrix} a_{11} & \cdots & a_{1n} \\ \vdots & \ddots & \vdots \\ a_{m1} & \cdots & a_{mn} \end{pmatrix}, \qquad |x| = \begin{cases} x & \text{if } x \ge 0 \\ -x & \text{if } x < 0 \end{cases}
$$

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <mi>A</mi><mo>=</mo>
  <mrow><mo>(</mo>
    <mtable>
      <mtr><mtd><msub><mi>a</mi><mn>11</mn></msub></mtd><mtd><mo>&hellip;</mo></mtd><mtd><msub><mi>a</mi><mrow><mn>1</mn><mi>n</mi></mrow></msub></mtd></mtr>
      <mtr><mtd><mo>&vellip;</mo></mtd><mtd><mo>&dtdot;</mo></mtd><mtd><mo>&vellip;</mo></mtd></mtr>
      <mtr><mtd><msub><mi>a</mi><mrow><mi>m</mi><mn>1</mn></mrow></msub></mtd><mtd><mo>&hellip;</mo></mtd><mtd><msub><mi>a</mi><mrow><mi>m</mi><mi>n</mi></mrow></msub></mtd></mtr>
    </mtable>
  <mo>)</mo></mrow>
  <mo>,</mo><mspace width="1em"/>
  <mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow><mo>=</mo>
  <mrow><mo>{</mo>
    <mtable columnalign="left">
      <mtr><mtd><mi>x</mi></mtd><mtd><mtext>if&#xA0;</mtext><mi>x</mi><mo>&ge;</mo><mn>0</mn></mtd></mtr>
      <mtr><mtd><mo>&minus;</mo><mi>x</mi></mtd><mtd><mtext>if&#xA0;</mtext><mi>x</mi><mo>&lt;</mo><mn>0</mn></mtd></mtr>
    </mtable>
  </mrow>
</math>
```

</details>

### Fractions, brackets, accents

Quantum-mechanics notation: stretchy brackets and bras/kets, `ħ`, a wide-hat accent, and the Laplacian.

<table>
<tr><td width="150"><sub>New Computer Modern Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/schrodinger-newcm-dark.svg"><img alt="schrodinger in New Computer Modern Math" src="docs/img/schrodinger-newcm-light.svg" height="80"></picture></td></tr>
<tr><td width="150"><sub>STIX Two Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/schrodinger-stix-dark.svg"><img alt="schrodinger in STIX Two Math" src="docs/img/schrodinger-stix-light.svg" height="81"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Termes Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/schrodinger-termes-dark.svg"><img alt="schrodinger in TeX Gyre Termes Math" src="docs/img/schrodinger-termes-light.svg" height="76"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Pagella Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/schrodinger-pagella-dark.svg"><img alt="schrodinger in TeX Gyre Pagella Math" src="docs/img/schrodinger-pagella-light.svg" height="81"></picture></td></tr>
<tr><td width="150"><sub>Asana Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/schrodinger-asana-dark.svg"><img alt="schrodinger in Asana Math" src="docs/img/schrodinger-asana-light.svg" height="110"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Schola Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/schrodinger-schola-dark.svg"><img alt="schrodinger in TeX Gyre Schola Math" src="docs/img/schrodinger-schola-light.svg" height="71"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Bonum Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/schrodinger-bonum-dark.svg"><img alt="schrodinger in TeX Gyre Bonum Math" src="docs/img/schrodinger-bonum-light.svg" height="70"></picture></td></tr>
<tr><td width="150"><sub>Cambria Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/schrodinger-cambria-dark.svg"><img alt="schrodinger in Cambria Math" src="docs/img/schrodinger-cambria-light.svg" height="82"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre DejaVu Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/schrodinger-dejavu-dark.svg"><img alt="schrodinger in TeX Gyre DejaVu Math" src="docs/img/schrodinger-dejavu-light.svg" height="70"></picture></td></tr>
<tr><td width="150"><sub>Noto Sans Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/schrodinger-noto-dark.svg"><img alt="schrodinger in Noto Sans Math" src="docs/img/schrodinger-noto-light.svg" height="83"></picture></td></tr>
<tr><td width="150"><sub>Fira Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/schrodinger-fira-dark.svg"><img alt="schrodinger in Fira Math" src="docs/img/schrodinger-fira-light.svg" height="78"></picture></td></tr>
</table>

For comparison, the same formula as LaTeX, rendered live by GitHub (MathJax) in your browser:

$$
i\hbar\frac{\partial}{\partial t}\Psi = \left[-\frac{\hbar^2}{2m}\nabla^2 + V\right]\Psi, \qquad Z = \langle\psi|\,e^{-\beta\hat H}\,|\psi\rangle
$$

<details>
<summary>MathML source</summary>

```xml
<math display="block">
  <mi>i</mi><mi>&hbar;</mi>
  <mfrac><mo>&part;</mo><mrow><mo>&part;</mo><mi>t</mi></mrow></mfrac>
  <mi>&Psi;</mi><mo>=</mo>
  <mrow><mo>[</mo>
    <mo>&minus;</mo>
    <mfrac><msup><mi>&hbar;</mi><mn>2</mn></msup><mrow><mn>2</mn><mi>m</mi></mrow></mfrac>
    <msup><mo>&nabla;</mo><mn>2</mn></msup><mo>+</mo><mi>V</mi>
  <mo>]</mo></mrow>
  <mi>&Psi;</mi>
  <mo>,</mo><mspace width="1em"/>
  <mi>Z</mi><mo>=</mo>
  <mrow><mo stretchy="false">&langle;</mo><mi>&psi;</mi><mo stretchy="false">|</mo><msup><mi>e</mi><mrow><mo>&minus;</mo><mi>&beta;</mi><mover accent="true"><mi>H</mi><mo stretchy="false">&#x302;</mo></mover></mrow></msup><mo stretchy="false">|</mo><mi>&psi;</mi><mo stretchy="false">&rangle;</mo></mrow>
</math>
```

</details>

### Prescripts (`mmultiscripts`)

Stacked pre-super/subscripts as used for isotopes and tensor indices.

<table>
<tr><td width="150"><sub>New Computer Modern Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/nuclear-newcm-dark.svg"><img alt="nuclear in New Computer Modern Math" src="docs/img/nuclear-newcm-light.svg" height="44"></picture></td></tr>
<tr><td width="150"><sub>STIX Two Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/nuclear-stix-dark.svg"><img alt="nuclear in STIX Two Math" src="docs/img/nuclear-stix-light.svg" height="48"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Termes Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/nuclear-termes-dark.svg"><img alt="nuclear in TeX Gyre Termes Math" src="docs/img/nuclear-termes-light.svg" height="47"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Pagella Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/nuclear-pagella-dark.svg"><img alt="nuclear in TeX Gyre Pagella Math" src="docs/img/nuclear-pagella-light.svg" height="49"></picture></td></tr>
<tr><td width="150"><sub>Asana Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/nuclear-asana-dark.svg"><img alt="nuclear in Asana Math" src="docs/img/nuclear-asana-light.svg" height="51"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Schola Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/nuclear-schola-dark.svg"><img alt="nuclear in TeX Gyre Schola Math" src="docs/img/nuclear-schola-light.svg" height="49"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre Bonum Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/nuclear-bonum-dark.svg"><img alt="nuclear in TeX Gyre Bonum Math" src="docs/img/nuclear-bonum-light.svg" height="43"></picture></td></tr>
<tr><td width="150"><sub>Cambria Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/nuclear-cambria-dark.svg"><img alt="nuclear in Cambria Math" src="docs/img/nuclear-cambria-light.svg" height="46"></picture></td></tr>
<tr><td width="150"><sub>TeX Gyre DejaVu Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/nuclear-dejavu-dark.svg"><img alt="nuclear in TeX Gyre DejaVu Math" src="docs/img/nuclear-dejavu-light.svg" height="45"></picture></td></tr>
<tr><td width="150"><sub>Noto Sans Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/nuclear-noto-dark.svg"><img alt="nuclear in Noto Sans Math" src="docs/img/nuclear-noto-light.svg" height="48"></picture></td></tr>
<tr><td width="150"><sub>Fira Math</sub></td><td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/img/nuclear-fira-dark.svg"><img alt="nuclear in Fira Math" src="docs/img/nuclear-fira-light.svg" height="53"></picture></td></tr>
</table>

For comparison, the same formula as LaTeX, rendered live by GitHub (MathJax) in your browser:

$$
{}^{235}_{\;\,92}\mathrm{U} + n \to {}^{141}_{\;\,56}\mathrm{Ba} + {}^{92}_{\;\,36}\mathrm{Kr} + 3n, \qquad {}^{\alpha}_{\beta}\Lambda^{\mu}_{\nu}
$$

<details>
<summary>MathML source</summary>

```xml
<math display="block"><mmultiscripts><mi mathvariant="normal">U</mi><mprescripts/><mn>92</mn><mn>235</mn></mmultiscripts><mo>+</mo><mi>n</mi><mo>&rarr;</mo><mmultiscripts><mi>Ba</mi><mprescripts/><mn>56</mn><mn>141</mn></mmultiscripts><mo>+</mo><mmultiscripts><mi>Kr</mi><mprescripts/><mn>36</mn><mn>92</mn></mmultiscripts><mo>+</mo><mn>3</mn><mi>n</mi><mo>,</mo><mspace width="1em"/><mmultiscripts><mi>&Lambda;</mi><mi>&nu;</mi><mi>&mu;</mi><mprescripts/><mi>&beta;</mi><mi>&alpha;</mi></mmultiscripts></math>
```

</details>

## Mixed fonts

Some characters can come from a second font, as with a CSS `@font-face` rule that has a
`unicode-range`: say the calligraphic letters of Lete Sans Math next to Lisnoti. The font for a
character is the first one that is meant for it and has a glyph for it; everything else comes from
the main font, which also gives the layout constants and the size of the em. formel does not read
CSS: you give the ranges as numbers.

```js
const renderer = new MathRenderer(lisnotiBytes);
renderer.add_font_face(leteSansMathBytes, new Uint32Array(SCRIPT_RANGES)); // later calls win over earlier ones
```

```rust
use formel::host::{CompositeFont, FontFace, UnicodeRanges};

let main = Rc::new(Shaper::from_slice(&lisnoti, 0).expect("OpenType MATH font"));
let script = Rc::new(Shaper::from_slice(&lete_sans_math, 0).expect("OpenType MATH font"));
let font = CompositeFont::new(
    vec![
        FontFace::new(script).unicode_ranges(UnicodeRanges::new([0x1D49C..=0x1D503 /* … */])),
        FontFace::new(main), // the faces are tried in this order; this one is the primary face
    ],
    1,
)?;
// use `&font` like a `Shaper`: in `formel::layout` and in `svg_renderer`
```

A face can also have a `size_adjust` (the `size-adjust` descriptor, to match the size of the fonts) and
`font_features` (the `font-feature-settings` descriptor). The script and bold script letters, which
`mathvariant="script"` and `"bold-script"` produce, are U+1D49C–1D503 and the eleven script letters of
the Letterlike Symbols block: U+210A–210B, U+2110, U+2112, U+211B, U+212C, U+212F–2131, U+2133–2134.
As flat pairs for `add_font_face`, `SCRIPT_RANGES` is
`[0x1D49C, 0x1D503, 0x210A, 0x210B, 0x2110, 0x2110, 0x2112, 0x2112, 0x211B, 0x211B, 0x212C, 0x212C,
0x212F, 0x2131, 0x2133, 0x2134]`.

## License

See [LICENSE](LICENSE).
