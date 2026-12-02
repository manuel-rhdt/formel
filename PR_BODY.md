Version bump to 0.3.3: `Cargo.toml`, `formel-wasm/Cargo.toml` (package and the `formel` path dependency), `mathimg/Cargo.toml`, `formel-wasm/npm/package.json` and the two `formel`/`formel-wasm` entries in `Cargo.lock`.

## Changes since 0.3.2

### Rendering

- **MathML colours are painted** (#95): `mathcolor`, `mathbackground` and inline `color`, `background-color` and colour-only `background` declarations are honoured in standalone and inline SVG. Foreground colours inherit down to glyphs and rules; backgrounds are painted behind the math ink. An inline `<svg>` keeps the surrounding text colour as its default foreground. The bundled LaTeX converter's `\textcolor` output is covered by a regression test.
- **Inline `font-size` in standalone MathML** (#96): percentage and `em` values resolve against the parent's computed size, absolute lengths use the caller's layout units, and a valid declaration overrides `mathsize` and automatic script scaling. Covered for script sizing and for `\large` output from the LaTeX converter.

### Docs

- README gallery and feature images regenerated with formel 0.3.2 (#94), so every example now carries the transparent text layer. The `mtable` line example became an augmented matrix in row echelon form (`columnlines="none none solid"`, boxed pivots). The labelled-rows example was removed while its `maligngroup` alignment is being fixed separately, rather than shipped misaligned.
- The colour section now has a gallery example with a render (#99), and its LaTeX line and playground link carry the colours (dvipsnames) in LaTeX mode (#100). Those two images were rendered from the Pages build of master; the next gallery regen renders them canonically from the 0.3.3 package.
- The introduction now states that formel is meant to be embedded by applications supplying their own DOM and computed styles, and points at the host API plus the optional MathML parser and SVG renderer (#101). A redundant `inlineHtml`/`render_to_string` explanation was dropped from the README.

## After the merge

Tag `v0.3.3` on the merge commit, then bump `umbruch` to `formel = "0.3.3"`.
