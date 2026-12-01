//! The space around a function application (U+2061) that has none of its own, as TeX puts it
//! around an operator name such as `\sin`.
//!
//! MathML Core gives U+2061 no space (its dictionary entry is 0/0), so `sin⁡x` is tight unless the
//! converter writes the space. math-core does (`lspace` on the U+2061, an `<mspace>` before the
//! name). pandoc writes `<mrow><mi>sin</mi><mo>⁡</mo></mrow><mi>x</mi>` and nothing else. We
//! deliberately deviate from Core: a function application without `lspace` or `rspace` gets the
//! thin spaces TeX puts between an Op atom and its neighbours. One with either attribute is left
//! as the converter wrote it.
//!
//! The neighbours are classified as TeX atoms from their markup ([`TexClass`]). TeX's rules for
//! an Op atom (The TeXbook, chapter 18, the table of inter-atom spacing): a thin space after it
//! before an Ord, Op or (except in scripts) Inner atom, and before it after an Ord, Op, Close or
//! Inner atom; none next to Open, Close (after), Punct or Rel, whose own spacing is the
//! operator's `lspace`/`rspace`. Unlike TeX, a fenced argument never gets a space, whatever the
//! size of its fences (see [`TexClass::spaced_after_name`]). A Bin atom right after an Op is a
//! unary sign (Ord) in TeX, so such an `<mo>` gets the prefix form here, which in the dictionary
//! has no space.

use super::Engine;
use crate::host::{Form, MathElement, MathLayoutHost};
use crate::mathmlparser::Flags;
use crate::mathmlparser::operator_dict;

/// The kind of atom TeX would make of an element, for the spacing next to an operator name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TexClass {
    Ord,
    Op,
    Bin,
    Rel,
    Open,
    Close,
    Punct,
    Inner,
    /// A group from an opening to a closing fence, whatever their size: `( … )` as well as
    /// `\left( … \right)`, which TeX makes an Inner atom. See [`TexClass::spaced_after_name`].
    Fenced,
    /// An explicit space (`<mspace>`): the converter has spaced this place itself.
    Space,
}

const FUNCTION_APPLICATION: &str = "\u{2061}";

impl TexClass {
    /// Whether TeX puts a thin space between an operator name and an atom of this class after it
    /// (`in_script`: in a script style, where the parenthesized entries of TeX's table are 0).
    ///
    /// One deliberate deviation from TeX: no space before a fenced argument, however large the
    /// fences. TeX has none before `(x)` but a thin space before `\left(x\right)` (an Inner atom)
    /// and before `\big(x\big)` (an Ord); `\sin(x)` and `\sin\left(\frac{a}{b}\right)` then look
    /// different for no reason of the notation.
    fn spaced_after_name(self, in_script: bool) -> bool {
        match self {
            // a Bin after an Op is a unary sign, an Ord (and gets the prefix form)
            TexClass::Ord | TexClass::Op | TexClass::Bin => true,
            TexClass::Inner => !in_script,
            _ => false,
        }
    }

    /// Whether TeX puts a thin space between an atom of this class and an operator name after it.
    fn spaced_before_name(self) -> bool {
        matches!(
            self,
            TexClass::Ord | TexClass::Op | TexClass::Close | TexClass::Inner | TexClass::Fenced
        )
    }
}

impl<'t, T: MathLayoutHost> Engine<'t, T> {
    /// The U+2061 `<mo>` that ends `node`, if `node` is a function name followed by it: the
    /// `<mo>` itself (math-core puts it between the name and the argument), the last child of a
    /// row (pandoc wraps name and U+2061 in an `<mrow>`), or that of the base of a scripted
    /// element (pandoc's `\sin^2`).
    pub(crate) fn function_application(&self, node: T::NodeId) -> Option<T::NodeId> {
        use MathElement::*;
        match self.element(node)? {
            Mo => self
                .tree
                .text(node)
                .is_some_and(|text| &*text == FUNCTION_APPLICATION)
                .then_some(node),
            Mrow | Mstyle | Mpadded | Mphantom => {
                let last = self
                    .tree
                    .children(node)
                    .filter(|&child| !self.is_space_like(child))
                    .last()?;
                self.function_application(last)
            }
            Msub | Msup | Msubsup | Munder | Mover | Munderover | Mmultiscripts => {
                self.function_application(self.tree.children(node).next()?)
            }
            _ => None,
        }
    }

    /// Whether the function application `apply` (a U+2061 `<mo>`) is spaced by us: it has neither
    /// `lspace` nor `rspace`.
    fn spaced_implicitly(&self, apply: T::NodeId) -> bool {
        let overrides = self.tree.operator_overrides(apply);
        overrides.lspace.is_none() && overrides.rspace.is_none()
    }

    /// The function application without spacing of its own that the child `index` of a row
    /// follows directly, if any.
    pub(crate) fn follows_implicit_function_application(
        &self,
        children: &[T::NodeId],
        index: usize,
    ) -> bool {
        index
            .checked_sub(1)
            .and_then(|previous| self.function_application(children[previous]))
            .is_some_and(|apply| self.spaced_implicitly(apply))
    }

    /// The space to add before each child of a row, around function applications that have no
    /// `lspace`/`rspace` (see the module documentation).
    pub(crate) fn function_application_spaces(&self, children: &[T::NodeId]) -> Vec<f32> {
        let mut before = vec![0.0f32; children.len()];
        for (i, &child) in children.iter().enumerate() {
            let Some(apply) = self.function_application(child) else {
                continue;
            };
            if !self.spaced_implicitly(apply) {
                continue;
            }
            let style = self.tree.style(apply);
            let thin = 3.0 / 18.0 * style.font_size;
            let in_script = style.math_depth > 0;
            // after the name (and its scripts)
            if let Some(&next) = children.get(i + 1) {
                if self.tex_class(next).spaced_after_name(in_script) {
                    before[i + 1] = before[i + 1].max(thin);
                }
            }
            // before the name: a lone U+2061 follows it, else the child is the name
            let name = if apply == child {
                i.checked_sub(1)
            } else {
                Some(i)
            };
            if let Some(previous) = name.and_then(|name| name.checked_sub(1)) {
                if self.tex_class(children[previous]).spaced_before_name() {
                    let name = name.expect("there is a child before the name");
                    before[name] = before[name].max(thin);
                }
            }
        }
        before
    }

    /// The atom TeX would make of `node` (see [`TexClass`]).
    pub(crate) fn tex_class(&self, node: T::NodeId) -> TexClass {
        use MathElement::*;
        let Some(element) = self.element(node) else {
            return TexClass::Ord;
        };
        match element {
            Mspace => TexClass::Space,
            Mo => self.operator_tex_class(node),
            Mrow | Mstyle | Mpadded | Mphantom => {
                if self.function_application(node).is_some() {
                    return TexClass::Op;
                }
                let in_flow: Vec<_> = self
                    .tree
                    .children(node)
                    .filter(|&child| !self.is_space_like(child))
                    .collect();
                match in_flow.as_slice() {
                    [] if self.tree.children(node).next().is_some() => TexClass::Space,
                    [only] => self.tex_class(*only),
                    [first, .., last]
                        if self.tex_class(*first) == TexClass::Open
                            && self.tex_class(*last) == TexClass::Close =>
                    {
                        TexClass::Fenced
                    }
                    [first, ..] if self.tex_class(*first) == TexClass::Open => TexClass::Open,
                    _ => TexClass::Ord,
                }
            }
            Msub | Msup | Msubsup | Munder | Mover | Munderover | Mmultiscripts | Semantics => self
                .tree
                .children(node)
                .next()
                .map_or(TexClass::Ord, |base| self.tex_class(base)),
            Mfrac => TexClass::Inner,
            _ => TexClass::Ord,
        }
    }

    fn operator_tex_class(&self, op: T::NodeId) -> TexClass {
        let Some(text) = self.tree.text(op) else {
            return TexClass::Ord;
        };
        let mut chars = text.chars();
        let (Some(c), None) = (chars.next(), chars.next()) else {
            // a multi-letter operator is a name such as `lim`
            return TexClass::Op;
        };
        if &*text == FUNCTION_APPLICATION {
            return TexClass::Op;
        }
        // `|` and `‖` are Ord in TeX unless made fences with \left/\right
        if matches!(c, '|' | '\u{2016}') {
            return TexClass::Ord;
        }
        let entry = |form| operator_dict::find_entry(c, form).filter(|entry| entry.form == form);
        let explicit_form = self.tree.operator_overrides(op).form;
        let prefix = entry(Form::Prefix);
        if prefix.is_some_and(|e| e.flags.intersects(Flags::LARGEOP | Flags::MOVABLE_LIMITS)) {
            return TexClass::Op;
        }
        let is_fence =
            |e: Option<operator_dict::Entry>| e.is_some_and(|e| e.flags.contains(Flags::FENCE));
        match explicit_form {
            Some(Form::Prefix) if is_fence(prefix) => return TexClass::Open,
            Some(Form::Postfix) if is_fence(entry(Form::Postfix)) => return TexClass::Close,
            None if is_fence(prefix) => return TexClass::Open,
            None if is_fence(entry(Form::Postfix)) => return TexClass::Close,
            _ => {}
        }
        match operator_dict::find_entry(c, Form::Infix) {
            Some(e) if e.lspace >= 5 => TexClass::Rel,
            Some(e) if e.lspace >= 4 => TexClass::Bin,
            Some(e) if e.lspace == 0 && e.rspace > 0 => TexClass::Punct,
            _ => TexClass::Ord,
        }
    }
}
