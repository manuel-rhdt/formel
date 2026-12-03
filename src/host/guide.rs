//! Embedding formel in a CSS engine
//!
//! This guide is for a host: a layout engine with its own DOM and CSS cascade that hands MathML
//! subtrees to formel. It says what the host must compute and what formel computes itself. The
//! standalone document (`formel::standalone`) is a reference implementation of the host side.
//! [umbruch](https://github.com/manuel-rhdt/umbruch) is the reference for a full CSS engine, and
//! the examples below come from it.
//!
//! The split is simple. CSS decides sizes and styles: `font-size`, `math-depth`, `math-style`,
//! `math-shift`, `font-feature-settings`, `text-transform`, and the box model. formel never derives
//! these. It reads them from `MathTree::style` and `MathTree::text`. The markup decides everything
//! else, and formel reads that through `MathTree::attribute`: operator properties, fraction lines,
//! table attributes, `menclose` notations, `mpadded` dimensions and accents.
//!
//! ## 1. The user agent stylesheet
//!
//! A host without a CSS engine doesn't need to write these rules itself:
//! [`resolve_ua_styles`] computes the user agent style of every element of a MathML tree,
//! including the attribute mappings (section 2), the token text (section 3) and the table cell
//! padding (section 5). The host adjusts the result through the hooks of [`UaStyleHost`].
//!
//! The host's user agent stylesheet must contain the rules of the [MathML Core user agent
//! stylesheet](https://w3c.github.io/mathml-core/#user-agent-stylesheet) that set `math-depth`,
//! `math-style` and `math-shift`, and `font-size: math` on every MathML element. These rules matter
//! most:
//!
//! ```css
//! math { math-depth: 0; math-style: compact; }
//! math[display="block" i] { math-style: normal; }
//! math, math * { font-size: math; }
//!
//! mfrac > * { math-depth: auto-add; math-style: compact; }
//! mfrac > :nth-child(2) { math-shift: compact; }
//!
//! msub > :not(:first-child), msup > :not(:first-child),
//! msubsup > :not(:first-child), mmultiscripts > :not(:first-child),
//! munder > :not(:first-child), mover > :not(:first-child),
//! munderover > :not(:first-child) { math-style: compact; }
//!
//! msub > :not(:first-child), msup > :not(:first-child),
//! msubsup > :not(:first-child), mmultiscripts > :not(:first-child) { math-depth: add(1); }
//! msub > :nth-child(2), msubsup > :nth-child(2) { math-shift: compact; }
//! /* mmultiscripts: every subscript, before and after <mprescripts/> */
//! mmultiscripts > :nth-child(even):not(mprescripts, mprescripts ~ *),
//! mmultiscripts > mprescripts ~ :nth-child(odd) { math-shift: compact; }
//!
//! mroot > :not(:first-child) { math-depth: add(2); math-style: compact; }
//! msqrt > *, mroot > :first-child { math-shift: compact; }
//!
//! mtable { math-style: compact; }
//! ```
//!
//! The `mtd` padding is the one Core rule formel replaces (section 5).
//!
//! `font-size: math` scales the font size by the font's `ScriptPercentScaleDown` and
//! `ScriptScriptPercentScaleDown` when `math-depth` changes. [`script_scale_factor`] computes the
//! factor.
//!
//! ### Under- and overscripts: the exception
//!
//! The Core rules for `munder`, `mover` and `munderover` are attribute selectors:
//!
//! ```css
//! munder:not([accentunder="true" i]) > :nth-child(2),
//! mover:not([accent="true" i]) > :nth-child(2),
//! munderover:not([accentunder="true" i]) > :nth-child(2),
//! munderover:not([accent="true" i]) > :nth-child(3) { math-depth: add(1); }
//! mover[accent="true" i] > :first-child,
//! munderover[accent="true" i] > :first-child { math-shift: compact; }
//! ```
//!
//! Keep the rules, but not the attribute selectors. formel decides whether a script is an accent
//! from more than the `accent`/`accentunder` attribute of the element. As in MathML 3, it also
//! reads the `accent` attribute of the script's operator, and the operator dictionary's default
//! (curated: the combining marks below, which exist only to be accents, are accents too).
//! Converters depend on this: Temml writes `<mover><mi>x</mi><mo>^</mo></mover>` for `\hat{x}` with
//! no `accent` attribute anywhere. If the stylesheet and the layout disagree, the accent is placed
//! as an accent but drawn at script size, or the other way round.
//!
//! So the host resolves the effective `accent` and `accentunder` of every `munder`, `mover` and
//! `munderover` with [`accents(structure, element)`], before the cascade. It exposes the two
//! results to its user agent stylesheet as flags that only that stylesheet can see. The rules above
//! then stay as they are, with the flags in place of the attributes:
//!
//! ```css
//! munder:not(:-host-accentunder) > :nth-child(2),
//! mover:not(:-host-accent) > :nth-child(2),
//! munderover:not(:-host-accentunder) > :nth-child(2),
//! munderover:not(:-host-accent) > :nth-child(3) { math-depth: add(1); }
//! mover:-host-accent > :first-child,
//! munderover:-host-accent > :first-child { math-shift: compact; }
//! ```
//!
//! `:-host-accent` stands for the host's own name, e.g. `:-umbruch-accent`. These are ordinary user
//! agent rules, so the `scriptlevel` mapping (section 2) and author CSS override them by the usual
//! cascade order.
//!
//! The flags should not be visible to authors. A UA-only pseudo-class is the cleanest form. Failing
//! that, use an internal attribute with a prefix that no parser produces, which author markup
//! cannot set.
//!
//! `accents` takes a `MathStructure`: the element, element children, attributes and token text of
//! the DOM, with no style. The host implements it on its document type, with `NodeId` the node
//! handle. Every `MathTree` implements it too. It can be called on any node:
//!
//! - `element` must return `None` outside the MathML namespace. `MathElement::from_local_name`
//!   alone is not enough, because it maps every unknown name to `Unknown`.
//! - `children` must return element children only, as `:nth-child()` counts them, so that text
//!   nodes and comments are skipped.
//!
//! `accents` returns `false` for both flags of every other element.
//!
//! The flag of an element depends on its scripts' subtree: the core operator's `accent` attribute
//! and its text, through embellished `mrow`s. A static document computes the flags once. A host
//! with a mutable DOM must recompute an element's flags when the attributes or text of its scripts
//! change, as it would for `:has()`.
//!
//! In umbruch, the flags replace the accent selectors of `resources/user-agent.css`
//! (`mover[accent="true"] > ...`, `mover:not([accent]) > mo[accent="true"] ...`). The flags of each
//! element must be computed before selector matching:
//!
//! ```rust,ignore
//! let formel::host::Accents { under, over } = formel::host::accents(&dom, element);
//! // matched by :-umbruch-accentunder and :-umbruch-accent
//! ```
//!
//! `accents` reads the operator's text before `text-transform`. That makes no difference, because
//! no accent character is a letter or digit that `mathvariant` changes. A host that needs the
//! decision for one script only can call `script_is_accent(structure, parent, index)`.
//!
//! ## 2. Attribute mappings
//!
//! These MathML attributes map to CSS as presentational hints (MathML Core §3.1.2). The host does
//! this, not formel:
//!
//! | attribute                  | CSS                                                          |
//! |----------------------------|--------------------------------------------------------------|
//! | `display` on `math`        | `math-style` (the UA rules above)                            |
//! | `displaystyle`             | `math-style: normal` / `compact`                             |
//! | `scriptlevel`              | `math-depth: add(n)` / `add(-n)` / `n`                       |
//! | `mathsize`                 | `font-size`                                                  |
//! | `mathvariant`              | `text-transform` (section 3)                                 |
//! | `mathcolor`, `mathbackground` | `color`, `background-color`                               |
//! | `dir`                      | `direction`                                                  |
//!
//! formel reads every other attribute itself, through `MathTree::attribute`. These include
//! `linethickness`, `notation`, `accent`, `align`, `voffset` and the table attributes. The
//! `<mo>` attributes (`form`, `stretchy`, `lspace`, ...) come from
//! [`MathTree::operator_overrides`], whose default implementation reads the MathML attributes.
//! A host that wants them from CSS overrides it.
//!
//! ## 3. Token text
//!
//! `MathTree::text` returns the text of a token after `text-transform`. formel shapes it as given.
//! [`token_text(element, raw, variant)`] does the whole transformation:
//!
//! - `variant` is the `Family` of the token's `mathvariant` (`Family::from_mathvariant`), or `None`
//!   without one. With `None`, an `<mi>` gets `text-transform: math-auto`: a single character
//!   becomes italic, and longer text stays upright.
//! - It maps the text to the Mathematical Alphanumeric Symbols of the family.
//! - In `<mo>`, `-` becomes U+2212 minus. Elsewhere it becomes U+2010 hyphen, and `'` becomes
//!   U+2032 prime.
//! - Unicode has a dotless ı and ȷ only in italic. In another family, say `<mi
//!   mathvariant="bold">ı</mi>`, they become the family's i and j, and [`TokenText::dotless`] is
//!   `true`. The host must then turn on the OpenType feature `dtls` for that token. Add `("dtls",
//!   1)` to `MathComputedStyle::font_features`, unless the token's computed `font-feature-settings`
//!   already sets `dtls`.
//!
//! A host that resolves an inherited `mathvariant`, as umbruch does with `-umbruch-math-variant`,
//! passes the resolved family. MathML Core has no inheritance: `mathvariant` on `<mstyle>` does
//! nothing there. If the host follows MathML 3 instead, it must still pass `Family::Normal`, not
//! the inherited family, for a multi-character `<mi>` without its own attribute.
//!
//! `dtls` is per token, so umbruch can keep the flag on the token's `MathNode` when it builds the
//! text in `construct.rs`. It then sets the feature in `MathTree::style` for that node, in
//! `mathml.rs::math_computed_style`. That keeps the cascade unchanged.
//!
//! ## 4. What formel adds by itself
//!
//! The host needs to know about these only to avoid doing them twice:
//!
//! - `ssty`, for script glyph variants, from `math-depth`.
//! - `flac`, for flattened accents over tall bases.
//! - `dtls` on the single-character base of an accent. This is separate from the `dtls` in section
//!   3.
//! - The operator dictionary, operator spacing, stretching and large operators.
//! - `movablelimits` in compact style.
//! - Italic correction and cut-ins for scripts.
//!
//! A `font-feature-settings` set by the host or the author overrides each of these feature
//! defaults, `dtls` included: `font-feature-settings: "dtls" 0` keeps the dot on an accented i.
//!
//! ### Accents, marks and stretching over and under a base
//!
//! formel decides what an over- or underscript looks like by itself, from the markup and the
//! text. A host passes the text of an `<mo>` as written and does not substitute characters.
//! The rules below are formel's. Where they differ from MathML Core, the difference is
//! deliberate.
//!
//! **1. Accent or not.** A script of `munder`, `mover` or `munderover` is an accent if the
//! element's `accent` (for the overscript) or `accentunder` (for the underscript) says so. If the
//! element is silent, the `accent` attribute of the script's core `<mo>` decides. If both are
//! silent, the script is an accent by default when it is a single character of a curated list:
//! the diacritics, the arrows and the horizontal brackets (⎴⎵⏜⏝⏞⏟⏠⏡). The list is MathML 3's
//! `accent` property without the quotation marks, primes and superscript digits. Core reads only
//! the element's attribute. The host gets the same answer from [`accents(structure, element)`].
//!
//! **2. What being an accent changes.** An accent keeps its base's `math-depth`, so it is not
//! scaled down. It sits at the accent gap from the base instead of the script gaps, and it makes
//! the base cramped. Its width is set by the base alone, not by the other script: a hat over `x`
//! in a `munderover` with a long underscript is the hat over `x`. A non-accent script is ordinary
//! material set small, `math-depth` +1 and `ssty`, and it is a limit: it sits at the font's limit
//! gaps and baseline minima (`UpperLimitGapMin`, `UpperLimitBaselineRiseMin`, `LowerLimitGapMin`,
//! `LowerLimitBaselineDropMin`) over or under any base, as `\lim`, `\overset` and the labels of
//! braces do in TeX. Core gives the limit gaps only to the scripts of a large operator, and to
//! other bases the gaps of `\overline` and `\underline`, which are for a thin rule. A stretchy
//! base keeps the stretch-stack gaps, as in Core.
//!
//! **3. Whether a script stretches.** Stretching applies only to an `<mo>` of a single character.
//! The operator's `stretchy` attribute decides if present. Otherwise the character's kind of mark
//! decides:
//!
//! - The diacritics that math fonts can stretch (hat, tilde, caron, breve, inverted breve, wide
//!   bridge) stretch.
//!   Stretched over a single letter, they keep their plain glyph (see rule 5), so this only
//!   matters over wider bases. The others (grave, acute, macron, dot, diaeresis, ring) do not,
//!   so a bare macron is `\bar`, not an overline. The spacing
//!   macron U+00AF is the exception and stretches: texmath (pandoc) writes `\overline` with it
//!   and no `stretchy`, and the operator dictionary agrees. MathJax and math-core write `\bar`
//!   with U+00AF and `stretchy="false"`.
//! - Lines (U+203E, U+0305, `_`, U+0332, U+2015) stretch, and so do the double lines (U+033F,
//!   U+0333), which are drawn from the font's variants.
//! - Arrows and horizontal brackets stretch, the combining arrows and harpoons above and below
//!   and the curved arrows (U+21B6, U+21B7) included. U+20D7
//!   is `\vec` as well as `\overrightarrow`; over a single letter the stretched arrow is the
//!   plain one, and a converter that means the narrow `\vec` over a wider base writes
//!   `stretchy="false"`, as Temml does.
//!
//! Characters that are not marks fall back to the operator dictionary. The dictionary is not used
//! for marks because it lists some encodings of a mark and not others (U+0302 is stretchy there,
//! U+0303 is missing), and because its entries depend on the operator's form, which means nothing
//! for a script.
//!
//! **4. The mark's role.** A character is drawn as a mark only in the role of one: when it is an
//! accent or when it is stretched. Then all encodings of a mark are one mark, and formel draws its
//! combining form: the form above over the base, the form below under it where one exists. For
//! example, `^`, U+02C6 and U+0302 all become U+0302 over the base and U+032D under it. A run of
//! two, three or four dots above (U+02D9 or U+0307, as LaTeXML writes `\dddot`) is one mark: the
//! diaeresis or the combining three or four dots above. The spacing
//! accents decompose to the combining marks in Unicode or are drawn alike by fonts. `^`, `~` and
//! `` ` `` are in MathML because they are easy to type. Only the combining forms have stretch
//! variants. A script in neither role is drawn as written: `^` is the caret, `~` the tilde on the
//! math axis, `→` the arrow of a relation. Arrows are special in two ways: an arrow that is an
//! accent and does not stretch is the vector accent, its combining form (U+2192 becomes U+20D7);
//! a stretched arrow is the combining arrow if the font can stretch it, and is drawn as written
//! otherwise.
//!
//! **5. How a script stretches.** A stretched line (including a macron with `stretchy="true"`) is
//! a rule as wide as the base, `OverbarRuleThickness` or `UnderbarRuleThickness` thick, at the
//! overbar or underbar gap when it is an accent. A rule keeps the dot of an i under it. Every
//! other stretched script follows TeX's rule: the largest variant no wider than the base, or an
//! assembly as wide as the base when the base is wider than every variant. Core takes the
//! smallest variant that covers the base, which can be twice as wide as the base on a font's
//! ladder of sizes. Fonts are designed for TeX's rule. A top accent may use the base's trailing
//! italic correction in its target. At a script level, the `ssty` glyph usually has no variants,
//! and the plain glyph's variants are used. A stretchy base, such as the arrow under a label,
//! still covers its scripts, as in Core.
//!
//! **6. The base of an accent.** Under an accent that is not a rule, a single soft-dotted letter
//! loses its dot through `dtls`, as described above. Over a tall base, an accent uses its `flac`
//! form.
//!
//! ## 5. Table spacing
//!
//! MathML Core spaces a table only through cell padding, `mtd { padding: 0.5ex 0.4em; }`. formel
//! deviates from this to match LaTeX's `array`, and the standalone document does it as follows:
//!
//! - Cells have 0.4em of horizontal padding and no vertical padding. The first cell of a row has no
//!   left padding and the last has no right padding, as in Gecko, so the table has no outer
//!   horizontal padding.
//! - Vertical spacing comes from a strut in every cell. The content of each cell is at least
//!   0.84em above and 0.36em below its baseline, inside the cell's padding. That is LaTeX's 12 pt
//!   `array` strut at 10 pt, split 70/30. TeX likewise puts a strut into every cell. Rows without
//!   cells are as tall as the strut.
//! - Vertical padding adds to the strut. A display-style table (`displaystyle="true"`) gets 0.2em
//!   of padding on each side of every boundary between rows. LaTeX converters write amsmath
//!   alignments (`align`, `gather`, `aligned`, ...) this way. Ordinary lines are 1.6em apart and
//!   rows with content taller than the strut, such as display integrals, are 0.4em apart. amsmath
//!   adds `\jot` (0.3em) between its lines, so its ordinary lines are 1.5em apart, but between
//!   tall rows it leaves 0.4em (`\lineskip`). With a 0.3em gap, tall rows looked cramped next to
//!   ordinary ones. Arrays and matrices are not display-style and get no extra space.
//! - An inline `style` with `padding` on an `mtd`, as LaTeX converters write it, still overrides
//!   the cell padding.
//!
//! The strut is a host hook, [`MathTree::table_row_strut`]. Its default is `None`, which gives
//! Core's behaviour. The padding comes from the stylesheet. A host that wants the same tables as
//! the standalone document implements the strut and uses these rules instead of Core's:
//!
//! ```css
//! mtd { padding: 0 0.4em; }
//! mtr > mtd:first-child, mlabeledtr > mtd:first-child { padding-left: 0; }
//! mtr > mtd:last-child, mlabeledtr > mtd:last-child { padding-right: 0; }
//! mtable[displaystyle="true" i] > :is(mtr, mlabeledtr):not(:first-child) > mtd { padding-top: 0.2em; }
//! mtable[displaystyle="true" i] > :is(mtr, mlabeledtr):not(:last-child) > mtd { padding-bottom: 0.2em; }
//! ```
//!
//! ```rust,ignore
//! fn table_row_strut(&self, table: Self::NodeId) -> Option<(f32, f32)> {
//!     let em = self.style(table).font_size;
//!     Some((0.84 * em, 0.36 * em))
//! }
//! ```
//!
//! umbruch currently has `mtd { padding: 0.25em 0.4em; }` and no strut, so its tables are looser at
//! the edges and take their row heights from the content.
//!
//! ## 6. Structure
//!
//! `MathTree::children` returns rendered children only. It skips `display: none` elements, comments
//! and whitespace-only text. `MathStructure::children` returns the element children that
//! `:nth-child()` counts. In a host where those two lists differ, `script_is_accent` follows the
//! selector view, which is what a stylesheet sees.
//!
//! Content that the host lays out itself, such as HTML inside `<mtext>` or a `<mtable>` done with
//! CSS tables, is `NodeKind::Foreign`. formel places it through [`MathLayoutHost::layout_foreign`].
//!
//! [`script_scale_factor`]: super::script_scale_factor
//! [`resolve_ua_styles`]: super::resolve_ua_styles
//! [`UaStyleHost`]: super::UaStyleHost
//! [`accents(structure, element)`]: super::accents
//! [`MathTree::operator_overrides`]: super::MathTree::operator_overrides
//! [`token_text(element, raw, variant)`]: super::token_text
//! [`TokenText::dotless`]: super::TokenText::dotless
//! [`MathTree::table_row_strut`]: super::MathTree::table_row_strut
//! [`MathLayoutHost::layout_foreign`]: super::MathLayoutHost::layout_foreign
