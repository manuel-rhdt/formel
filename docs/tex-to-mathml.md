# TeX constructs in MathML

The MathML that makes formel set a formula as LuaTeX does, with amsmath and an OpenType math font. `tests/tex_constructs.rs` checks every block on this page against LuaTeX's measurements with New Computer Modern Math.

## Tables

An `<mtable>` does not say whether it is a matrix, `cases` or an alignment, so formel has one default spacing ([guide](../src/host/guide.rs), section 4). Each construct below is given twice: *exact*, which gives TeX's box and glyph positions, and *default*, which carries only what the structure needs, with TeX's size subtracted from formel's (width, height, depth in em).

Exact markup uses `line-height` (the strut of a cell is 0.7 above and 0.3 below the baseline), `rowspacing` and `columnspacing`. Where TeX sets rows without struts or by `\lineskip` (`aligned` with tall rows, `substack`, `smallmatrix`), the `rowspacing` shown fits these rows and has to be worked out anew for other contents.

### matrix

```tex
\begin{matrix}a&b\\c&d\end{matrix}
```

Exact:

<!-- tex: matrix-bare exact -->
```xml
<math display="block">
  <mtable rowspacing="0" columnspacing="1em">
    <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>
    <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr>
  </mtable>
</math>
```

Default (0, +0.05, +0.05):

<!-- tex: matrix-bare default -->
```xml
<math display="block">
  <mtable>
    <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>
    <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr>
  </mtable>
</math>
```

### pmatrix

```tex
\begin{pmatrix}a&b\\c&d\end{pmatrix}
```

Exact:

<!-- tex: matrix-2x2 exact -->
```xml
<math display="block">
  <mrow>
    <mo>(</mo>
    <mtable rowspacing="0" columnspacing="1em">
      <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>
      <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr>
    </mtable>
    <mo>)</mo>
  </mrow>
</math>
```

Default (0, +0.05, +0.05):

<!-- tex: matrix-2x2 default -->
```xml
<math display="block">
  <mrow>
    <mo>(</mo>
    <mtable>
      <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>
      <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr>
    </mtable>
    <mo>)</mo>
  </mrow>
</math>
```

### pmatrix, three rows

```tex
\begin{pmatrix}1&0&0\\0&1&0\\0&0&1\end{pmatrix}
```

Exact:

<!-- tex: matrix-3x3 exact -->
```xml
<math display="block">
  <mrow>
    <mo>(</mo>
    <mtable rowspacing="0" columnspacing="1em">
      <mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr>
      <mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr>
      <mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr>
    </mtable>
    <mo>)</mo>
  </mrow>
</math>
```

Default (0, +0.10, +0.10):

<!-- tex: matrix-3x3 default -->
```xml
<math display="block">
  <mrow>
    <mo>(</mo>
    <mtable>
      <mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr>
      <mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr>
      <mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr>
    </mtable>
    <mo>)</mo>
  </mrow>
</math>
```

### pmatrix with fractions

```tex
\begin{pmatrix}\frac{1}{2}&0\\0&\frac{1}{n}\end{pmatrix}
```

Exact:

<!-- tex: matrix-fractions exact -->
```xml
<math display="block">
  <mrow>
    <mo>(</mo>
    <mtable rowspacing="0" columnspacing="1em">
      <mtr><mtd><mfrac><mn>1</mn><mn>2</mn></mfrac></mtd><mtd><mn>0</mn></mtd></mtr>
      <mtr><mtd><mn>0</mn></mtd><mtd><mfrac><mn>1</mn><mi>n</mi></mfrac></mtd></mtr>
    </mtable>
    <mo>)</mo>
  </mrow>
</math>
```

Default (0, +0.05, +0.05):

<!-- tex: matrix-fractions default -->
```xml
<math display="block">
  <mrow>
    <mo>(</mo>
    <mtable>
      <mtr><mtd><mfrac><mn>1</mn><mn>2</mn></mfrac></mtd><mtd><mn>0</mn></mtd></mtr>
      <mtr><mtd><mn>0</mn></mtd><mtd><mfrac><mn>1</mn><mi>n</mi></mfrac></mtd></mtr>
    </mtable>
    <mo>)</mo>
  </mrow>
</math>
```

### cases

```tex
f(x)=\begin{cases}1&x>0\\0&x\le 0\end{cases}
```

Exact:

<!-- tex: cases exact -->
```xml
<math display="block">
  <mi>f</mi>
  <mo stretchy="false">(</mo>
  <mi>x</mi>
  <mo stretchy="false">)</mo>
  <mo>=</mo>
  <mrow>
    <mo>{</mo>
    <mtable columnalign="left" rowspacing="0" columnspacing="1em" style="line-height: 1.44">
      <mtr><mtd><mn>1</mn></mtd><mtd><mi>x</mi><mo>&gt;</mo><mn>0</mn></mtd></mtr>
      <mtr><mtd><mn>0</mn></mtd><mtd><mi>x</mi><mo>≤</mo><mn>0</mn></mtd></mtr>
    </mtable>
    <mspace width="0.12em"/>
  </mrow>
</math>
```

Default (-0.27, -0.25, -0.25):

<!-- tex: cases default -->
```xml
<math display="block">
  <mi>f</mi>
  <mo stretchy="false">(</mo>
  <mi>x</mi>
  <mo stretchy="false">)</mo>
  <mo>=</mo>
  <mrow>
    <mo>{</mo>
    <mtable columnalign="left">
      <mtr><mtd><mn>1</mn></mtd><mtd><mi>x</mi><mo>&gt;</mo><mn>0</mn></mtd></mtr>
      <mtr><mtd><mn>0</mn></mtd><mtd><mi>x</mi><mo>≤</mo><mn>0</mn></mtd></mtr>
    </mtable>
  </mrow>
</math>
```

### aligned

```tex
\begin{aligned}a&=b+c\\d&=\frac{e}{f}\end{aligned}
```

Exact:

<!-- tex: aligned exact -->
```xml
<math display="block">
  <mtable displaystyle="true" columnalign="right left" columnspacing="0" rowspacing="0.4em">
    <mtr><mtd><mi>a</mi></mtd><mtd><mo>=</mo><mi>b</mi><mo>+</mo><mi>c</mi></mtd></mtr>
    <mtr><mtd><mi>d</mi></mtd><mtd><mo>=</mo><mfrac><mi>e</mi><mi>f</mi></mfrac></mtd></mtr>
  </mtable>
</math>
```

Default (0, -0.03, -0.03):

<!-- tex: aligned default -->
```xml
<math display="block">
  <mtable displaystyle="true" columnalign="right left" columnspacing="0">
    <mtr><mtd><mi>a</mi></mtd><mtd><mo>=</mo><mi>b</mi><mo>+</mo><mi>c</mi></mtd></mtr>
    <mtr><mtd><mi>d</mi></mtd><mtd><mo>=</mo><mfrac><mi>e</mi><mi>f</mi></mfrac></mtd></mtr>
  </mtable>
</math>
```

### substack

```tex
\sum_{\substack{i<n\\j<m}}a
```

Exact:

<!-- tex: substack exact -->
```xml
<math display="block">
  <munder>
    <mo lspace="0">∑</mo>
    <mtable rowspacing="0.12em" style="line-height: 0">
      <mtr><mtd><mi>i</mi><mo>&lt;</mo><mi>n</mi></mtd></mtr>
      <mtr><mtd><mi>j</mi><mo>&lt;</mo><mi>m</mi></mtd></mtr>
    </mtable>
  </munder>
  <mi>a</mi>
</math>
```

Default (+0.17, 0, +0.56):

<!-- tex: substack default -->
```xml
<math display="block">
  <munder>
    <mo>∑</mo>
    <mtable>
      <mtr><mtd><mi>i</mi><mo>&lt;</mo><mi>n</mi></mtd></mtr>
      <mtr><mtd><mi>j</mi><mo>&lt;</mo><mi>m</mi></mtd></mtr>
    </mtable>
  </munder>
  <mi>a</mi>
</math>
```

### smallmatrix

```tex
\left(\begin{smallmatrix}a&b\\c&d\end{smallmatrix}\right)
```

Exact:

<!-- tex: smallmatrix exact -->
```xml
<math display="block">
  <mrow>
    <mo>(</mo>
    <mspace width="0.1667em"/>
    <mpadded voffset="0.075em" height="+0.075em" depth="-0.075em">
      <mstyle scriptlevel="1">
        <mtable rowspacing="0.2143em" columnspacing="0.3968em" style="line-height: 0">
          <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>
          <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr>
        </mtable>
      </mstyle>
    </mpadded>
    <mspace width="0.1667em"/>
    <mo>)</mo>
  </mrow>
</math>
```

Default (+0.44, +0.33, +0.38):

<!-- tex: smallmatrix default -->
```xml
<math display="block">
  <mrow>
    <mo>(</mo>
    <mstyle scriptlevel="1">
      <mtable>
        <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>
        <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr>
      </mtable>
    </mstyle>
    <mo>)</mo>
  </mrow>
</math>
```

Two things in the exact markup work around differences that are not about tables. A formula that starts with an operator keeps its `lspace` in MathML, which TeX drops (`substack`). And formel centres a script-size table on the math axis of the script size, TeX's `smallmatrix` on that of the surrounding text, hence the `<mpadded>`.

## Other constructs

These are cases of `tests/tex_oracle`, which compares many more; the differences it knows of are listed in `tests/tex_oracle.rs`.

### `\frac{a}{b}`

<!-- tex: frac-text oracle -->
```xml
<math>
  <semantics>
    <mrow><mfrac><mi>a</mi><mi>b</mi></mfrac></mrow>
    <annotation encoding="application/x-tex">\frac{a}{b}</annotation>
  </semantics>
</math>
```

### `\sqrt[3]{x}`

<!-- tex: sqrt-index oracle -->
```xml
<math>
  <semantics>
    <mrow><mroot><mi>x</mi><mn>3</mn></mroot></mrow>
    <annotation encoding="application/x-tex">\sqrt[3]{x}</annotation>
  </semantics>
</math>
```

### `x_i^2`

<!-- tex: scripts-both oracle -->
```xml
<math>
  <semantics>
    <mrow><msubsup><mi>x</mi><mi>i</mi><mn>2</mn></msubsup></mrow>
    <annotation encoding="application/x-tex">x_i^2</annotation>
  </semantics>
</math>
```

### `f'(x)`

<!-- tex: scripts-prime oracle -->
```xml
<math>
  <semantics>
    <mrow>
      <msup><mi>f</mi><mo>′</mo></msup>
      <mo stretchy="false">(</mo>
      <mi>x</mi>
      <mo stretchy="false">)</mo>
    </mrow>
    <annotation encoding="application/x-tex">f'(x)</annotation>
  </semantics>
</math>
```

### `{}^{14}_{6}\mathrm{C}`

<!-- tex: prescripts oracle -->
```xml
<math>
  <semantics>
    <mrow>
      <msubsup><mrow></mrow><mn>6</mn><mn>14</mn></msubsup>
      <mrow><mspace/><mi mathvariant="normal">C</mi></mrow>
    </mrow>
    <annotation encoding="application/x-tex">{}^{14}_{6}\mathrm{C}</annotation>
  </semantics>
</math>
```

### `\sum_{i=0}^{n} i` (display)

<!-- tex: sum-display oracle -->
```xml
<math display="block">
  <semantics>
    <mrow>
      <munderover>
        <mo lspace="0">∑</mo>
        <mrow><mi>i</mi><mo lspace="0" rspace="0">=</mo><mn>0</mn></mrow>
        <mi>n</mi>
      </munderover>
      <mi>i</mi>
    </mrow>
    <annotation encoding="application/x-tex">\sum_{i=0}^{n} i</annotation>
  </semantics>
</math>
```

### `\int_0^1 x\,dx` (display)

<!-- tex: int-display oracle -->
```xml
<math display="block">
  <semantics>
    <mrow>
      <msubsup><mo lspace="0">∫</mo><mn>0</mn><mn>1</mn></msubsup>
      <mi>x</mi>
      <mspace width="0.16666667em"/>
      <mi>d</mi>
      <mspace/>
      <mi>x</mi>
    </mrow>
    <annotation encoding="application/x-tex">\int_0^1 x\,dx</annotation>
  </semantics>
</math>
```

### `\lim_{x\to 0} f(x)` (display)

<!-- tex: lim-display oracle -->
```xml
<math display="block">
  <semantics>
    <mrow>
      <mrow>
        <munder>
          <mrow><mspace/><mi>lim</mi></mrow>
          <mrow>
            <mi>x</mi>
            <mo stretchy="false" lspace="0" rspace="0">→</mo>
            <mn>0</mn>
          </mrow>
        </munder>
        <mo lspace="0.1667em">&ApplyFunction;</mo>
        <mi>f</mi>
      </mrow>
      <mo stretchy="false">(</mo>
      <mi>x</mi>
      <mo stretchy="false">)</mo>
    </mrow>
    <annotation encoding="application/x-tex">\lim_{x\to 0} f(x)</annotation>
  </semantics>
</math>
```

### `\left(\frac{a}{b}\right)` (display)

<!-- tex: paren-fraction oracle -->
```xml
<math display="block">
  <semantics>
    <mrow><mrow><mo>(</mo><mfrac><mi>a</mi><mi>b</mi></mfrac><mo>)</mo></mrow></mrow>
    <annotation encoding="application/x-tex">\left(\frac{a}{b}\right)</annotation>
  </semantics>
</math>
```

### `\left\langle\frac{a}{b}\right\rangle` (display)

<!-- tex: fence-angle-tall oracle -->
```xml
<math display="block">
  <semantics>
    <mrow><mrow><mo>⟨</mo><mfrac><mi>a</mi><mi>b</mi></mfrac><mo>⟩</mo></mrow></mrow>
    <annotation encoding="application/x-tex">
      \left\langle\frac{a}{b}\right\rangle
    </annotation>
  </semantics>
</math>
```

### `\Big(x\Big)`

<!-- tex: size-big-cap oracle -->
```xml
<math>
  <semantics>
    <mrow>
      <mo minsize="1.623em" maxsize="1.623em">(</mo>
      <mi>x</mi>
      <mo minsize="1.623em" maxsize="1.623em">)</mo>
    </mrow>
    <annotation encoding="application/x-tex">\Big(x\Big)</annotation>
  </semantics>
</math>
```

### `\hat{x}`

<!-- tex: accent-hat-lower oracle -->
```xml
<math>
  <semantics>
    <mrow><mover accent="true"><mi>x</mi><mo stretchy="false">ˆ</mo></mover></mrow>
    <annotation encoding="application/x-tex">\hat{x}</annotation>
  </semantics>
</math>
```

### `\vec{x}`

<!-- tex: accent-vec oracle -->
```xml
<math>
  <semantics>
    <mrow><mover accent="true"><mi>x</mi><mo stretchy="false">⃗</mo></mover></mrow>
    <annotation encoding="application/x-tex">\vec{x}</annotation>
  </semantics>
</math>
```

### `\widehat{abc}`

<!-- tex: accent-widehat oracle -->
```xml
<math>
  <semantics>
    <mrow>
      <mover accent="true">
        <mrow><mi>a</mi><mspace/><mi>b</mi><mspace/><mi>c</mi></mrow>
        <mo stretchy="true">̂</mo>
      </mover>
    </mrow>
    <annotation encoding="application/x-tex">\widehat{abc}</annotation>
  </semantics>
</math>
```

### `\overline{x+y}`

<!-- tex: overline oracle -->
```xml
<math>
  <semantics>
    <mrow>
      <mover accent="true">
        <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
        <mo stretchy="true">̅</mo>
      </mover>
    </mrow>
    <annotation encoding="application/x-tex">\overline{x+y}</annotation>
  </semantics>
</math>
```

### `\underline{x+y}`

<!-- tex: underline oracle -->
```xml
<math>
  <semantics>
    <mrow>
      <munder accentunder="true">
        <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
        <mo stretchy="true">̲</mo>
      </munder>
    </mrow>
    <annotation encoding="application/x-tex">\underline{x+y}</annotation>
  </semantics>
</math>
```

### `\overbrace{x+y+z}^{n}` (display)

<!-- tex: overbrace oracle -->
```xml
<math display="block">
  <semantics>
    <mrow>
      <mover>
        <mover accent="true">
          <mrow><mi>x</mi><mo>+</mo><mi>y</mi><mo>+</mo><mi>z</mi></mrow>
          <mo>⏞</mo>
        </mover>
        <mi>n</mi>
      </mover>
    </mrow>
    <annotation encoding="application/x-tex">\overbrace{x+y+z}^{n}</annotation>
  </semantics>
</math>
```

### `\underbrace{x+y+z}_{n}` (display)

<!-- tex: underbrace oracle -->
```xml
<math display="block">
  <semantics>
    <mrow>
      <munder>
        <munder accentunder="true">
          <mrow><mi>x</mi><mo>+</mo><mi>y</mi><mo>+</mo><mi>z</mi></mrow>
          <mo>⏟</mo>
        </munder>
        <mi>n</mi>
      </munder>
    </mrow>
    <annotation encoding="application/x-tex">\underbrace{x+y+z}_{n}</annotation>
  </semantics>
</math>
```

### `\overrightarrow{abc}`

<!-- tex: arrow-overrightarrow oracle -->
```xml
<math>
  <semantics>
    <mrow>
      <mover accent="true">
        <mrow><mi>a</mi><mspace/><mi>b</mi><mspace/><mi>c</mi></mrow>
        <mo>→</mo>
      </mover>
    </mrow>
    <annotation encoding="application/x-tex">\overrightarrow{abc}</annotation>
  </semantics>
</math>
```

### `\sin x`

<!-- tex: fn-sin-x oracle -->
```xml
<math>
  <semantics>
    <mrow>
      <mrow>
        <mrow><mspace/><mi>sin</mi></mrow>
        <mo lspace="0.1667em">&ApplyFunction;</mo>
        <mi>x</mi>
      </mrow>
    </mrow>
    <annotation encoding="application/x-tex">\sin x</annotation>
  </semantics>
</math>
```

### `\sin(x)`

<!-- tex: fn-sin-paren oracle -->
```xml
<math>
  <semantics>
    <mrow>
      <mrow>
        <mrow><mspace/><mi>sin</mi></mrow>
        <mo>&ApplyFunction;</mo>
        <mrow><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo></mrow>
      </mrow>
    </mrow>
    <annotation encoding="application/x-tex">\sin(x)</annotation>
  </semantics>
</math>
```

### `\max_i a_i`

<!-- tex: fn-max-sub oracle -->
```xml
<math>
  <semantics>
    <mrow>
      <mrow>
        <msub><mrow><mspace/><mi>max</mi></mrow><mi>i</mi></msub>
        <mo lspace="0.1667em">&ApplyFunction;</mo>
        <msub><mi>a</mi><mi>i</mi></msub>
      </mrow>
    </mrow>
    <annotation encoding="application/x-tex">\max_i a_i</annotation>
  </semantics>
</math>
```

### `a,b`

<!-- tex: space-comma oracle -->
```xml
<math>
  <semantics>
    <mrow><mi>a</mi><mo>,</mo><mi>b</mi></mrow>
    <annotation encoding="application/x-tex">a,b</annotation>
  </semantics>
</math>
```

### `-x`

<!-- tex: op-prefix-minus-sign oracle -->
```xml
<math>
  <semantics>
    <mrow><mo lspace="0" rspace="0">−</mo><mi>x</mi></mrow>
    <annotation encoding="application/x-tex">-x</annotation>
  </semantics>
</math>
```
