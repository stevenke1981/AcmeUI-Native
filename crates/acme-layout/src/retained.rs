//! The Taffy tree a [`LayoutEngine`](crate::LayoutEngine) keeps between calls.
//!
//! Each call reconciles the new [`LayoutNode`] tree with the retained Taffy
//! nodes by [`NodeId`]: a node whose style, text spec and child list are
//! unchanged keeps its Taffy node and Taffy's layout cache, so an unchanged
//! subtree is not laid out again (text is the exception, below). Nodes that
//! left the tree are removed.
//!
//! A changed node is marked dirty with Taffy's `mark_dirty`, which clears the
//! cache of the node and its ancestors (stopping at one that is already
//! dirty). `set_children` does the same for the parent.
//!
//! Text is measured by a caller-supplied [`FontSystem`](acmeui_text::FontSystem).
//! Its [`measurement_id`](acmeui_text::FontSystem::measurement_id) stands for
//! everything besides the text spec that changes a measured size, so each text
//! leaf remembers the sizes it has measured until its spec or that id changes.
//!
//! When nothing changed since the last call, no node is dirtied and Taffy
//! answers from its root cache. When anything did, every text leaf is marked
//! dirty, because Taffy's cache key is not exact (it leaves out the parent's
//! size): a text subtree kept across a change elsewhere can come out different
//! from a new layout. The leaves then answer from their remembered sizes, so
//! only new and edited ones reach the font system.

use acmeui_core::NodeId;
use taffy::prelude::{Size, TaffyTree};
use taffy::style::Position;
use taffy::{Style, TraversePartialTree};

use crate::id_hash::{IdMap, IdSet};
use crate::{LayoutError, LayoutKind, LayoutNode, NodeContext, TextMeasureSpec, to_taffy};

/// How a call measures text leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Measure {
    /// `compute`: text leaves are laid out with no intrinsic size.
    None,
    /// `compute_with_text`: text leaves are shaped by the font system with this
    /// `measurement_id`. The scale factor is left out on purpose: it moves
    /// rasterized pixels, not the logical sizes that layout reads.
    Text(u64),
}

/// Wrap widths remembered per text leaf. A layout usually asks a leaf for
/// fewer; one that asks for more measures some of them again.
const MEASURED_WIDTHS: usize = 4;

/// A text leaf's measure inputs and the unstyled sizes measured from them.
pub(crate) struct TextLeaf {
    pub(crate) spec: TextMeasureSpec,
    pub(crate) sizes: MeasuredSizes,
}

impl TextLeaf {
    /// Boxed: Taffy keeps a context slot for every node, text or not.
    fn boxed(spec: &TextMeasureSpec) -> Box<Self> {
        Box::new(Self {
            spec: spec.clone(),
            sizes: MeasuredSizes::default(),
        })
    }
}

/// Measured sizes by wrap width (its bits), oldest replaced first.
#[derive(Default)]
pub(crate) struct MeasuredSizes {
    entries: [Option<(Option<u32>, Size<f32>)>; MEASURED_WIDTHS],
    next: usize,
}

impl MeasuredSizes {
    /// The size at `max_width`, from `measure` if it is not remembered.
    pub(crate) fn get_or_measure(
        &mut self,
        max_width: Option<f32>,
        measure: impl FnOnce() -> Size<f32>,
    ) -> Size<f32> {
        let key = max_width.map(f32::to_bits);
        if let Some(&(_, size)) = self.entries.iter().flatten().find(|(k, _)| *k == key) {
            return size;
        }
        let size = measure();
        self.entries[self.next] = Some((key, size));
        self.next = (self.next + 1) % MEASURED_WIDTHS;
        size
    }
}

pub(crate) struct RetainedTree {
    tree: TaffyTree<NodeContext>,
    nodes: IdMap<NodeId, taffy::NodeId>,
    /// Ids reached in the current call; kept to reuse its capacity.
    seen: IdSet<NodeId>,
    /// Child lists under construction, one slice per open parent.
    scratch: Vec<taffy::NodeId>,
    text_leaves: Vec<taffy::NodeId>,
    /// Set by `sync_node` when it creates or writes a node.
    changed: bool,
    last_root: Option<taffy::NodeId>,
    last_viewport: (f32, f32),
    last_measure: Option<Measure>,
    /// The stored layouts are those of the last synced tree.
    laid_out: bool,
}

impl Default for RetainedTree {
    fn default() -> Self {
        Self {
            tree: TaffyTree::new(),
            nodes: IdMap::default(),
            seen: IdSet::default(),
            scratch: Vec::new(),
            text_leaves: Vec::new(),
            changed: false,
            last_root: None,
            last_viewport: (0.0, 0.0),
            last_measure: None,
            laid_out: false,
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

    /// Whether the layouts must be computed again. An unchanged tree keeps
    /// them, which also spares Taffy's rounding pass over every node.
    pub(crate) fn needs_layout(&self) -> bool {
        !self.laid_out
    }

    /// Record that the last synced tree has been laid out.
    pub(crate) fn finish_layout(&mut self) {
        self.laid_out = true;
    }

    /// Bring the retained tree in line with `root`, ready to be laid out in
    /// `viewport`, and return the root's Taffy node. On an error the retained
    /// state is dropped, so the next call starts from an empty tree.
    pub(crate) fn sync(
        &mut self,
        root: &LayoutNode,
        measure: Measure,
        viewport: (f32, f32),
    ) -> Result<taffy::NodeId, LayoutError> {
        self.seen.clear();
        self.text_leaves.clear();
        self.scratch.clear();
        self.changed = false;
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
        // Other fonts, or a switch between `compute` and `compute_with_text`.
        let remeasure = self.last_measure.is_some_and(|last| last != measure);
        // Another root or viewport, or a written node. See the module docs for
        // why that re-dirties text that did not change itself.
        let relayout =
            self.changed || self.last_root != Some(root_id) || self.last_viewport != viewport;
        if remeasure || (relayout && measure != Measure::None) {
            for index in 0..self.text_leaves.len() {
                let leaf = self.text_leaves[index];
                if remeasure && let Some(Some(text)) = self.tree.get_node_context_mut(leaf) {
                    text.sizes = MeasuredSizes::default();
                }
                self.dirty(leaf)?;
            }
        }
        if remeasure || relayout {
            self.laid_out = false;
        }
        self.last_root = Some(root_id);
        self.last_viewport = viewport;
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
                    .new_leaf_with_context(style, spec.map(TextLeaf::boxed))
                    .map_err(engine)?;
                self.nodes.insert(node.id, id);
                self.changed = true;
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
            self.changed = true;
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
            self.changed = true;
        }
        let current = self.tree.get_node_context(id).and_then(Option::as_ref);
        if current.map(|leaf| &leaf.spec) != spec {
            self.tree
                .set_node_context(id, spec.map(|spec| Some(TextLeaf::boxed(spec))))
                .map_err(engine)?;
            self.changed = true;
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
        self.laid_out = false;
        self.last_root = None;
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
