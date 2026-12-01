# Third-party licences

This package is the MIT-licensed engine of [formel](https://github.com/manuel-rhdt/formel) compiled
to WebAssembly. The binary therefore contains code from the libraries below; each keeps its own
licence, and all of them are permissive.

| Crate | Licence (SPDX) | Project |
| :--- | :--- | :--- |
| [formel](https://crates.io/crates/formel) | MIT | https://github.com/manuel-rhdt/formel |
| [math-core](https://crates.io/crates/math-core) | MIT | https://github.com/tmke8/math-core |
| [harfrust](https://crates.io/crates/harfrust) | MIT | https://github.com/harfbuzz/harfrust |
| [read-fonts](https://crates.io/crates/read-fonts) | MIT OR Apache-2.0 | https://github.com/googlefonts/fontations |
| [quick-xml](https://crates.io/crates/quick-xml) | MIT | https://github.com/tafia/quick-xml |
| [svg](https://crates.io/crates/svg) | MIT OR Apache-2.0 | https://github.com/bodoni/svg |
| [wasm-bindgen](https://crates.io/crates/wasm-bindgen) | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen |

These in turn depend on the crates pinned in the repository's `Cargo.lock` — `font-types`,
`unicode-properties`, `phf`, `bitflags` and so on — under MIT, Apache-2.0 or (for `memchr`) the
Unlicense. `cargo license` or `cargo deny list` prints the exact set with each crate's licence text.

The package ships **no fonts**. The OpenType MATH font you load keeps its own licence; see the
repositories in the [demo's licence list](https://manuel-rhdt.github.io/formel/fonts/LICENSES.html)
for the free ones and their terms.

## math-core licence

The following notice is from [math-core 0.9.0](https://github.com/tmke8/math-core/blob/v0.9.0/LICENSE).

```text
MIT License

Copyright 2020 Hiromu Sugiura

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```
