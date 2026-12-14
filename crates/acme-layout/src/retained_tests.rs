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

#[test]
fn retained_engine_matches_a_new_engine_every_call() {
    let mut fonts = FontSystem::new();
    for seed in 1..=12u64 {
        let mut generator = Gen {
            rng: Rng(0x9e37_79b9_7f4a_7c15 ^ seed),
            next_id: 0,
        };
        let mut root = generator.node(4);
        let mut engine = LayoutEngine::new();
        for step in 0..60 {
            let what = if step == 0 {
                "first"
            } else {
                edit(&mut generator, &mut root)
            };
            let viewport = generator
                .rng
                .pick(&[(400.0, 300.0), (400.0, 300.0), (233.5, 900.0)]);
            let with_text = generator.rng.chance(70);
            let scale = generator.rng.pick(&[1.0, 1.0, 2.0]);
            if generator.rng.chance(5) {
                fonts.set_default_family(generator.rng.pick(&[None, Some("serif")]));
            }
            let (retained, fresh) = if with_text {
                (
                    engine.compute_with_text(&root, viewport, &mut fonts, scale),
                    LayoutEngine::new().compute_with_text(&root, viewport, &mut fonts, scale),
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
                "seed {seed}, step {step} ({what}, text {with_text}, scale {scale}, {viewport:?}):\n\
                 retained {retained:?}\nfresh {fresh:?}"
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
