//! Differential test of [`RetainedTree::reconcile_roots`] against the
//! straightforward algorithm it replaced (ROADMAP 235 W7).

use super::*;

/// The previous reconciliation, kept as the reference: a set and a map per
/// sibling list, cloned keys and merged sub-reports.
#[derive(Default)]
struct Oracle {
    next: u64,
    roots: Vec<NodeId>,
    nodes: HashMap<NodeId, Node>,
}

impl Oracle {
    fn reconcile_roots(&mut self, views: &[ViewNode]) -> Result<ReconcileReport, TreeError> {
        validate_keys(views)?;
        let old = self.roots.clone();
        let (ids, r) = self.reconcile_children(None, &old, views)?;
        self.roots = ids;
        Ok(r)
    }

    fn mark_dirty(&mut self, id: NodeId, flags: DirtyFlags) -> bool {
        if !self.nodes.contains_key(&id) {
            return false;
        }
        let mut cur = Some(id);
        while let Some(nid) = cur {
            let Some(node) = self.nodes.get_mut(&nid) else {
                break;
            };
            node.dirty.insert(flags);
            cur = if flags.contains(DirtyFlags::LAYOUT) || flags.contains(DirtyFlags::CHILDREN) {
                node.parent
            } else {
                None
            };
        }
        true
    }

    fn clear_dirty(&mut self, id: NodeId) -> bool {
        if let Some(n) = self.nodes.get_mut(&id) {
            n.dirty = DirtyFlags::NONE;
            true
        } else {
            false
        }
    }

    fn reconcile_children(
        &mut self,
        parent: Option<NodeId>,
        old: &[NodeId],
        views: &[ViewNode],
    ) -> Result<(Vec<NodeId>, ReconcileReport), TreeError> {
        let mut seen = HashSet::new();
        for v in views {
            if !seen.insert(v.key.clone()) {
                return Err(TreeError::DuplicateSiblingKey(v.key.clone()));
            }
        }
        let old_by_key: HashMap<_, _> = old
            .iter()
            .filter_map(|id| self.nodes.get(id).map(|n| (n.key.clone(), *id)))
            .collect();
        let mut result = ReconcileReport::default();
        let mut ids = Vec::new();
        for view in views {
            let id = if let Some(id) = old_by_key.get(&view.key).copied() {
                result.reused.push(id);
                id
            } else {
                let id = NodeId(self.next);
                self.next += 1;
                self.nodes.insert(
                    id,
                    Node {
                        id,
                        key: view.key.clone(),
                        kind: view.kind.clone(),
                        parent,
                        children: vec![],
                        dirty: DirtyFlags::STYLE
                            | DirtyFlags::LAYOUT
                            | DirtyFlags::PAINT
                            | DirtyFlags::SEMANTICS
                            | DirtyFlags::CHILDREN,
                        focusable: view.focusable,
                        disabled: view.disabled,
                    },
                );
                result.mounted.push(id);
                id
            };
            let old_children = self.nodes[&id].children.clone();
            let (children, sub) =
                self.reconcile_children(Some(id), &old_children, &view.children)?;
            result.mounted.extend(sub.mounted);
            result.reused.extend(sub.reused);
            result.removed.extend(sub.removed);
            let node = self
                .nodes
                .get_mut(&id)
                .expect("node just inserted or found in old_by_key");
            let mut changed = DirtyFlags::NONE;
            if node.kind != view.kind
                || node.focusable != view.focusable
                || node.disabled != view.disabled
            {
                changed.insert(
                    DirtyFlags::STYLE
                        | DirtyFlags::LAYOUT
                        | DirtyFlags::PAINT
                        | DirtyFlags::SEMANTICS,
                )
            }
            if old_children != children {
                changed.insert(
                    DirtyFlags::CHILDREN
                        | DirtyFlags::LAYOUT
                        | DirtyFlags::PAINT
                        | DirtyFlags::SEMANTICS,
                );
            }
            node.dirty.insert(changed);
            node.kind = view.kind.clone();
            node.parent = parent;
            node.children = children;
            node.focusable = view.focusable;
            node.disabled = view.disabled;
            if changed.contains(DirtyFlags::LAYOUT) {
                self.mark_dirty(id, DirtyFlags::LAYOUT);
            }
            ids.push(id);
        }
        let ids_set: HashSet<NodeId> = ids.iter().copied().collect();
        for id in old {
            if !ids_set.contains(id) {
                self.remove_subtree(*id, &mut result.removed)
            }
        }
        Ok((ids, result))
    }

    fn remove_subtree(&mut self, id: NodeId, removed: &mut Vec<NodeId>) {
        if let Some(n) = self.nodes.remove(&id) {
            for c in n.children {
                self.remove_subtree(c, removed)
            }
            removed.push(id)
        }
    }
}

fn validate_keys(views: &[ViewNode]) -> Result<(), TreeError> {
    let mut seen = HashSet::new();
    for view in views {
        if !seen.insert(view.key.clone()) {
            return Err(TreeError::DuplicateSiblingKey(view.key.clone()));
        }
        validate_keys(&view.children)?;
    }
    Ok(())
}

/// SplitMix64: seeded, so a failure names a reproducible case.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }

    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
}

const KINDS: [&str; 4] = ["row", "column", "label", "button"];
/// Nodes in the model above which it stops growing.
const MAX_NODES: usize = 48;

/// Path of child indexes from the forest to a node; empty names the root list.
type Path = Vec<usize>;

fn node_paths(forest: &[ViewNode]) -> Vec<Path> {
    fn walk(list: &[ViewNode], prefix: &mut Path, out: &mut Vec<Path>) {
        for (index, node) in list.iter().enumerate() {
            prefix.push(index);
            out.push(prefix.clone());
            walk(&node.children, prefix, out);
            prefix.pop();
        }
    }
    let mut out = Vec::new();
    walk(forest, &mut Vec::new(), &mut out);
    out
}

fn list_at<'a>(forest: &'a mut Vec<ViewNode>, path: &[usize]) -> &'a mut Vec<ViewNode> {
    match path.split_first() {
        None => forest,
        Some((&first, rest)) => list_at(&mut forest[first].children, rest),
    }
}

/// A random sibling list: the roots or the children of any node.
fn random_list<'a>(rng: &mut Rng, forest: &'a mut Vec<ViewNode>) -> &'a mut Vec<ViewNode> {
    let mut paths = node_paths(forest);
    paths.push(Vec::new());
    // Favour the root list a little: forests with several roots matter too.
    let path = if rng.chance(15) {
        Vec::new()
    } else {
        paths.swap_remove(rng.below(paths.len()))
    };
    list_at(forest, &path)
}

/// A key no sibling holds. The small pool makes the same key appear under many
/// parents, and plain and scoped keys with equal text appear side by side.
fn free_key(rng: &mut Rng, siblings: &[ViewNode]) -> WidgetKey {
    for attempt in 0..32 {
        let text = format!("k{}", rng.below(6));
        let mut key = WidgetKey::new(&text);
        if rng.chance(20) {
            key = key.scoped::<u8>();
        }
        if siblings.iter().all(|node| node.key != key) {
            return key;
        }
        if attempt == 31 {
            break;
        }
    }
    WidgetKey::new(format!("u{}", rng.next()))
}

fn random_node(rng: &mut Rng, siblings: &[ViewNode], depth: usize) -> ViewNode {
    let mut node = ViewNode::new(free_key(rng, siblings), KINDS[rng.below(KINDS.len())]);
    node.focusable = rng.chance(20);
    node.disabled = rng.chance(10);
    if depth < 3 && rng.chance(45) {
        for _ in 0..1 + rng.below(3) {
            let child = random_node(rng, &node.children, depth + 1);
            node.children.push(child);
        }
    }
    node
}

/// One random edit of the model. Sibling keys stay unique.
fn edit(rng: &mut Rng, forest: &mut Vec<ViewNode>) {
    let paths = node_paths(forest);
    let choice = if paths.len() > MAX_NODES {
        1
    } else if paths.is_empty() {
        0
    } else {
        rng.below(7)
    };
    match choice {
        // Insert a subtree.
        0 => {
            let list = random_list(rng, forest);
            let node = random_node(rng, list, 0);
            let at = rng.below(list.len() + 1);
            list.insert(at, node);
        }
        // Remove a subtree.
        1 => {
            let mut path = paths[rng.below(paths.len())].clone();
            let index = path.pop().expect("a node path");
            list_at(forest, &path).remove(index);
        }
        // Reorder siblings.
        2 => {
            let list = random_list(rng, forest);
            if list.len() > 1 {
                match rng.below(3) {
                    0 => {
                        let (a, b) = (rng.below(list.len()), rng.below(list.len()));
                        list.swap(a, b);
                    }
                    1 => list.rotate_left(1),
                    _ => list.reverse(),
                }
            }
        }
        // Reparent a subtree.
        3 => {
            let mut path = paths[rng.below(paths.len())].clone();
            let index = path.pop().expect("a node path");
            let mut node = list_at(forest, &path).remove(index);
            let list = random_list(rng, forest);
            if list.iter().any(|other| other.key == node.key) {
                node.key = free_key(rng, list);
            }
            let at = rng.below(list.len() + 1);
            list.insert(at, node);
        }
        // Change one property of a node.
        4 | 5 => {
            let mut path = paths[rng.below(paths.len())].clone();
            let index = path.pop().expect("a node path");
            let node = &mut list_at(forest, &path)[index];
            match rng.below(3) {
                0 => node.kind = KINDS[rng.below(KINDS.len())].into(),
                1 => node.focusable = !node.focusable,
                _ => node.disabled = !node.disabled,
            }
        }
        // Give a node another key in place (same length, same neighbours).
        _ => {
            let mut path = paths[rng.below(paths.len())].clone();
            let index = path.pop().expect("a node path");
            let list = list_at(forest, &path);
            list[index].key = free_key(rng, list);
        }
    }
}

/// Make one sibling key appear twice, at any depth.
fn duplicate(rng: &mut Rng, forest: &mut Vec<ViewNode>) {
    let paths = node_paths(forest);
    if paths.is_empty() {
        return;
    }
    let mut path = paths[rng.below(paths.len())].clone();
    let index = path.pop().expect("a node path");
    let list = list_at(forest, &path);
    if list.len() > 1 && rng.chance(60) {
        // Same length as before, so only the key differs.
        let other = (index + 1 + rng.below(list.len() - 1)) % list.len();
        list[other].key = list[index].key.clone();
    } else {
        let copy = list[index].clone();
        let at = rng.below(list.len() + 1);
        list.insert(at, copy);
    }
}

fn assert_same(tree: &RetainedTree, oracle: &Oracle, context: &str) {
    assert_eq!(tree.next, oracle.next, "{context}: next id");
    assert_eq!(tree.roots(), oracle.roots, "{context}: roots");
    assert_eq!(
        tree.nodes.len(),
        oracle.nodes.len(),
        "{context}: node count"
    );
    for (id, expected) in &oracle.nodes {
        let actual = tree.get(*id).unwrap_or_else(|| panic!("{context}: {id:?}"));
        assert_eq!(
            (actual.id, &actual.key, &actual.kind, actual.parent),
            (expected.id, &expected.key, &expected.kind, expected.parent),
            "{context}: {id:?}"
        );
        assert_eq!(
            (
                &actual.children,
                actual.dirty,
                actual.focusable,
                actual.disabled
            ),
            (
                &expected.children,
                expected.dirty,
                expected.focusable,
                expected.disabled
            ),
            "{context}: {id:?} {:?}",
            actual.key
        );
    }
}

#[derive(Default)]
struct Coverage {
    steady: usize,
    changed: usize,
    rejected: usize,
}

fn run(seed: u64, steps: usize, coverage: &mut Coverage) {
    let mut rng = Rng(seed);
    let (mut tree, mut oracle) = if seed.is_multiple_of(8) {
        (RetainedTree::default(), Oracle::default())
    } else {
        (
            RetainedTree::new(),
            Oracle {
                next: 1,
                ..Oracle::default()
            },
        )
    };
    let mut model: Vec<ViewNode> = Vec::new();
    for step in 0..steps {
        let context = format!("seed {seed} step {step}");
        // Flags accumulate, so start most frames clean to expose extra or
        // missing ones.
        if rng.chance(55) {
            for id in 0..oracle.next {
                let id = NodeId::new(id);
                assert_eq!(tree.clear_dirty(id), oracle.clear_dirty(id), "{context}");
            }
        }
        for _ in 0..rng.below(4) {
            let id = NodeId::new(rng.below(oracle.next as usize + 2) as u64);
            if rng.chance(50) {
                assert_eq!(tree.clear_dirty(id), oracle.clear_dirty(id), "{context}");
            } else {
                let flags = [
                    DirtyFlags::STYLE,
                    DirtyFlags::LAYOUT,
                    DirtyFlags::PAINT,
                    DirtyFlags::SEMANTICS,
                    DirtyFlags::CHILDREN,
                ][rng.below(5)];
                assert_eq!(
                    tree.mark_dirty(id, flags),
                    oracle.mark_dirty(id, flags),
                    "{context}"
                );
            }
        }
        // A third of the frames are unchanged.
        if rng.chance(66) {
            for _ in 0..1 + rng.below(3) {
                edit(&mut rng, &mut model);
            }
        }
        // Some frames carry one or more duplicates that the model does not keep.
        let mut views = model.clone();
        if rng.chance(20) {
            for _ in 0..1 + rng.below(3) {
                duplicate(&mut rng, &mut views);
            }
        }
        let expected = oracle.reconcile_roots(&views);
        let actual = tree.reconcile_roots(&views);
        assert_eq!(actual, expected, "{context}: result");
        match expected {
            Err(_) => coverage.rejected += 1,
            Ok(report) if report.mounted.is_empty() && report.removed.is_empty() => {
                coverage.steady += 1
            }
            Ok(_) => coverage.changed += 1,
        }
        assert_same(&tree, &oracle, &context);
    }
}

#[test]
fn random_frame_sequences_match_the_previous_algorithm() {
    let mut coverage = Coverage::default();
    for seed in 0..400 {
        run(seed, 120, &mut coverage);
    }
    assert!(coverage.steady > 5_000, "{}", coverage.steady);
    assert!(coverage.changed > 5_000, "{}", coverage.changed);
    assert!(coverage.rejected > 3_000, "{}", coverage.rejected);
}

/// With several duplicates the first one in preorder is reported, also when the
/// lists above it are unchanged.
#[test]
fn the_first_duplicate_in_preorder_is_reported_and_nothing_changes() {
    let pair = |key: &str| ViewNode::new("p", "row").child(ViewNode::new(key, "label"));
    let valid = vec![
        pair("a"),
        ViewNode::new("q", "row").child(ViewNode::new("b", "label")),
    ];
    let mut tree = RetainedTree::new();
    tree.reconcile_roots(&valid).unwrap();
    let roots = tree.roots().to_vec();
    for id in 1..tree.next {
        tree.clear_dirty(NodeId::new(id));
    }

    // Deep in the first root and again in the second: the first wins.
    let mut broken = valid.clone();
    broken[0].kind = "column".into();
    broken[0].children.push(ViewNode::new("a", "label"));
    broken[1].children.push(ViewNode::new("b", "label"));
    assert_eq!(
        tree.reconcile_roots(&broken),
        Err(TreeError::DuplicateSiblingKey("a".into()))
    );
    // A top-level duplicate after a broken subtree is found later.
    broken.push(valid[0].clone());
    assert_eq!(
        tree.reconcile_roots(&broken),
        Err(TreeError::DuplicateSiblingKey("a".into()))
    );
    assert_eq!(tree.roots(), roots);
    assert_eq!(tree.next, 5);
    for id in &roots {
        assert_eq!(tree.get(*id).unwrap().kind, "row");
        assert!(tree.get(*id).unwrap().dirty.is_empty());
    }
}
