use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(u64);
impl NodeId {
    pub fn get(self) -> u64 {
        self.0
    }
    pub fn new(value: u64) -> Self {
        Self(value)
    }
}
/// Stable widget identifier — cheap to clone via `Arc<str>`.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct WidgetKey(KeyName);

#[derive(Clone, PartialEq, Eq, Hash)]
enum KeyName {
    Plain(Arc<str>),
    Scoped(Arc<(Arc<str>, std::any::TypeId)>),
}

impl std::fmt::Debug for WidgetKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("WidgetKey").field(&self.as_str()).finish()
    }
}
impl WidgetKey {
    /// Create a key from any string-like type.
    pub fn new(value: impl AsRef<str>) -> Self {
        Self(KeyName::Plain(Arc::from(value.as_ref())))
    }
    /// Namespace a generated part key so an application key with the same text
    /// cannot be mistaken for that part.
    pub fn scoped<T: 'static>(self) -> Self {
        let name = match self.0 {
            KeyName::Plain(name) => name,
            KeyName::Scoped(part) => part.0.clone(),
        };
        Self(KeyName::Scoped(Arc::new((
            name,
            std::any::TypeId::of::<T>(),
        ))))
    }
    /// Whether this key belongs to the given part namespace.
    pub fn is_scoped_to<T: 'static>(&self) -> bool {
        matches!(&self.0, KeyName::Scoped(part) if part.1 == std::any::TypeId::of::<T>())
    }
    /// Borrow the key as a string slice.
    pub fn as_str(&self) -> &str {
        match &self.0 {
            KeyName::Plain(name) => name,
            KeyName::Scoped(part) => &part.0,
        }
    }
}
impl From<&str> for WidgetKey {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}
impl From<String> for WidgetKey {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DirtyFlags(u8);
impl DirtyFlags {
    pub const NONE: Self = Self(0);
    pub const STYLE: Self = Self(1);
    pub const LAYOUT: Self = Self(2);
    pub const PAINT: Self = Self(4);
    pub const SEMANTICS: Self = Self(8);
    pub const CHILDREN: Self = Self(16);
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
    pub fn insert(&mut self, other: Self) {
        self.0 |= other.0
    }
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}
impl std::ops::BitOr for DirtyFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewNode {
    pub key: WidgetKey,
    pub kind: String,
    pub children: Vec<ViewNode>,
    pub focusable: bool,
    pub disabled: bool,
}
impl ViewNode {
    pub fn new(key: impl Into<WidgetKey>, kind: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            kind: kind.into(),
            children: vec![],
            focusable: false,
            disabled: false,
        }
    }
    pub fn child(mut self, child: Self) -> Self {
        self.children.push(child);
        self
    }
}
#[derive(Clone, Debug)]
pub struct Node {
    pub id: NodeId,
    pub key: WidgetKey,
    pub kind: String,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub dirty: DirtyFlags,
    pub focusable: bool,
    pub disabled: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReconcileReport {
    pub mounted: Vec<NodeId>,
    pub reused: Vec<NodeId>,
    pub removed: Vec<NodeId>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeError {
    DuplicateSiblingKey(WidgetKey),
    UnknownParent(NodeId),
}

/// Hasher for maps keyed by [`NodeId`]. The tree allocates those IDs itself, so
/// there is no hostile input to defend against, and one multiplication replaces
/// SipHash on a path that runs several times per node per frame.
#[derive(Default)]
struct IdHasher(u64);
impl std::hash::Hasher for IdHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write_u64(u64::from(byte));
        }
    }
    fn write_u64(&mut self, value: u64) {
        let mixed = (self.0 ^ value).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = mixed ^ (mixed >> 32);
    }
}
type IdState = std::hash::BuildHasherDefault<IdHasher>;

#[derive(Default)]
pub struct RetainedTree {
    next: u64,
    roots: Vec<NodeId>,
    nodes: HashMap<NodeId, Node, IdState>,
}
impl RetainedTree {
    pub fn new() -> Self {
        Self {
            next: 1,
            ..Self::default()
        }
    }
    pub fn roots(&self) -> &[NodeId] {
        &self.roots
    }
    pub fn get(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(&id)
    }
    pub fn contains(&self, id: NodeId) -> bool {
        self.nodes.contains_key(&id)
    }
    pub fn reconcile_roots(&mut self, views: &[ViewNode]) -> Result<ReconcileReport, TreeError> {
        // The whole forest is validated before anything is touched.
        self.validate_keys(&self.roots, views)?;
        let mut report = ReconcileReport::default();
        // An unchanged frame reuses every node: size that list once.
        report.reused.reserve_exact(self.nodes.len());
        let old = std::mem::take(&mut self.roots);
        self.roots = match self.reconcile_children(None, &old, views, &mut report) {
            Some(ids) => ids,
            None => old,
        };
        Ok(report)
    }
    pub fn mark_dirty(&mut self, id: NodeId, flags: DirtyFlags) -> bool {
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
    pub fn clear_dirty(&mut self, id: NodeId) -> bool {
        if let Some(n) = self.nodes.get_mut(&id) {
            n.dirty = DirtyFlags::NONE;
            true
        } else {
            false
        }
    }
    /// Whether the retained siblings `old` hold exactly the keys of `views`, in
    /// order.
    fn same_keys(&self, old: &[NodeId], views: &[ViewNode]) -> bool {
        old.len() == views.len()
            && old
                .iter()
                .zip(views)
                .all(|(id, view)| self.nodes.get(id).is_some_and(|n| n.key == view.key))
    }

    /// Reject duplicate sibling keys anywhere in `views`, reporting the first
    /// one in preorder. `old` holds the retained siblings at the same position
    /// and only saves work: retained siblings are unique, so a list with the
    /// same keys in the same order cannot contain a duplicate.
    fn validate_keys(&self, old: &[NodeId], views: &[ViewNode]) -> Result<(), TreeError> {
        let unchanged = self.same_keys(old, views);
        let mut seen = (!unchanged && views.len() > 1).then(|| HashSet::with_capacity(views.len()));
        for (index, view) in views.iter().enumerate() {
            if let Some(seen) = &mut seen
                && !seen.insert(&view.key)
            {
                return Err(TreeError::DuplicateSiblingKey(view.key.clone()));
            }
            if view.children.is_empty() {
                continue;
            }
            let children = old
                .get(index)
                .and_then(|id| self.nodes.get(id))
                .filter(|node| unchanged || node.key == view.key)
                .map_or(&[][..], |node| &node.children);
            self.validate_keys(children, &view.children)?;
        }
        Ok(())
    }

    /// Reconcile one sibling list of already validated views. Returns the new
    /// IDs, or `None` when they are exactly `old`.
    fn reconcile_children(
        &mut self,
        parent: Option<NodeId>,
        old: &[NodeId],
        views: &[ViewNode],
        report: &mut ReconcileReport,
    ) -> Option<Vec<NodeId>> {
        // Steady state: the same keys in the same order pair up without maps.
        if self.same_keys(old, views) {
            for (&id, view) in old.iter().zip(views) {
                report.reused.push(id);
                self.update_node(id, parent, view, report);
            }
            return None;
        }
        // Match every view before mutating, so the map can borrow the keys.
        let matched: Vec<Option<NodeId>> = if old.is_empty() {
            Vec::new()
        } else {
            let old_by_key: HashMap<&WidgetKey, NodeId> = old
                .iter()
                .filter_map(|id| self.nodes.get(id).map(|n| (&n.key, *id)))
                .collect();
            views
                .iter()
                .map(|view| old_by_key.get(&view.key).copied())
                .collect()
        };
        let mut ids = Vec::with_capacity(views.len());
        for (index, view) in views.iter().enumerate() {
            let id = if let Some(id) = matched.get(index).copied().flatten() {
                report.reused.push(id);
                id
            } else {
                let id = self.mount(parent, view);
                report.mounted.push(id);
                id
            };
            self.update_node(id, parent, view, report);
            ids.push(id);
        }
        if !old.is_empty() {
            let kept: HashSet<NodeId, IdState> = ids.iter().copied().collect();
            for id in old {
                if !kept.contains(id) {
                    self.remove_subtree(*id, &mut report.removed)
                }
            }
        }
        Some(ids)
    }

    fn mount(&mut self, parent: Option<NodeId>, view: &ViewNode) -> NodeId {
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
        id
    }

    /// Reconcile the subtree of the retained node `id`, then apply `view` to it.
    fn update_node(
        &mut self,
        id: NodeId,
        parent: Option<NodeId>,
        view: &ViewNode,
        report: &mut ReconcileReport,
    ) {
        const EXPECT: &str = "node just mounted or matched by key";
        let mut node = self.nodes.get_mut(&id).expect(EXPECT);
        let mut changed = DirtyFlags::NONE;
        if !node.children.is_empty() || !view.children.is_empty() {
            // Taken out so the recursion can borrow the tree; nothing below
            // reads an ancestor's child list.
            let old = std::mem::take(&mut node.children);
            let new = self.reconcile_children(Some(id), &old, &view.children, report);
            node = self.nodes.get_mut(&id).expect(EXPECT);
            node.children = match new {
                Some(children) if children != old => {
                    changed.insert(
                        DirtyFlags::CHILDREN
                            | DirtyFlags::LAYOUT
                            | DirtyFlags::PAINT
                            | DirtyFlags::SEMANTICS,
                    );
                    children
                }
                _ => old,
            };
        }
        let kind_changed = node.kind != view.kind;
        if kind_changed || node.focusable != view.focusable || node.disabled != view.disabled {
            changed.insert(
                DirtyFlags::STYLE | DirtyFlags::LAYOUT | DirtyFlags::PAINT | DirtyFlags::SEMANTICS,
            )
        }
        if kind_changed {
            node.kind.clone_from(&view.kind);
        }
        node.dirty.insert(changed);
        node.parent = parent;
        node.focusable = view.focusable;
        node.disabled = view.disabled;
        if changed.contains(DirtyFlags::LAYOUT) {
            // Ancestors may size themselves from this subtree. Keep paint,
            // style and direct-child invalidation local to the changed node.
            self.mark_dirty(id, DirtyFlags::LAYOUT);
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn clear_subtree_dirty(tree: &mut RetainedTree, id: NodeId) {
        let children = tree.get(id).unwrap().children.clone();
        tree.clear_dirty(id);
        for child in children {
            clear_subtree_dirty(tree, child);
        }
    }

    #[test]
    fn child_structure_changes_invalidate_layout_without_changing_reused_ids() {
        let view = |keys: &[&str]| {
            let mut parent = ViewNode::new("parent", "column");
            for key in keys {
                parent = parent.child(ViewNode::new(*key, "label"));
            }
            ViewNode::new("root", "column").child(parent)
        };
        let mut tree = RetainedTree::new();
        tree.reconcile_roots(&[view(&["a", "b"])]).unwrap();
        let root = tree.roots()[0];
        let parent = tree.get(root).unwrap().children[0];
        let original = tree.get(parent).unwrap().children.clone();

        // Reorder, insert, remove, then remove the last child.
        for keys in [&["b", "a"][..], &["b", "a", "c"], &["a"], &[]] {
            clear_subtree_dirty(&mut tree, root);
            let report = tree.reconcile_roots(&[view(keys)]).unwrap();
            let node = tree.get(parent).unwrap();
            assert!(node.dirty.contains(
                DirtyFlags::CHILDREN
                    | DirtyFlags::LAYOUT
                    | DirtyFlags::PAINT
                    | DirtyFlags::SEMANTICS
            ));
            assert_eq!(tree.get(root).unwrap().dirty, DirtyFlags::LAYOUT);
            for (key, id) in keys.iter().zip(&node.children) {
                if let Some(index) = ["a", "b"].iter().position(|old| old == key) {
                    assert_eq!(*id, original[index]);
                    assert!(report.reused.contains(id));
                    assert!(tree.get(*id).unwrap().dirty.is_empty());
                }
            }

            // Repeating the same frame must not schedule more work.
            clear_subtree_dirty(&mut tree, root);
            let report = tree.reconcile_roots(&[view(keys)]).unwrap();
            assert!(report.mounted.is_empty());
            assert!(report.removed.is_empty());
            for id in report.reused {
                assert!(tree.get(id).unwrap().dirty.is_empty());
            }
        }
    }

    #[test]
    fn descendant_property_changes_propagate_layout_to_all_ancestors() {
        let mut leaf = ViewNode::new("leaf", "button");
        let view = |leaf: ViewNode| {
            ViewNode::new("root", "column")
                .child(ViewNode::new("parent", "row").child(leaf))
                .child(ViewNode::new("sibling", "label"))
        };
        let mut tree = RetainedTree::new();
        tree.reconcile_roots(&[view(leaf.clone())]).unwrap();
        let root = tree.roots()[0];
        let parent = tree.get(root).unwrap().children[0];
        let sibling = tree.get(root).unwrap().children[1];
        let child = tree.get(parent).unwrap().children[0];
        for change in 0..3 {
            clear_subtree_dirty(&mut tree, root);
            match change {
                0 => leaf.kind = "input".into(),
                1 => leaf.focusable = true,
                _ => leaf.disabled = true,
            }
            let report = tree.reconcile_roots(&[view(leaf.clone())]).unwrap();
            assert!(report.mounted.is_empty());
            assert!(report.removed.is_empty());
            assert_eq!(tree.get(parent).unwrap().children, vec![child]);
            assert_eq!(tree.get(root).unwrap().dirty, DirtyFlags::LAYOUT);
            assert_eq!(tree.get(parent).unwrap().dirty, DirtyFlags::LAYOUT);
            assert!(tree.get(sibling).unwrap().dirty.is_empty());
            assert_eq!(
                tree.get(child).unwrap().dirty,
                DirtyFlags::STYLE | DirtyFlags::LAYOUT | DirtyFlags::PAINT | DirtyFlags::SEMANTICS
            );
        }
    }

    #[test]
    fn keyed_reorder_preserves_ids_and_removes_atomically() {
        let mut t = RetainedTree::new();
        t.reconcile_roots(&[
            ViewNode::new("a", "x").child(ViewNode::new("c", "x")),
            ViewNode::new("b", "x"),
        ])
        .unwrap();
        let a = t.roots()[0];
        let c = t.get(a).unwrap().children[0];
        let b = t.roots()[1];
        let r = t.reconcile_roots(&[ViewNode::new("b", "x")]).unwrap();
        assert_eq!(t.roots(), &[b]);
        assert!(r.removed.contains(&a) && r.removed.contains(&c));
        assert!(!t.contains(c));
    }
    #[test]
    fn duplicate_keys_are_rejected() {
        let mut t = RetainedTree::new();
        assert!(matches!(
            t.reconcile_roots(&[ViewNode::new("x", "a"), ViewNode::new("x", "b")]),
            Err(TreeError::DuplicateSiblingKey(_))
        ));
    }
    #[test]
    fn nested_duplicate_failure_does_not_mutate_tree() {
        let mut t = RetainedTree::new();
        t.reconcile_roots(&[ViewNode::new("root", "old")]).unwrap();
        let root = t.roots()[0];
        t.clear_dirty(root);
        let result = t.reconcile_roots(&[ViewNode::new("new", "new")
            .child(ViewNode::new("same", "x"))
            .child(ViewNode::new("same", "x"))]);
        assert!(matches!(result, Err(TreeError::DuplicateSiblingKey(_))));
        assert_eq!(t.roots(), &[root]);
        assert_eq!(t.get(root).unwrap().kind, "old");
        assert!(t.get(root).unwrap().dirty.is_empty());
    }
    #[test]
    fn layout_dirty_propagates_but_paint_does_not() {
        let mut t = RetainedTree::new();
        t.reconcile_roots(&[ViewNode::new("p", "x").child(ViewNode::new("c", "x"))])
            .unwrap();
        let p = t.roots()[0];
        let c = t.get(p).unwrap().children[0];
        t.clear_dirty(p);
        t.clear_dirty(c);
        t.mark_dirty(c, DirtyFlags::PAINT);
        assert!(t.get(c).unwrap().dirty.contains(DirtyFlags::PAINT));
        assert!(t.get(p).unwrap().dirty.is_empty());
        t.mark_dirty(c, DirtyFlags::LAYOUT);
        assert!(t.get(p).unwrap().dirty.contains(DirtyFlags::LAYOUT));
    }
}

#[cfg(test)]
#[path = "tree_oracle_tests.rs"]
mod oracle_tests;
