use super::*;
use MathElement::*;
use formel::host::{BreakClass::*, prepare_math};

fn formula(s: &str) -> (Doc, Vec<Id>) {
    let mut d = Doc::new();
    let ids = s
        .chars()
        .map(|c| d.tok(if c.is_alphabetic() { Mi } else { Mo }, &c.to_string()))
        .collect();
    (d, ids)
}

#[test]
fn host_selects_only_the_relation() {
    let (mut doc, ids) = formula("a+b=c+d");
    let row = doc.el(Mrow, &ids);
    let semantics = doc.el(Semantics, &[row]);
    let root = doc.el(Math, &[semantics]);
    let original = doc.run(root);
    let math = prepare_math(&mut doc, root);
    assert_eq!(
        math.breakpoints()
            .iter()
            .map(|b| (b.node, b.class))
            .collect::<Vec<_>>(),
        [(ids[1], Binary), (ids[3], Relation), (ids[5], Binary)]
    );
    assert_eq!(math.runs(), 4);
    let mut all = HashMap::new();
    assert_eq!(
        math.layout(0..4, |id, l| {
            all.insert(id, l);
        })
        .unwrap(),
        original
    );
    assert_eq!(all, doc.layouts);
    let mut left = HashMap::new();
    let first = math
        .layout(0..2, |id, l| {
            left.insert(id, l);
        })
        .unwrap();
    assert_eq!(first.size.width, math.width(0..2).unwrap());
    assert_close(
        first.size.width,
        doc.layout(ids[3]).location.x + doc.layout(ids[3]).size.width,
    );
    assert!(left.contains_key(&ids[3]) && !left.contains_key(&ids[4]));
    let mut right = HashMap::new();
    let second = math
        .layout(2..4, |id, l| {
            right.insert(id, l);
        })
        .unwrap();
    assert_eq!(second.size.width, math.width(2..4).unwrap());
    assert_close(right[&ids[4]].location.x, 0.);
    assert!(first.size.width + second.size.width < original.size.width);
    assert_eq!(right[&ids[4]].fragments, doc.layout(ids[4]).fragments);
    assert!(math.width(1..1).is_none() && math.width(0..5).is_none());
}

#[test]
fn operand_context_and_balanced_fences() {
    for (s, expected) in [
        ("a-b", vec![1]),
        ("a=-b", vec![1]),
        ("a+−b", vec![1]),
        ("−a≤b×c", vec![2, 4]),
        ("a+(b+c)", vec![1]),
        ("a+(b+[c+d])", vec![1]),
        ("(a+b)=c", vec![5]),
        ("a+b)", vec![]),
        ("a+(b]", vec![]),
        ("a+|b+c|", vec![]),
        ("a⁢b⁡c☃d", vec![]),
        ("a,−b", vec![]),
        ("a+=b", vec![]),
        ("a+−", vec![]),
    ] {
        let (mut d, ids) = formula(s);
        let root = d.el(Math, &ids);
        assert_eq!(
            prepare_math(&mut d, root)
                .breakpoints()
                .iter()
                .map(|b| b.node)
                .collect::<Vec<_>>(),
            expected,
            "{s}"
        );
    }
}

#[test]
fn restrictions_and_author_preferences() {
    use formel::host::BreakPreference::*;
    for (key, value) in [
        ("form", "prefix"),
        ("form", "postfix"),
        ("linebreak", "nobreak"),
        ("linebreakstyle", "before"),
        ("linebreakstyle", "duplicate"),
        ("separator", "true"),
        ("fence", "true"),
        ("stretchy", "true"),
        ("largeop", "true"),
    ] {
        let (mut d, ids) = formula("a+b");
        let root = d.el(Math, &ids);
        d.set_attr(ids[1], key, value);
        assert_eq!(prepare_math(&mut d, root).runs(), 1, "{key}={value}");
    }
    let (mut d, ids) = formula("a+b=c+d");
    let root = d.el(Math, &ids);
    for (i, v) in [(1, "goodbreak"), (3, "newline"), (5, "badbreak")] {
        d.set_attr(ids[i], "linebreak", v);
    }
    assert_eq!(
        prepare_math(&mut d, root)
            .breakpoints()
            .iter()
            .map(|b| b.preference)
            .collect::<Vec<_>>(),
        [Good, Newline, Bad]
    );
}

#[test]
fn unsupported_geometry_stays_atomic() {
    use formel::host::Direction;
    let (mut d, ids) = formula("a+b");
    for element in [Mstyle, Mpadded, Mphantom, Menclose, Msqrt] {
        let group = d.el(element, &ids);
        let root = d.el(Math, &[group]);
        assert_eq!(prepare_math(&mut d, root).runs(), 1);
    }
    let row = d.el(Mrow, &ids);
    let root = d.el(Math, &[row]);
    d.style_mut(row).padding.left = 1.;
    assert_eq!(prepare_math(&mut d, root).runs(), 1);
    d.style_mut(row).padding.left = 0.;
    d.style_mut(root).direction = Direction::Rtl;
    assert_eq!(prepare_math(&mut d, root).runs(), 1);
    d.style_mut(root).direction = Direction::Ltr;
    d.set_attr(row, "mathbackground", "red");
    assert_eq!(prepare_math(&mut d, root).runs(), 1);
    let (mut d, ids) = formula("a+(b+c)");
    let root = d.el(Math, &ids);
    d.style_mut(ids[0]).font_size = 200.;
    assert_eq!(prepare_math(&mut d, root).runs(), 1);
    let (mut d, ids) = formula("a+b");
    let root = d.el(Math, &ids);
    d.set_attr(ids[1], "rspace", "-100em");
    assert_eq!(prepare_math(&mut d, root).runs(), 1);
}

#[test]
fn inherited_placement_and_case_insensitive_hints() {
    let (mut d, ids) = formula("a+b=c");
    let root = d.el(Math, &ids);
    d.set_attr(root, "infixlinebreakstyle", "before");
    d.set_attr(ids[3], "linebreakstyle", "after");
    let math = prepare_math(&mut d, root);
    assert_eq!(math.runs(), 2);
    assert_eq!(math.breakpoints()[0].node, ids[3]);
    d.set_attr(ids[3], "linebreak", " NoBreak ");
    assert_eq!(prepare_math(&mut d, root).runs(), 1);
}

#[test]
fn embellished_operator_and_fraction_stay_whole() {
    let (mut d, ids) = formula("𝑓=x+y");
    let script = d.tok(Mn, "2");
    let eq = d.el(Msup, &[ids[1], script]);
    let sum = d.el(Mrow, &ids[2..]);
    let den = d.tok(Mi, "abc");
    let frac = d.el(Mfrac, &[sum, den]);
    let radical = d.el(Msqrt, &[frac]);
    let space = d.el(Mspace, &[]);
    d.set_attr(space, "width", "0.5em");
    d.set_attr(ids[1], "rspace", "0.25em");
    d.set_attr(ids[1], "lspace", "0em");
    let root = d.el(Math, &[ids[0], eq, space, radical]);
    let original = d.run(root);
    let math = prepare_math(&mut d, root);
    assert_eq!(math.runs(), 2);
    assert_eq!(math.breakpoints()[0].node, eq);
    let mut left = HashMap::new();
    let mut right = HashMap::new();
    let a = math
        .layout(0..1, |id, l| {
            left.insert(id, l);
        })
        .unwrap();
    let b = math
        .layout(1..2, |id, l| {
            right.insert(id, l);
        })
        .unwrap();
    assert!(left.contains_key(&script) && !right.contains_key(&script));
    assert_close(
        a.size.width,
        left[&eq].location.x + left[&eq].size.width + 5.,
    );
    assert_close(a.size.width + b.size.width, original.size.width);
    assert_close(right[&radical].location.x, 10.);
    assert_close(
        b.baseline,
        right[&radical].location.y + right[&radical].baseline,
    );
    assert!(a.size.height < b.size.height, "{a:?}, {b:?}");
    for id in [radical, frac] {
        assert!(
            right[&id]
                .fragments
                .iter()
                .any(|f| matches!(f, Fragment::Rule(_))),
            "{:?}",
            right[&id]
        );
    }
    for id in [frac, sum, den, ids[2], ids[3], ids[4]] {
        assert_eq!(right[&id], *d.layout(id));
    }
    assert!(
        right[&den]
            .fragments
            .iter()
            .any(|f| matches!(f,Fragment::Glyphs{glyphs,..} if glyphs.iter().any(|g|g.cluster>0)))
    );
    d.set_attr(ids[1], "linebreak", "nobreak");
    assert_eq!(prepare_math(&mut d, root).runs(), 1);
}

#[test]
fn explicit_space_breaks_are_not_automatic_token_boundaries() {
    use formel::host::{BreakClass, BreakPreference};
    let (mut d, ids) = formula("ab");
    let space = d.el(Mspace, &[]);
    let root = d.el(Math, &[ids[0], space, ids[1]]);
    for value in ["auto", "nobreak"] {
        d.set_attr(space, "linebreak", value);
        assert_eq!(prepare_math(&mut d, root).runs(), 1);
    }
    d.set_attr(space, "linebreak", "newline");
    let math = prepare_math(&mut d, root);
    let point = &math.breakpoints()[0];
    assert_eq!(point.class, BreakClass::Space);
    assert_eq!(point.preference, BreakPreference::Newline);
    assert_close(
        math.width(0..1).unwrap() + math.width(1..2).unwrap(),
        math.width(0..2).unwrap(),
    );
    d.set_attr(space, "width", "0em");
    assert_eq!(prepare_math(&mut d, root).runs(), 1);
}

#[test]
fn every_interval_of_a_long_equation_has_consistent_metrics() {
    let (mut d, ids) = formula(&format!("{}f", "𝑓+g=".repeat(32)));
    let root = d.el(Math, &ids);
    let original = d.run(root);
    let math = prepare_math(&mut d, root);
    assert_eq!(math.runs(), 65);
    assert_eq!(math.width(0..math.runs()), Some(original.size.width));
    for (i, b) in math.breakpoints().iter().enumerate() {
        assert_eq!(b.cursor, i + 1);
        assert_eq!(b.node, ids[2 * i + 1]);
    }
    for start in 0..math.runs() {
        for end in start + 1..=math.runs() {
            let range = start..end;
            let m = math.measure(range.clone()).unwrap();
            let mut emitted = Vec::new();
            let line = math
                .layout(range.clone(), |id, _| emitted.push(id))
                .unwrap();
            assert_eq!(math.width(range), Some(line.size.width));
            assert_eq!(m.width, line.size.width);
            assert_eq!(m.ascent, line.baseline);
            assert_eq!(m.ascent + m.descent, line.size.height);
            assert_eq!((m.ink_left, m.ink_width), (line.ink_left, line.ink_width));
            assert_eq!(emitted.pop(), Some(root));
            assert_eq!(emitted, ids[2 * start..(2 * end).min(ids.len())]);
        }
    }
}

#[test]
fn paragraph_can_pack_runs_without_shaping_again() {
    // As in umbruch#211, the available width includes prose. Exercise a
    // very narrow slot too: a single unbreakable run must still advance.
    let (mut d, mut ids) = formula(&"x+".repeat(2048));
    let foreign = d.foreign(40., 12., 6.);
    ids.push(foreign);
    let root = d.el(Math, &ids);
    let math = prepare_math(&mut d, root);
    assert!(d.set_layout_calls.is_empty());
    assert_eq!(math.runs(), 2049);
    let mut start = 0;
    let mut painted = Vec::new();
    while start < math.runs() {
        let available = if start == 0 { 1. } else { 150. };
        let mut end = start + 1;
        while end < math.runs() && math.width(start..end + 1).unwrap() <= available {
            end += 1;
        }
        let nodes: Vec<_> = math.nodes(start..end).unwrap().collect();
        let line = math
            .layout(start..end, |id, _| {
                if id != root {
                    painted.push(id)
                }
            })
            .unwrap();
        assert!(painted.ends_with(&nodes));
        assert!(line.size.width <= available || end == start + 1);
        start = end;
    }
    assert_eq!(painted, ids);
    for b in math.breakpoints() {
        let i = b.cursor;
        let joined = math.width(i - 1..i + 1).unwrap();
        assert_close(
            joined,
            math.width(i - 1..i).unwrap() + b.discarded_space() + math.width(i..i + 1).unwrap(),
        );
    }
}
