//! A retained engine against a new engine per call (the behaviour before
//! retention), over random trees and random edits.

use super::*;

/// Small deterministic generator (xorshift64*).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 11
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
}

struct Gen {
    rng: Rng,
    next_id: u64,
}

impl Gen {
    fn id(&mut self) -> NodeId {
        self.next_id += 1;
        NodeId::new(self.next_id)
    }

    fn length(&mut self) -> Length {
        match self.rng.below(5) {
            0 | 1 => Length::Auto,
            2 => Length::Px(self.rng.pick(&[0.0, 12.0, 30.5, 80.0, 400.0])),
            3 => Length::Percent(self.rng.pick(&[0.25, 0.5, 1.0])),
            _ => Length::Px(self.rng.pick(&[8.0, 44.0])),
        }
    }

    fn spec(&mut self) -> TextMeasureSpec {
        TextMeasureSpec {
            text: self
                .rng
                .pick(&[
                    "Label",
                    "A longer label that wraps",
                    "第一行 第二行",
                    "",
                    "x",
                ])
                .into(),
            font_size: self.rng.pick(&[12.0, 16.0]),
            line_height: self.rng.pick(&[0.0, 20.0]),
            wrap: self.rng.pick(&[
                TextWrapMode::None,
                TextWrapMode::Word,
                TextWrapMode::Character,
            ]),
            max_lines: self.rng.pick(&[None, Some(1), Some(2)]),
        }
    }

    fn style(&mut self, kind: LayoutKind) -> LayoutStyle {
        let mut style = LayoutStyle {
            kind,
            width: self.length(),
            height: self.length(),
            padding: Edges::all(self.rng.pick(&[0.0, 4.0, 10.5])),
            gap: self.rng.pick(&[0.0, 6.0]),
            justify_content: self.rng.pick(&[
                JustifyContent::Start,
                JustifyContent::Center,
                JustifyContent::SpaceBetween,
            ]),
            align_items: self.rng.pick(&[
                AlignItems::Start,
                AlignItems::Center,
                AlignItems::Stretch,
            ]),
            flex_wrap: self.rng.chance(20),
            flex_grow: self.rng.pick(&[0.0, 0.0, 1.0]),
            flex_shrink: self.rng.pick(&[0.0, 1.0]),
            overflow: self.rng.pick(&[
                Overflow::Visible,
                Overflow::Visible,
                Overflow::Clip,
                Overflow::Scroll,
            ]),
            text_align: self.rng.pick(&[None, Some(TextAlign::Center)]),
            ..LayoutStyle::default()
        };
        if self.rng.chance(8) {
            style.max_width = HIDDEN_MAX_WIDTH;
        }
        style
    }

    fn node(&mut self, depth: usize) -> LayoutNode {
        let id = self.id();
        if depth == 0 || self.rng.chance(35) {
            if self.rng.chance(60) {
                let style = self.style(LayoutKind::Leaf);
                let spec = self.spec();
                return LayoutNode::text_leaf(id, style, spec);
            }
            let style = self.style(LayoutKind::Leaf);
            return LayoutNode::leaf(id, style);
        }
        let kind = self.rng.pick(&[
            LayoutKind::Row,
            LayoutKind::Column,
            LayoutKind::Column,
            LayoutKind::Stack,
        ]);
        let style = self.style(kind);
        let count = 1 + self.rng.below(4);
        let children = (0..count).map(|_| self.node(depth - 1)).collect();
        LayoutNode::container(id, style, children)
    }
}

fn count(node: &LayoutNode) -> usize {
    1 + node.children.iter().map(count).sum::<usize>()
}

/// The node at preorder position `index`.
fn node_at(node: &mut LayoutNode, index: usize) -> &mut LayoutNode {
    if index == 0 {
        return node;
    }
    let mut rest = index - 1;
    for child in &mut node.children {
        let size = count(child);
        if rest < size {
            return node_at(child, rest);
        }
        rest -= size;
    }
    panic!("index outside the tree")
}

/// Apply one random edit. Returns a short label for failure messages.
fn edit(generator: &mut Gen, root: &mut LayoutNode) -> &'static str {
    let total = count(root);
    let index = generator.rng.below(total);
    match generator.rng.below(10) {
        0 => {
            let kind = node_at(root, index).style.kind;
            node_at(root, index).style = generator.style(kind);
            "restyle"
        }
        1 => {
            let node = node_at(root, index);
            node.style.width = Length::Px(17.0 + index as f32);
            "resize"
        }
        2 => {
            let spec = generator.spec();
            let node = node_at(root, index);
            if node.children.is_empty() {
                node.measure = Some(spec);
            }
            "text"
        }
        3 => {
            let node = node_at(root, index);
            node.children.reverse();
            if node.children.len() > 1 {
                node.children.rotate_left(1);
            }
            "reorder"
        }
        4 => {
            let node = node_at(root, index);
            if !node.children.is_empty() {
                let at = index % node.children.len();
                node.children.remove(at);
            }
            "remove"
        }
        5 => {
            let fresh = generator.node(2);
            let node = node_at(root, index);
            if node.style.kind != LayoutKind::Leaf {
                node.children.push(fresh);
            }
            "insert"
        }
        6 => {
            // Move a subtree under another node (not one of its descendants).
            let source = node_at(root, index);
            if source.children.is_empty() {
                return "move (none)";
            }
            let moved = source.children.remove(0);
            let remaining = count(root);
            let target = generator.rng.below(remaining);
            let node = node_at(root, target);
            if node.style.kind == LayoutKind::Leaf {
                node_at(root, 0).children.push(moved);
            } else {
                node.children.insert(0, moved);
            }
            "move"
        }
        7 => {
            let node = node_at(root, index);
            node.style.max_width = if node.style.max_width == HIDDEN_MAX_WIDTH {
                Length::Auto
            } else {
                HIDDEN_MAX_WIDTH
            };
            "toggle hidden"
        }
        8 => {
            let node = node_at(root, index);
            node.style.kind = match node.style.kind {
                LayoutKind::Row => LayoutKind::Stack,
                LayoutKind::Stack => LayoutKind::Column,
                LayoutKind::Column => LayoutKind::Row,
                LayoutKind::Leaf => LayoutKind::Leaf,
            };
            "kind"
        }
        _ => "none",
    }
}

/// A measuring environment other than the host fonts: the Gallery's bundled
/// Noto Sans when the repository has it, else no font at all (every text shapes
/// to an empty layout).
fn other_fonts() -> FontSystem {
    let noto = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/acme-gallery/tests/fonts/NotoSans-Regular.ttf"
    ));
    FontSystem::with_fonts(noto.ok())
}

/// The inputs of one layout call besides the tree.
struct Call {
    viewport: (f32, f32),
    with_text: bool,
    scale: f32,
    /// Which of the two font systems measures.
    fonts: usize,
}

/// Change one thing between two calls. Returns a short label for failure
/// messages.
fn change(
    generator: &mut Gen,
    root: &mut LayoutNode,
    call: &mut Call,
    fonts: &mut [FontSystem; 2],
) -> &'static str {
    match generator.rng.below(16) {
        0 => {
            call.fonts = 1 - call.fonts;
            "font system"
        }
        1 => {
            let family = generator
                .rng
                .pick(&[None, Some("serif"), Some("monospace")]);
            fonts[call.fonts].set_default_family(family);
            "default family"
        }
        2 => {
            call.with_text = !call.with_text;
            "compute/compute_with_text"
        }
        3 => {
            call.viewport = generator.rng.pick(&[
                (400.0, 300.0),
                (233.5, 900.0),
                (1024.0, 90.0),
                (120.0, 640.0),
            ]);
            "viewport"
        }
        4 => {
            call.scale = generator.rng.pick(&[1.0, 1.25, 2.0]);
            "scale"
        }
        5 | 6 => "nothing",
        _ => edit(generator, root),
    }
}

#[test]
fn retained_engine_matches_a_new_engine_every_call() {
    let mut fonts = [FontSystem::new(), other_fonts()];
    for seed in 1..=24u64 {
        let mut generator = Gen {
            rng: Rng(0x9e37_79b9_7f4a_7c15 ^ seed),
            next_id: 0,
        };
        let mut root = generator.node(4);
        let mut engine = LayoutEngine::new();
        let mut call = Call {
            viewport: (400.0, 300.0),
            with_text: true,
            scale: 1.0,
            fonts: 0,
        };
        for step in 0..100 {
            let mut what = "first";
            if step > 0 {
                what = change(&mut generator, &mut root, &mut call, &mut fonts);
                if generator.rng.chance(20) {
                    change(&mut generator, &mut root, &mut call, &mut fonts);
                }
            }
            let Call {
                viewport,
                with_text,
                scale,
                fonts: index,
            } = call;
            let measuring = &mut fonts[index];
            let (retained, fresh) = if with_text {
                (
                    engine.compute_with_text(&root, viewport, measuring, scale),
                    LayoutEngine::new().compute_with_text(&root, viewport, measuring, scale),
                )
            } else {
                (
                    engine.compute(&root, viewport),
                    LayoutEngine::new().compute(&root, viewport),
                )
            };
            let (retained, fresh) = (
                retained.expect("retained layout"),
                fresh.expect("fresh layout"),
            );
            assert!(
                retained == fresh,
                "seed {seed}, step {step} ({what}, text {with_text}, fonts {index}, \
                 scale {scale}, {viewport:?}):\nretained {retained:?}\nfresh {fresh:?}"
            );
            assert_eq!(
                engine.retained.node_count(),
                count(&root),
                "seed {seed}, step {step}: removed nodes must leave the Taffy tree"
            );
        }
    }
}

#[test]
fn a_duplicate_id_error_resets_and_the_next_call_recovers() {
    let leaf = |id| LayoutNode::leaf(NodeId::new(id), LayoutStyle::default());
    let good = LayoutNode::container(
        NodeId::new(1),
        LayoutStyle::column(),
        vec![leaf(2), leaf(3)],
    );
    let bad = LayoutNode::container(
        NodeId::new(1),
        LayoutStyle::column(),
        vec![leaf(2), leaf(2)],
    );
    let mut engine = LayoutEngine::new();
    let first = engine.compute(&good, (100.0, 100.0)).expect("layout");
    assert!(matches!(
        engine.compute(&bad, (100.0, 100.0)),
        Err(LayoutError::DuplicateId(id)) if id == NodeId::new(2)
    ));
    assert_eq!(
        engine.compute(&good, (100.0, 100.0)).expect("layout"),
        first
    );
    assert_eq!(engine.retained.node_count(), 3);
}

#[test]
fn an_unchanged_tree_keeps_every_taffy_node() {
    let mut generator = Gen {
        rng: Rng(42),
        next_id: 0,
    };
    let root = generator.node(4);
    let mut engine = LayoutEngine::new();
    let first = engine.compute(&root, (400.0, 300.0)).expect("layout");
    let nodes: Vec<_> = engine.retained.taffy_ids();
    let again = engine.compute(&root, (400.0, 300.0)).expect("layout");
    assert_eq!(first, again);
    assert_eq!(engine.retained.taffy_ids(), nodes, "no node was rebuilt");
}

/// Hiding and showing a node changes its ancestors' layout. Taffy stops
/// dirty propagation at an empty cache; this guards against a hidden node's
/// cache staying empty while its ancestors keep theirs.
#[test]
fn showing_a_hidden_node_relayouts_its_ancestors() {
    let sized = |id, height: f32| {
        LayoutNode::leaf(
            NodeId::new(id),
            LayoutStyle {
                height: Length::px(height),
                ..LayoutStyle::default()
            },
        )
    };
    let tree = |hidden: bool| {
        let mut first = sized(3, 20.0);
        if hidden {
            first.style.max_width = HIDDEN_MAX_WIDTH;
        }
        let inner = LayoutNode::container(
            NodeId::new(2),
            LayoutStyle::column(),
            vec![first, sized(4, 10.0)],
        );
        LayoutNode::container(
            NodeId::new(1),
            LayoutStyle::column(),
            vec![inner, sized(5, 5.0)],
        )
    };
    let mut engine = LayoutEngine::new();
    for hidden in [false, true, false, true, false] {
        let retained = engine
            .compute(&tree(hidden), (100.0, 100.0))
            .expect("layout");
        let fresh = LayoutEngine::new()
            .compute(&tree(hidden), (100.0, 100.0))
            .expect("layout");
        assert_eq!(retained, fresh, "hidden {hidden}");
    }
}

/// Taffy stops dirty propagation at an empty cache, and the nodes below a
/// hidden node have one, so a subtree moved down there is not laid out again.
/// It must still report no size.
#[test]
fn a_subtree_moved_into_a_hidden_node_has_no_size() {
    let sized = LayoutNode::leaf(
        NodeId::new(5),
        LayoutStyle {
            width: Length::px(30.0),
            height: Length::px(20.0),
            ..LayoutStyle::default()
        },
    );
    let tree = |moved: bool| {
        let (mut below_hidden, mut visible) = (vec![], vec![sized.clone()]);
        if moved {
            std::mem::swap(&mut below_hidden, &mut visible);
        }
        let inner = LayoutNode::container(NodeId::new(3), LayoutStyle::column(), below_hidden);
        let mut hidden = LayoutNode::container(NodeId::new(2), LayoutStyle::column(), vec![inner]);
        hidden.style.max_width = HIDDEN_MAX_WIDTH;
        LayoutNode::container(
            NodeId::new(1),
            LayoutStyle::column(),
            vec![
                hidden,
                LayoutNode::container(NodeId::new(4), LayoutStyle::column(), visible),
            ],
        )
    };
    let mut engine = LayoutEngine::new();
    for moved in [false, true, false, true] {
        let retained = engine
            .compute(&tree(moved), (100.0, 100.0))
            .expect("layout");
        let fresh = LayoutEngine::new()
            .compute(&tree(moved), (100.0, 100.0))
            .expect("layout");
        assert_eq!(retained, fresh, "moved {moved}");
    }
}

/// ROADMAP 235: unchanged text keeps its measured size.
#[test]
fn unchanged_text_leaves_are_not_measured_again() {
    let column = |texts: &[&str]| {
        let labels = texts.iter().zip(2..).map(|(text, id)| {
            LayoutNode::text_leaf(
                NodeId::new(id),
                LayoutStyle::default(),
                TextMeasureSpec {
                    text: (*text).into(),
                    font_size: 14.0,
                    line_height: 20.0,
                    wrap: TextWrapMode::Word,
                    max_lines: None,
                },
            )
        });
        LayoutNode::container(
            NodeId::new(1),
            LayoutStyle {
                width: Length::px(200.0),
                ..LayoutStyle::column()
            },
            labels.collect(),
        )
    };
    let mut texts = ["alpha", "bravo", "delta", "gamma"];
    let mut fonts = FontSystem::new();
    let mut engine = LayoutEngine::new();
    // Shaping requests made by one call of `compute_with_text`.
    fn calls(
        engine: &mut LayoutEngine,
        fonts: &mut FontSystem,
        root: &LayoutNode,
        scale: f32,
    ) -> u64 {
        let before = fonts.shape_calls();
        engine
            .compute_with_text(root, (400.0, 300.0), fonts, scale)
            .expect("layout");
        fonts.shape_calls() - before
    }

    // What one label costs when it has to be measured.
    let one = calls(
        &mut LayoutEngine::new(),
        &mut fonts,
        &column(&texts[..1]),
        1.0,
    );
    assert!(one >= 1);
    let all = 4 * one;
    let root = column(&texts);
    assert_eq!(calls(&mut engine, &mut fonts, &root, 1.0), all);
    assert_eq!(calls(&mut engine, &mut fonts, &root, 1.0), 0, "unchanged");
    assert_eq!(calls(&mut engine, &mut fonts, &root, 2.0), 0, "scale");

    texts[2] = "omega";
    let root = column(&texts);
    assert_eq!(calls(&mut engine, &mut fonts, &root, 1.0), one, "one label");
    assert_eq!(calls(&mut engine, &mut fonts, &root, 1.0), 0);

    // Another default family, once.
    fonts.set_default_family(Some("serif"));
    assert_eq!(calls(&mut engine, &mut fonts, &root, 1.0), all, "family");
    fonts.set_default_family(Some("serif"));
    assert_eq!(calls(&mut engine, &mut fonts, &root, 1.0), 0, "same family");

    // Another font system, and back.
    let mut other = other_fonts();
    assert_eq!(calls(&mut engine, &mut other, &root, 1.0), all, "other");
    assert_eq!(calls(&mut engine, &mut other, &root, 1.0), 0);
    assert_eq!(calls(&mut engine, &mut fonts, &root, 1.0), all, "back");

    engine.compute(&root, (400.0, 300.0)).expect("layout");
    assert_eq!(calls(&mut engine, &mut fonts, &root, 1.0), all, "compute");

    // Calls that fail leave nothing stale behind.
    assert!(matches!(
        engine.compute_with_text(&root, (-1.0, 300.0), &mut fonts, 1.0),
        Err(LayoutError::InvalidViewport)
    ));
    assert_eq!(
        calls(&mut engine, &mut fonts, &root, 1.0),
        0,
        "viewport error"
    );
    assert!(
        engine
            .compute_with_text(&column(&["a"]), (400.0, 300.0), &mut fonts, 1.0)
            .is_ok()
    );
    let mut duplicate = root.clone();
    duplicate.children[1].id = NodeId::new(2);
    assert!(matches!(
        engine.compute_with_text(&duplicate, (400.0, 300.0), &mut fonts, 1.0),
        Err(LayoutError::DuplicateId(_))
    ));
    assert_eq!(calls(&mut engine, &mut fonts, &root, 1.0), all, "reset");
}

/// Taffy's cache key leaves out the parent's size, so a text subtree kept
/// across a change elsewhere can differ from a new layout. Reduced from a
/// random run: only the empty column's alignment changes.
#[test]
fn a_change_elsewhere_lays_kept_text_out_as_a_new_engine_does() {
    let node = |id, style, children| LayoutNode::container(NodeId::new(id), style, children);
    let tree = |align_items| {
        let text = LayoutNode::text_leaf(
            NodeId::new(5),
            LayoutStyle {
                width: Length::px(80.0),
                flex_grow: 1.0,
                ..LayoutStyle::default()
            },
            TextMeasureSpec {
                text: "x".into(),
                font_size: 12.0,
                line_height: 0.0,
                wrap: TextWrapMode::Word,
                max_lines: Some(1),
            },
        );
        let squashed = LayoutStyle {
            height: Length::px(0.0),
            min_width: Length::px(44.0),
            flex_grow: 1.0,
            ..LayoutStyle::row()
        };
        let sibling = LayoutStyle {
            align_items,
            ..LayoutStyle::column()
        };
        let inner = node(
            3,
            LayoutStyle::column(),
            vec![node(4, squashed, vec![text]), node(6, sibling, vec![])],
        );
        let narrow = LayoutStyle {
            width: Length::px(44.0),
            align_items: AlignItems::Start,
            ..LayoutStyle::column()
        };
        node(1, LayoutStyle::row(), vec![node(2, narrow, vec![inner])])
    };
    let mut fonts = other_fonts();
    let mut engine = LayoutEngine::new();
    for align_items in [AlignItems::Stretch, AlignItems::Start, AlignItems::Stretch] {
        let root = tree(align_items);
        let retained = engine
            .compute_with_text(&root, (1024.0, 90.0), &mut fonts, 1.0)
            .expect("layout");
        let fresh = LayoutEngine::new()
            .compute_with_text(&root, (1024.0, 90.0), &mut fonts, 1.0)
            .expect("layout");
        assert_eq!(retained, fresh, "{align_items:?}");
    }
}
