# @manuel-rhdt/formel-fonts

Two OpenType math fonts for [formel](https://github.com/manuel-rhdt/formel), as the upstream
projects publish them (the files are not modified or subset):

| File | Font | Licence |
| --- | --- | --- |
| `stix-two-math.otf` | STIX Two Math, (c) 2001-2021 The STIX Fonts Project Authors | SIL Open Font License 1.1 (`OFL-1.1.txt`) |
| `new-computer-modern-math.otf` | New Computer Modern Math (Book), (c) 2019-2026 Antonis Tsolomitis | GUST Font License (`GUST-FONT-LICENSE.txt`) |

`@manuel-rhdt/formel-wasm/server` finds them by name:

```js
import { configure, renderLatex } from "@manuel-rhdt/formel-wasm/server";

configure({ font: "new-computer-modern-math" }); // the default is "stix-two-math"
renderLatex("\\int_0^1 x^2\\,dx", { display: true });
```

Or take the path: `require.resolve("@manuel-rhdt/formel-fonts/stix-two-math.otf")`.

The fonts have to be raw OpenType files with a `MATH` table, because that is what formel reads. The
woff and woff2 files other npm packages ship are subsetted (the fontsource STIX Two Math has no
`ssty` alternates for script sizes, so formulas with scripts come out wider or narrower than the
real font's) or converted, so they are not a substitute.
