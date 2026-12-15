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
//! Every MathML element needs a style. How the host gets there depends on whether it
//! has a fully featured CSS engine.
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
//! - `adjust_box_properties` for padding, border, margin and `line_height`.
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
//! A CSS engine includes the rules of the MathML user agent stylesheet in its own user agent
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
//! MathML does not say whether an `<mtable>` is a matrix, `cases` or an alignment, so the default
//! spacing depends only on `displaystyle`:
//!
//! - Every cell holds a strut as in TeX, `0.7` of its `line-height` above the baseline and `0.3`
//!   below. With `line-height: normal`, which is `1.2em`, that is `0.84em` and `0.36em`.
//! - Rows are `0.1em` apart, or `0.35em` in a table with `displaystyle="true"`, so that
//!   ordinary rows have their baselines `1.3em` or `1.55em` apart.
//! - Columns are `1em` apart, as in LaTeX's matrices. Each cell gets half of a gap as padding on
//!   either side of the boundary.
//! - There is no padding around the table. A framed table has its `framespacing` there.
//!
//! The MathML 3 attributes `rowspacing` and `columnspacing` of `<mtable>` replace the two gaps;
//! both take a list, whose last value repeats. Inline padding on an individual cell overrides the
//! defaults. `line-height` on a table, row or cell changes the strut: `0` removes it, and `1.44` is
//! that of LaTeX's `cases`. A host with a CSS engine passes the computed value in
//! [`MathComputedStyle::line_height`]. MathML Core instead pads every cell by `0.5ex 0.4em` on all sides, has no strut and
//! ignores these attributes.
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
//! - **Superscripts on accented letters.** Core uses the full height of the base, including the
//!   accent, to position a superscript. Like TeX, formel ignores the height of a single-glyph
//!   top accent on a letter, so the two exponents in `a^2 \hat{a}^2` sit at the same height.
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
//! ## 6. Breaking inline math in a paragraph
//!
//! Use [`prepare_math`](super::prepare_math) instead of `layout_math` to let the paragraph
//! breaker choose where an equation continues on another line. Keep one prepared equation per
//! logical root. Preparation measures foreign content but does not call `set_layout`.
//!
//! ```
//! use formel::host::{MathLayoutHost, BreakClass, prepare_math};
//! use std::collections::HashMap;
//!
//! fn example<T: MathLayoutHost>(host: &mut T, root: T::NodeId) {
//!     let math = prepare_math(host, root);
//!     // Example host decision: take just the first relation, skipping binary breaks.
//!     let mut start = 0;
//!     let cut = math.breakpoints().iter().find(|b| b.class == BreakClass::Relation);
//!     for end in cut.map(|b| b.cursor).into_iter().chain([math.runs()]) {
//!         let width = math.width(start..end).unwrap();
//!         let mut layouts = HashMap::new();
//!         let line = math.layout(start..end, |id, layout| {
//!             layouts.insert(id, layout);
//!         }).unwrap();
//!         assert_eq!(width, line.size.width);
//!         // Place the root at the line baseline minus line.baseline. Walk the
//!         // original tree using this line's map only, skipping absent subtrees.
//!         start = end;
//!     }
//! }
//! ```
//!
//! - For `a+b=c`, the three runs are `a+`, `b=` and `c`. `width(0..2)` includes the
//!   dictionary space after `+`, but not after `=`. Explicit operator spacing and `mspace`
//!   survive. Use `width` (constant time) rather than summing isolated runs, or insert each
//!   breakpoint's `discarded_space()` as glue. `measure` also computes ink and vertical
//!   metrics, scanning the selected row children without shaping or allocating.
//! - The host assigns penalties (normally prefer a relation to a binary operator), enforces
//!   `Newline` where wrapping is enabled and chooses boundaries together with the prose.
//!   `0..math.runs()` always gives the original layout, even with hints. Use it for `nowrap`
//!   or if the host knows of decorations or writing modes not represented by the math style.
//!   An overwide indivisible run overflows; do not retry it indefinitely.
//! - Each `layout` emits original node IDs, including the root and transparent ancestors.
//!   Keep the maps separate. These are visual fragments of one equation, not new source nodes.
//!
//! ### Supported subset
//!
//! Only the outer left-to-right row breaks, through undecorated `math`, `semantics` (first
//! child) and `mrow` wrappers. Groups, scripts, fractions, tables and radicals stay intact.
//! Unmatched or ambiguous fences, negative advances, and stretching that depends on a different
//! run disable splitting. Paired parentheses, brackets, braces, angle brackets, floors and
//! ceilings keep their contents together.
//!
//! The initial policy breaks **after** complete infix operators with operands on both sides.
//! Rather than importing all Unicode MathClass B/R entries, it opts in these common operators:
//! binary `+ - − ± ∓ * × ÷ ⋅ ∗ ∘ ⊕ ⊗ ∪ ∩ ∧ ∨` and relations
//! `= ≠ < > ≤ ≥ ≡ ≈ ≃ ≅ ∼ ∝ ∈ ∉ ∋ ⊂ ⊃ ⊆ ⊇ ≪ ≫`. Neither spacing nor glyph shape assigns a class.
//!
//! On eligible `mo` elements, `linebreak="nobreak"` removes the opportunity; `goodbreak`,
//! `badbreak` and `newline` report preferences. These three requests can also mark an
//! `mspace` between operands with no width, height or depth attributes. Hints do not split
//! atomic structures. `infixlinebreakstyle` on the wrapper chain supplies the placement unless
//! overridden on `mo`. `before` and `duplicate` suppress the opportunity rather than moving
//! or duplicating content. Indentation, visible multiplication at a break and standalone
//! multiline layout are not implemented.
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
//! [`MathComputedStyle::line_height`]: super::MathComputedStyle::line_height
