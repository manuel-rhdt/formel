//! How to integrate formel into a host application
//!
//! A host is an application with its own DOM that hands MathML subtrees to formel for layout. It
//! can be an engine with a full CSS cascade, or an application with its own styling. This guide
//! explains what the host has to supply and what formel takes care of.
//!
//! The [`standalone`] module is a complete host and a good reference.
//! [umbruch](https://github.com/manuel-rhdt/umbruch) is the reference for a host with a full CSS
//! engine.
//!
//! ## Overview
//!
//! A host connects to formel in three steps:
//!
//! 1. The host implements the [`MathTree`] trait on its DOM. Through it, formel reads the
//!    structure, the attributes, the text of token elements, the font and the computed style of
//!    every node ([`MathComputedStyle`]).
//! 2. [`layout_math`] lays out a MathML subtree, usually starting at a `<math>` element.
//! 3. formel reports the layout of every node (its box, baseline, glyphs and rules) through
//!    [`MathLayoutHost::set_layout`]. Hosts that just want a map from node to layout can use
//!    [`LayoutCollector`] instead of implementing that trait.
//!
//! Computing the styles correctly is the main work for a host. Section 2 explains how. A host without a
//! CSS engine can let formel do most of it.
//!
//! ## 1. The tree
//!
//! `MathTree::children` returns the children that are rendered. It should skip `display: none`
//! elements, comments and whitespace-only text.
//!
//! Content that the host lays out itself, such as HTML inside `<mtext>`, is labeled via
//! `NodeKind::Foreign`. formel asks the host for its size through
//! [`MathLayoutHost::layout_foreign`] and then places it.
//!
//! ## 2. Styles
//!
//! Every MathML element needs the style that the [MathML Core user agent
//! stylesheet](https://w3c.github.io/mathml-core/#user-agent-stylesheet) and the MathML
//! attributes give it. How the host gets there depends on whether it has a CSS engine.
//!
//! ### Hosts without a CSS engine
//!
//! [`resolve_ua_styles`] computes the style of every MathML element in a tree. It covers
//! inheritance, the user agent rules, the attributes `display`, `displaystyle`, `scriptlevel`
//! and `mathsize`, `font-size: math`, the table cell padding (section 4) and the token text
//! (section 3).
//!
//! The host receives the results through the [`UaStyleHost`] trait. Its hooks let the host
//! apply its own styling on top. Each hook runs at the point where a change still affects
//! everything that depends on it:
//!
//! - `adjust_math_properties` for `math_depth`, `math_style`, `math_shift`, `direction` and
//!   `font_features`. It runs before the font size is computed, so the font size follows a
//!   changed `math_depth`.
//! - `adjust_font_size` for the host's own font size. It runs before the table cell padding,
//!   which depends on the font size.
//! - `adjust_box_properties` for padding, border and margin.
//!
//! `set_style` then receives the final style and, for token elements, the text. All hooks except
//! `set_style` are optional:
//!
//! ```rust,ignore
//! struct Styles {
//!     styles: HashMap<NodeId, MathComputedStyle>,
//!     texts: HashMap<NodeId, String>,
//! }
//!
//! impl UaStyleHost<NodeId> for Styles {
//!     fn set_style(&mut self, node: NodeId, style: MathComputedStyle, text: Option<String>) {
//!         self.styles.insert(node, style);
//!         if let Some(text) = text {
//!             self.texts.insert(node, text);
//!         }
//!     }
//! }
//!
//! let root_style = MathComputedStyle { font_size: 16.0, ..Default::default() };
//! resolve_ua_styles(&dom, math_element, &font, &root_style, &mut styles);
//! ```
//!
//! The standalone module uses the hooks to support inline `style` attributes.
//! `resolve_ua_styles` does not handle `mathcolor`, `mathbackground` and `dir`. They are not part
//! of the layout (see the table below).
//!
//! ### Hosts with a CSS engine
//!
//! A CSS engine includes the rules of the MathML Core user agent stylesheet in its own user agent
//! stylesheet. These rules matter most:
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
//! `font-size: math` scales the font size by the font's `ScriptPercentScaleDown` and
//! `ScriptScriptPercentScaleDown` when `math-depth` changes. [`script_scale_factor`] computes the
//! factor. Core's `mtd` padding is replaced by formel's table spacing (section 4).
//!
//! The MathML attributes map to CSS as presentational hints (MathML Core §3.1.2):
//!
//! | attribute                     | CSS                                       |
//! |-------------------------------|-------------------------------------------|
//! | `display` on `math`           | `math-style` (the rules above)            |
//! | `displaystyle`                | `math-style: normal` / `compact`          |
//! | `scriptlevel`                 | `math-depth: add(n)` / `add(-n)` / `n`    |
//! | `mathsize`                    | `font-size`                               |
//! | `mathvariant`                 | `text-transform` (section 3)              |
//! | `mathcolor`, `mathbackground` | `color`, `background-color`               |
//! | `dir`                         | `direction`                               |
//!
//! formel reads every other attribute itself. The `<mo>` attributes (`form`, `stretchy`,
//! `lspace`, ...) come from [`MathTree::operator_overrides`]. Its default implementation reads
//! the MathML attributes. A host that wants to take them from CSS overrides it.
//!
//! ### Accents in the stylesheet
//!
//! Under- and overscripts need special care. An accent keeps the size of its base, while an
//! ordinary script gets smaller. MathML Core decides which scripts are accents with attribute
//! selectors:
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
//! formel decides from more than these attributes. Without an `accent` attribute on the element,
//! the `accent` attribute of the script's operator decides, as in MathML 3. Without that, a list
//! of accent characters decides. Converters rely on this: Temml writes
//! `<mover><mi>x</mi><mo>^</mo></mover>` for `\hat{x}`, with no `accent` attribute anywhere.
//!
//! The stylesheet must make the same decision as the layout. Otherwise an accent is placed as an
//! accent but drawn at script size, or the other way round. So the host computes the decision
//! with [`accents`] for every `munder`, `mover` and `munderover` before the cascade. It exposes
//! the result to its user agent stylesheet as two flags, and uses them in place of the
//! attributes:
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
//! `:-host-accent` stands for a name of the host's own, such as `:-umbruch-accent`. Authors should
//! not be able to see or set the flags. A pseudo-class that only the user agent stylesheet knows
//! is the cleanest way. An internal attribute with a prefix that no parser produces works too.
//!
//! The flags depend on the subtrees of the scripts. A host with a mutable DOM recomputes them when
//! the attributes or the text of a script change, as it would for `:has()`. For a single script,
//! [`script_is_accent`] gives the same answer.
//!
//! ## 3. Token text
//!
//! `MathTree::text` returns the text of a token element after `mathvariant` is applied (in CSS
//! terms, after `text-transform`). formel shapes the text as it is.
//! [`token_text(element, raw, variant)`] does the transformation. `resolve_ua_styles` calls it
//! already.
//!
//! - `variant` is the `Family` of the token's `mathvariant` (`Family::from_mathvariant`), or
//!   `None` without one. Without one, a single character in `<mi>` becomes italic and longer text
//!   stays upright (`text-transform: math-auto`).
//! - The text is mapped to the Mathematical Alphanumeric Symbols of the family.
//! - In `<mo>`, `-` becomes the minus sign U+2212. In other tokens it becomes the hyphen U+2010,
//!   and `'` becomes the prime U+2032.
//! - Unicode has a dotless ı and ȷ only in italic. In other families, for example in
//!   `<mi mathvariant="bold">ı</mi>`, they become the family's i and j, and
//!   [`TokenText::dotless`] is `true`. The host then turns on the OpenType feature `dtls` for
//!   that token. It adds `("dtls", 1)` to `MathComputedStyle::font_features`, unless the token's
//!   `font-feature-settings` already set `dtls`.
//!
//! In MathML Core, `mathvariant` is not inherited: on `<mstyle>` it does nothing. A host that
//! inherits it anyway, as MathML 3 does, still passes `Family::Normal` for a multi-character
//! `<mi>` without its own attribute.
//!
//! ## 4. Tables
//!
//! MathML Core spaces tables with cell padding only: `mtd { padding: 0.5ex 0.4em; }`. formel
//! follows LaTeX's `array` instead, which takes two parts.
//!
//! The first part is a strut. The content of every cell is at least 0.84em high above its
//! baseline and 0.36em deep below it, as TeX does with its `array` strut. Rows without cells are as
//! tall as the strut. The strut is the hook [`MathTree::table_row_strut`]. By default it is `None`,
//! which gives Core's behaviour:
//!
//! ```rust,ignore
//! fn table_row_strut(&self, table: Self::NodeId) -> Option<(f32, f32)> {
//!     let em = self.style(table).font_size;
//!     Some((0.84 * em, 0.36 * em))
//! }
//! ```
//!
//! The second part is the cell padding, which replaces Core's:
//!
//! ```css
//! mtd { padding: 0 0.4em; }
//! mtr > mtd:first-child, mlabeledtr > mtd:first-child { padding-left: 0; }
//! mtr > mtd:last-child, mlabeledtr > mtd:last-child { padding-right: 0; }
//! mtable[displaystyle="true" i] > :is(mtr, mlabeledtr):not(:first-child) > mtd { padding-top: 0.2em; }
//! mtable[displaystyle="true" i] > :is(mtr, mlabeledtr):not(:last-child) > mtd { padding-bottom: 0.2em; }
//! ```
//!
//! Cells have no vertical padding, and the table has no horizontal padding at its edges, as in
//! Gecko. Display-style tables are an exception. LaTeX converters write amsmath alignments
//! (`align`, `gather`, ...) this way, and their rows get 0.4em of extra space between them.
//! Ordinary rows are then 1.6em apart. amsmath itself adds only 0.3em (`\jot`), but with that,
//! rows with tall content such as display integrals looked cramped. Padding from an inline
//! `style` on an `mtd` still wins, which LaTeX converters rely on.
//!
//! `resolve_ua_styles` applies this padding already. The host only implements the strut.
//!
//! ## 5. What formel does itself
//!
//! The host needs to know these only to avoid doing them twice:
//!
//! - The operator dictionary, operator spacing, stretching and large operators.
//! - `movablelimits` in compact style.
//! - Italic correction and cut-ins for scripts.
//! - The OpenType features `ssty` (script glyphs, from `math-depth`), `flac` (flat accents over
//!   tall bases) and `dtls` (no dot on a single i or j under an accent).
//!
//! The host's or the author's `font-feature-settings` override each of these features. For
//! example, `font-feature-settings: "dtls" 0` keeps the dot on an accented i.
//!
//! The host passes the text of an `<mo>` as written and does not replace characters. formel
//! decides by itself how an over- or underscript is drawn. If it is an accent or stretches, all
//! encodings of a mark become the same combining mark: `^`, U+02C6 and U+0302 all become U+0302
//! over the base. Otherwise the character is drawn as written.
//!
//! ### Where formel differs from MathML Core
//!
//! These differences are deliberate. Most of them follow TeX, which math fonts are designed for:
//!
//! - **Accents.** formel decides which scripts are accents from more than the element's attribute
//!   (see "Accents in the stylesheet").
//! - **Scripts are limits.** A script that is not an accent sits at the font's limit gaps over any
//!   base, as `\overset` and the labels of braces do in TeX. Core uses these gaps for large
//!   operators only. The width of an accent depends on its base alone, not on the other script.
//! - **Which marks stretch.** The `stretchy` attribute decides. Without it, the kind of mark
//!   decides, not the operator dictionary: lines, arrows, horizontal brackets and the wide
//!   diacritics (hat, tilde, caron, breve) stretch. The narrow diacritics (dot, acute, the
//!   combining macron, ...) don't, so the combining macron is `\bar` and not an overline. The
//!   spacing macron U+00AF does stretch, because pandoc writes `\overline` with it. Over a single
//!   letter, a stretched mark keeps its plain glyph.
//! - **How marks stretch.** A stretched line becomes a rule as wide as the base. Other marks take
//!   the largest glyph variant that is no wider than the base, as in TeX. Core takes the smallest
//!   one that covers the base, which can be twice as wide as the base.
//! - **Tables** (section 4).
//!
//! [`standalone`]: crate::standalone
//! [`MathTree`]: super::MathTree
//! [`MathComputedStyle`]: super::MathComputedStyle
//! [`layout_math`]: super::layout_math
//! [`MathLayoutHost::set_layout`]: super::MathLayoutHost::set_layout
//! [`MathLayoutHost::layout_foreign`]: super::MathLayoutHost::layout_foreign
//! [`LayoutCollector`]: super::LayoutCollector
//! [`MathStructure`]: super::MathStructure
//! [`resolve_ua_styles`]: super::resolve_ua_styles
//! [`UaStyleHost`]: super::UaStyleHost
//! [`script_scale_factor`]: super::script_scale_factor
//! [`MathTree::operator_overrides`]: super::MathTree::operator_overrides
//! [`accents`]: super::accents
//! [`script_is_accent`]: super::script_is_accent
//! [`token_text(element, raw, variant)`]: super::token_text
//! [`TokenText::dotless`]: super::TokenText::dotless
//! [`MathTree::table_row_strut`]: super::MathTree::table_row_strut
