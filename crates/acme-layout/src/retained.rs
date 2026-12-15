//! The Taffy tree a [`LayoutEngine`](crate::LayoutEngine) keeps between calls.
//!
//! Each call reconciles the new [`LayoutNode`] tree with the retained Taffy
//! nodes by [`NodeId`]: a node whose style, text spec and child list are
//! unchanged keeps its Taffy node and Taffy's layout cache, so an unchanged
//! subtree is not laid out again. Nodes that left the tree are removed.
//!
//! A changed node is marked dirty with Taffy's `mark_dirty`, which clears the
//! cache of the node and its ancestors (stopping at one that is already
//! dirty). `set_children` does the same for the parent.
//!
//! Text is measured by a caller-supplied [`FontSystem`](acmeui_text::FontSystem)
//! that can change between calls (another instance, another default family,
//! another scale), so every text leaf is re-measured on every
//! `compute_with_text` call. Its shaping is cached by the font system.

use std::collections::{HashMap, HashSet};

use acmeui_core::NodeId;
use taffy::prelude::TaffyTree;
use taffy::style::Position;
use taffy::{Style, TraversePartialTree};

use crate::{LayoutError, LayoutKind, LayoutNode, NodeContext, TextMeasureSpec, to_taffy};

/// How the previous call measured text leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Measure {
    /// `compute`: text leaves are laid out with no intrinsic size.
    None,
    /// `compute_with_text`: text leaves are shaped.
    Text,
}

pub(crate) struct RetainedTree {
    tree: TaffyTree<NodeContext>,
    nodes: HashMap<NodeId, taffy::NodeId>,
    /// Ids reached in the current call; kept to reuse its capacity.
    seen: HashSet<NodeId>,
    /// Child lists under construction, one slice per open parent.
    scratch: Vec<taffy::NodeId>,
    text_leaves: Vec<taffy::NodeId>,
    last_measure: Option<Measure>,
}

impl Default for RetainedTree {
    fn default() -> Self {
        Self {
            tree: TaffyTree::new(),
            nodes: HashMap::new(),
            seen: HashSet::new(),
            scratch: Vec::new(),
            text_leaves: Vec::new(),
            last_measure: None,
        }
    }
}

impl RetainedTree {
    /// Number of retained nodes, which is the size of the last synced tree.
    pub(crate) fn len(&self) -> usize {
        self.nodes.len()
    }

    pub(crate) fn tree(&self) -> &TaffyTree<NodeContext> {
        &self.tree
    }

    pub(crate) fn tree_mut(&mut self) -> &mut TaffyTree<NodeContext> {
        &mut self.tree
    }

    /// Bring the retained tree in line with `root` and return the root's Taffy
    /// node. On an error the retained state is dropped, so the next call
    /// starts from an empty tree.
    pub(crate) fn sync(
        &mut self,
        root: &LayoutNode,
        measure: Measure,
    ) -> Result<taffy::NodeId, LayoutError> {
        self.seen.clear();
        self.text_leaves.clear();
        self.scratch.clear();
        let root_id = match self.sync_node(root, false) {
            Ok(id) => id,
            Err(error) => {
                self.reset();
                return Err(error);
            }
        };
        if self.nodes.len() != self.seen.len() {
            let (tree, seen) = (&mut self.tree, &self.seen);
            self.nodes.retain(|id, node| {
                let keep = seen.contains(id);
                if !keep {
                    // Removing also clears the parent links of its children.
                    let _ = tree.remove(*node);
                }
                keep
            });
        }
        // Text leaves are re-measured whenever text is measured, and once
        // more after a measuring call so `compute` drops the shaped sizes.
        if measure == Measure::Text || self.last_measure == Some(Measure::Text) {
            for index in 0..self.text_leaves.len() {
                let leaf = self.text_leaves[index];
                self.dirty(leaf)?;
            }
        }
        self.last_measure = Some(measure);
        Ok(root_id)
    }

    fn sync_node(
        &mut self,
        node: &LayoutNode,
        absolute: bool,
    ) -> Result<taffy::NodeId, LayoutError> {
        if !self.seen.insert(node.id) {
            return Err(LayoutError::DuplicateId(node.id));
        }
        let mut style = to_taffy(&node.style);
        if absolute {
            style.position = Position::Absolute;
        }
        // As before retention: only a childless node is measured as text.
        let spec = node.measure.as_ref().filter(|_| node.children.is_empty());
        let id = match self.nodes.get(&node.id) {
            Some(&id) => {
                self.update(id, style, spec)?;
                id
            }
            None => {
                let id = self
                    .tree
                    .new_leaf_with_context(style, spec.cloned())
                    .map_err(engine)?;
                self.nodes.insert(node.id, id);
                id
            }
        };
        if spec.is_some() {
            self.text_leaves.push(id);
        }

        let start = self.scratch.len();
        if spec.is_none() {
            let stack = node.style.kind == LayoutKind::Stack;
            for child in &node.children {
                let child_id = self.sync_node(child, stack)?;
                self.scratch.push(child_id);
            }
        }
        let children = &self.scratch[start..];
        let unchanged = self.tree.child_count(id) == children.len()
            && children
                .iter()
                .enumerate()
                .all(|(index, child)| self.tree.child_at_index(id, index).ok() == Some(*child));
        if !unchanged {
            // Marks `id` and its ancestors dirty.
            self.tree.set_children(id, children).map_err(engine)?;
        }
        self.scratch.truncate(start);
        Ok(id)
    }

    /// Store a changed style or text spec. Taffy's setters mark the node and
    /// its ancestors dirty; an unchanged node keeps its cache.
    fn update(
        &mut self,
        id: taffy::NodeId,
        style: Style,
        spec: Option<&TextMeasureSpec>,
    ) -> Result<(), LayoutError> {
        if self.tree.style(id).map_err(engine)? != &style {
            self.tree.set_style(id, style).map_err(engine)?;
        }
        let current = self.tree.get_node_context(id).and_then(Option::as_ref);
        if current != spec {
            self.tree
                .set_node_context(id, spec.map(|spec| Some(spec.clone())))
                .map_err(engine)?;
        }
        Ok(())
    }

    /// Clear the layout cache of `node` and its ancestors.
    fn dirty(&mut self, node: taffy::NodeId) -> Result<(), LayoutError> {
        self.tree.mark_dirty(node).map_err(engine)
    }

    fn reset(&mut self) {
        self.tree.clear();
        self.nodes.clear();
        self.last_measure = None;
    }

    #[cfg(test)]
    pub(crate) fn node_count(&self) -> usize {
        self.tree.total_node_count()
    }

    /// Taffy node of every retained id, sorted by id.
    #[cfg(test)]
    pub(crate) fn taffy_ids(&self) -> Vec<(NodeId, taffy::NodeId)> {
        let mut ids: Vec<_> = self.nodes.iter().map(|(id, node)| (*id, *node)).collect();
        ids.sort_by_key(|(id, _)| id.get());
        ids
    }
}

fn engine(error: taffy::TaffyError) -> LayoutError {
    LayoutError::Engine(error.to_string())
}
