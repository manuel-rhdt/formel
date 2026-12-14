//! Optional line-breaking information for a single horizontal equation.
use super::{Content, Ctx, Emitter, Engine, LBox, StretchSize, operator::OperatorProperties};
use crate::host::{
    Direction, Form, MathElement, MathLayoutHost, NodeKind, NodeLayout, Point, Size,
};
use crate::mathmlparser::Flags;
use std::ops::Range;

/// Mathematical preference, not a numerical paragraph penalty. Prefer relations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BreakClass {
    Relation,
    Binary,
    /// A dimensionless `mspace` with an explicit break request.
    Space,
}

/// Author intent, independent of the host's wrapping policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BreakPreference {
    Auto,
    Good,
    Bad,
    Newline,
}

/// An opportunity immediately after a complete row child (including scripts).
#[derive(Clone, Copy, Debug)]
pub struct Breakpoint<Id> {
    /// Number of runs preceding this boundary. Use as a range endpoint.
    pub cursor: usize,
    /// Outermost embellished operator or explicit `mspace`.
    pub node: Id,
    pub class: BreakClass,
    pub preference: BreakPreference,
    // Row coordinates on either side of discardable glue.
    index: usize,
    end: f32,
    next: f32,
}

impl<Id> Breakpoint<Id> {
    /// Glue present between adjacent runs only when they share a line.
    pub fn discarded_space(&self) -> f32 {
        self.next - self.end
    }
}

/// Line box and horizontal ink bounds in the same units as [`NodeLayout`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FragmentMetrics {
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
    pub ink_left: f32,
    pub ink_width: f32,
}

/// A shaped equation. A run is the indivisible interval between two legal
/// boundaries. All methods use half-open ranges of runs, not text offsets.
#[derive(Debug)]
pub struct PreparedMath<Id> {
    root: LBox<Id>,
    wrappers: Vec<Id>,
    points: Vec<Breakpoint<Id>>,
}

pub(super) struct Discovery<Id> {
    pub row: Id,
    after: bool,
    pub points: Vec<Breakpoint<Id>>,
}

/// Shape once, without calling `set_layout`. Foreign content is measured as in
/// [`super::layout_math`]. The result owns its geometry and does not borrow the host.
/// Use [`PreparedMath::layout`] for each selected interval, or `0..math.runs()`
/// for exactly the ordinary layout (e.g. under `white-space: nowrap`).
pub fn prepare_math<T: MathLayoutHost>(tree: &mut T, root: T::NodeId) -> PreparedMath<T::NodeId> {
    let mut wrappers = Vec::new();
    let mut row = root;
    let mut after = true;
    let breaks = loop {
        let style = tree.style(row);
        if style.direction != Direction::Ltr
            || !style.padding.is_zero()
            || !style.border.is_zero()
            || (row != root && !style.margin.is_zero())
            || tree.attribute(row, "mathbackground").is_some()
        {
            break None;
        }
        let NodeKind::Math(
            element @ (MathElement::Math | MathElement::Mrow | MathElement::Semantics),
        ) = tree.kind(row)
        else {
            break None;
        };
        if let Some(style) = tree.attribute(row, "infixlinebreakstyle") {
            after = style.trim().eq_ignore_ascii_case("after");
        }
        wrappers.push(row);
        let mut children = tree.children(row);
        let Some(first) = children.next() else {
            break None;
        };
        if element != MathElement::Semantics && children.next().is_some() {
            break Some(Discovery {
                row,
                after,
                points: Vec::new(),
            });
        }
        row = first;
    };
    let mut engine = Engine {
        tree,
        breaks,
        in_flat_relayout: false,
    };
    let root = engine.layout_node_with_margin(root, Ctx::default(), false, None);
    let points = engine.breaks.map(|d| d.points).unwrap_or_default();
    PreparedMath {
        root,
        wrappers,
        points,
    }
}

impl<Id: Copy> PreparedMath<Id> {
    /// Ordered, interior opportunities only. Empty for atomic fallback.
    pub fn breakpoints(&self) -> &[Breakpoint<Id>] {
        &self.points
    }
    /// Number of indivisible runs (at least one).
    pub fn runs(&self) -> usize {
        self.points.len() + 1
    }

    fn interval(&self, range: Range<usize>) -> Option<(f32, f32)> {
        if range.is_empty() || range.end > self.runs() {
            return None;
        }
        let start = if range.start == 0 {
            0.
        } else {
            self.points[range.start - 1].next
        };
        let end = if range.end == self.runs() {
            self.root.metrics.advance
        } else {
            self.points[range.end - 1].end
        };
        Some((start, end - start))
    }

    /// Constant-time advance, retaining interior glue. Invalid or empty ranges return `None`.
    pub fn width(&self, range: Range<usize>) -> Option<f32> {
        self.interval(range).map(|(_, width)| width)
    }

    /// Original row children covered by this interval, in source order. For an
    /// atomic equation the sole item is the root. No descendants are copied.
    pub fn nodes(&self, range: Range<usize>) -> Option<impl ExactSizeIterator<Item = Id> + '_> {
        self.interval(range.clone())?;
        let boxes = if self.points.is_empty() {
            std::slice::from_ref(&self.root)
        } else {
            self.children(range)
        };
        Some(
            boxes
                .iter()
                .map(|b| b.node.expect("a row child has an owner")),
        )
    }

    // Only called for breakable rows: discovery guarantees an unadorned chain
    // of single-child wrappers down to a horizontal row of node boxes.
    fn children(&self, range: Range<usize>) -> &[LBox<Id>] {
        let mut node = &self.root;
        for _ in 1..self.wrappers.len() {
            let Content::Boxes(children) = &node.content else {
                unreachable!()
            };
            node = &children[0];
        }
        let Content::Boxes(children) = &node.content else {
            unreachable!()
        };
        let index = |cursor: usize| {
            if cursor == 0 {
                0
            } else {
                self.points[cursor - 1].index
            }
        };
        let end = if range.end == self.runs() {
            children.len()
        } else {
            index(range.end)
        };
        &children[index(range.start)..end]
    }

    /// Measure without allocating or shaping. Scans only the selected row children.
    pub fn measure(&self, range: Range<usize>) -> Option<FragmentMetrics> {
        let (x, width) = self.interval(range.clone())?;
        let m = self.root.metrics;
        if range == (0..self.runs()) {
            return Some(FragmentMetrics {
                width,
                ascent: m.ascent,
                descent: m.descent,
                ink_left: m.ink_left,
                ink_width: m.ink_width,
            });
        }
        let mut left = f32::INFINITY;
        let mut right = f32::NEG_INFINITY;
        let mut ascent = f32::NEG_INFINITY;
        let mut descent = f32::NEG_INFINITY;
        for child in self.children(range) {
            let m = child.metrics;
            let dx = child.origin.x - x;
            left = left.min(dx + m.ink_left);
            right = right.max(dx + m.ink_right());
            ascent = ascent.max(m.ascent - child.origin.y);
            descent = descent.max(m.descent + child.origin.y);
        }
        Some(FragmentMetrics {
            width,
            ascent,
            descent,
            ink_left: left,
            ink_width: right - left,
        })
    }

    /// Emit fragment-local layouts in the same child-before-parent order as
    /// [`super::layout_math`]. Store each fragment separately: the root and
    /// transparent ancestors keep their original IDs on every line. Invalid
    /// ranges return `None` without invoking the callback.
    pub fn layout(
        &self,
        range: Range<usize>,
        set_layout: impl FnMut(Id, NodeLayout),
    ) -> Option<NodeLayout> {
        let (x, _) = self.interval(range.clone())?;
        let mut emit = Emitter(set_layout);
        if range == (0..self.runs()) {
            return Some(emit.root(&self.root));
        }
        let m = self.measure(range.clone())?;
        // Translate only the owner frame. Keep descendants in their original
        // coordinate system so rounding cannot change local glyphs or rules.
        let origin = Point::new(x, -m.ascent);
        for child in self.children(range) {
            emit.emit(child, Point::ZERO, origin, &mut Vec::new(), false, false);
        }
        let layout = NodeLayout {
            size: Size::new(m.width, m.ascent + m.descent),
            baseline: m.ascent,
            ink_left: m.ink_left,
            ink_width: m.ink_width,
            ..Default::default()
        };
        for &id in self.wrappers.iter().rev() {
            (emit.0)(id, layout.clone());
        }
        Some(layout)
    }
}

// A deliberately small positive list. Dictionary spacing is not a semantic
// classification (and can be overridden); unknown and invisible operators
// have no automatic opportunity. See the host guide for the scope.
fn classify(text: &str) -> Option<BreakClass> {
    match text {
        "+" | "-" | "−" | "±" | "∓" | "*" | "×" | "÷" | "⋅" | "∗" | "∘" | "⊕" | "⊗" | "∪" | "∩"
        | "∧" | "∨" => Some(BreakClass::Binary),
        "=" | "≠" | "<" | ">" | "≤" | "≥" | "≡" | "≈" | "≃" | "≅" | "∼" | "∝" | "∈" | "∉" | "∋"
        | "⊂" | "⊃" | "⊆" | "⊇" | "≪" | "≫" => Some(BreakClass::Relation),
        _ => None,
    }
}

const FENCES: &[(&str, &str)] = &[
    ("(", ")"),
    ("[", "]"),
    ("{", "}"),
    ("⟨", "⟩"),
    ("⌊", "⌋"),
    ("⌈", "⌉"),
];

impl<T: MathLayoutHost> Engine<'_, T> {
    fn preference(&self, op: T::NodeId) -> Option<BreakPreference> {
        let style = self.tree.attribute(op, "linebreakstyle");
        let after = match style.as_deref().map(str::trim) {
            None | Some("infixlinebreakstyle") => self.breaks.as_ref()?.after,
            Some(value) => value.eq_ignore_ascii_case("after"),
        };
        if !after {
            return None;
        }
        self.hint(op)
    }

    fn hint(&self, op: T::NodeId) -> Option<BreakPreference> {
        let value = self.tree.attribute(op, "linebreak").unwrap_or_default();
        let value = value.trim();
        if value.eq_ignore_ascii_case("nobreak") {
            None
        } else if value.eq_ignore_ascii_case("goodbreak") {
            Some(BreakPreference::Good)
        } else if value.eq_ignore_ascii_case("badbreak") {
            Some(BreakPreference::Bad)
        } else if value.eq_ignore_ascii_case("newline") {
            Some(BreakPreference::Newline)
        } else {
            Some(BreakPreference::Auto)
        }
    }

    fn space_hint(&self, node: T::NodeId) -> Option<BreakPreference> {
        if self.element(node) != Some(MathElement::Mspace)
            || ["width", "height", "depth"]
                .iter()
                .any(|name| self.tree.attribute(node, name).is_some())
        {
            return None;
        }
        self.hint(node)
            .filter(|hint| *hint != BreakPreference::Auto)
    }

    pub(super) fn discover_breaks(
        &self,
        children: &[T::NodeId],
        props: &[Option<OperatorProperties>],
        boxes: &[LBox<T::NodeId>],
        ends: &[f32],
        stretch: StretchSize,
    ) -> Option<Vec<Breakpoint<T::NodeId>>> {
        let mut points = Vec::new();
        let mut fences = Vec::new();
        let mut operand = false;
        // Commit only once a right operand (possibly signed) actually arrives.
        let mut pending = None;
        for (i, &node) in children.iter().enumerate() {
            // Backtracking advances need more than two cursor coordinates.
            if boxes[i].metrics.advance < 0.
                || props[i].is_some_and(|p| p.lspace < 0. || p.rspace < 0.)
            {
                return None;
            }
            if self.is_space_like(node) {
                if operand && fences.is_empty() {
                    if let Some(preference) = self.space_hint(node) {
                        pending = Some(Breakpoint {
                            node,
                            class: BreakClass::Space,
                            preference,
                            cursor: points.len() + 1,
                            index: i + 1,
                            end: ends[i],
                            next: ends[i],
                        });
                    }
                }
                continue;
            }
            let Some(p) = props[i] else {
                if let Some(point) = pending.take() {
                    points.push(point);
                }
                operand = true;
                continue;
            };
            let op = self.core_operator(node)?;
            let text = self.tree.text(op)?;
            let text = text.as_ref();
            if let Some(&(_, close)) = FENCES.iter().find(|&&(open, _)| open == text) {
                fences.push(close);
                operand = false;
                continue;
            }
            if FENCES.iter().any(|&(_, close)| close == text) {
                if fences.pop() != Some(text) {
                    return None;
                }
                operand = true;
                continue;
            }
            let flag = |name| {
                self.tree
                    .attribute(op, name)
                    .is_some_and(|s| s.trim() == "true")
            };
            if p.flags.contains(Flags::FENCE)
                || flag("fence")
                || matches!(text, "|" | "‖" | "∣" | "∥" | "||")
            {
                return None;
            }
            if !fences.is_empty() {
                continue;
            }
            if !operand && matches!(text, "+" | "-" | "−" | "±" | "∓") {
                continue;
            }
            pending = None;
            let has_left = operand;
            operand = false;
            if !has_left
                || p.form != Form::Infix
                || p.largeop
                || p.stretchy
                || p.flags.contains(Flags::SEPARATOR)
                || flag("separator")
            {
                continue;
            }
            let Some(class) = classify(text) else {
                continue;
            };
            let Some(preference) = self.preference(op) else {
                continue;
            };
            let child = &boxes[i];
            let next = ends[i];
            let end = if p.explicit_right {
                next
            } else {
                child.origin.x + child.metrics.advance
            };
            pending = Some(Breakpoint {
                node,
                class,
                preference,
                cursor: points.len() + 1,
                index: i + 1,
                end,
                next,
            });
        }
        if !fences.is_empty() {
            return None;
        }
        stable_stretch(&points, props, boxes, stretch).then_some(points)
    }
}

fn stable_stretch<Id>(
    points: &[Breakpoint<Id>],
    props: &[Option<OperatorProperties>],
    boxes: &[LBox<Id>],
    stretch: StretchSize,
) -> bool {
    // A flat delimiter is sized against *all* non-stretchy siblings. It
    // must get that same target even if its run is isolated on a line.
    let mut start = 0;
    for end in points.iter().map(|b| b.index).chain([boxes.len()]) {
        let mut local = StretchSize::default();
        let mut stretches = false;
        for i in start..end {
            let m = boxes[i].metrics;
            if props[i].is_some_and(|p| p.stretchy) {
                stretches = true;
            } else {
                local.ascent = local.ascent.max(m.ascent);
                local.descent = local.descent.max(m.descent);
            }
        }
        if stretches && local != stretch {
            return false;
        }
        start = end;
    }
    true
}
