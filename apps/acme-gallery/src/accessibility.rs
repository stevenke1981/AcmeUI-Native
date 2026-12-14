//! Platform accessibility for the Gallery (ROADMAP 094).
//!
//! The tree is built only after assistive technology asks for it, so frames
//! cost nothing extra without a screen reader. Click and Activate run the same
//! activation as a pointer click on the target's hit region; no pointer
//! events are synthesised. Layout rectangles of the page body ignore the
//! Gallery's scroll offset, so the body is exported under a translation.
//!
//! The snackbar has its own retained tree and layout, so its IDs can repeat
//! page IDs. It is exported as a second subtree under the root with
//! [`OVERLAY_BIT`] set in every ID, and its controls are told apart from page
//! controls by their overlay messages.
//!
//! Popover panels (submenus, the dropdown list) lower only their anchor into
//! the page, so the page tree holds their widgets without bounds. When a panel
//! is painted, its layout IDs are mapped back to the widgets' retained IDs: the
//! panel's hit regions then use those IDs and the exported nodes get the
//! panel rectangles.

use super::*;
use acme_accessibility::{AccessibilityAction, AccessibilityAdapter};

/// Width of the assistive-technology focus ring, and its gap to the control.
const FOCUS_RING_WIDTH: f32 = 2.0;

/// Set in every exported snackbar ID. Page IDs and the adapter's synthetic
/// IDs (from 2^56) stay below it.
pub(super) const OVERLAY_BIT: u64 = 1 << 60;

/// The visible snackbar as AccessKit nodes, IDs already carrying [`OVERLAY_BIT`].
pub(super) struct OverlayTree {
    root: accesskit::NodeId,
    nodes: Vec<(accesskit::NodeId, accesskit::Node)>,
}

impl OverlayTree {
    /// Take `tree` (built from the snackbar's own IDs) into the overlay range.
    pub(super) fn new(tree: accesskit::TreeUpdate) -> Option<Self> {
        let lift = |id: accesskit::NodeId| accesskit::NodeId(id.0 | OVERLAY_BIT);
        let root = lift(tree.tree.as_ref()?.root);
        let nodes = tree
            .nodes
            .into_iter()
            .map(|(id, mut node)| {
                let children: Vec<_> = node.children().iter().copied().map(lift).collect();
                node.set_children(children);
                (lift(id), node)
            })
            .collect();
        Some(Self { root, nodes })
    }

    fn contains(&self, id: accesskit::NodeId) -> bool {
        self.nodes.iter().any(|(existing, _)| *existing == id)
    }
}

pub(super) struct GalleryAccessibility {
    pub(super) adapter: AccessibilityAdapter,
    /// Assistive technology has asked for the tree.
    pub(super) wanted: bool,
    /// Node assistive technology focused, kept while it stays in the tree.
    pub(super) focus: Option<NodeId>,
    /// The page's scroll view, whose children scroll by the Gallery offset.
    pub(super) scroll_view: Option<NodeId>,
    /// The visible snackbar, refreshed when it is painted.
    pub(super) overlay: Option<OverlayTree>,
    /// Page-content rectangles of open popover panel widgets, by retained ID.
    pub(super) panel_bounds: Vec<(NodeId, acme_layout::LayoutRect)>,
}

impl Default for GalleryAccessibility {
    fn default() -> Self {
        Self {
            adapter: AccessibilityAdapter::new(0),
            wanted: false,
            focus: None,
            scroll_view: None,
            overlay: None,
            panel_bounds: Vec::new(),
        }
    }
}

impl GalleryAccessibility {
    /// The user took over with a pointer press or a key: assistive-technology
    /// focus and its ring go away. Returns whether a ring was showing.
    pub(super) fn release_on_input(&mut self, event: &PlatformEvent) -> bool {
        let input = matches!(
            event,
            PlatformEvent::PointerButton { pressed: true, .. }
                | PlatformEvent::Key { pressed: true, .. }
        );
        if !input || self.focus.is_none() {
            return false;
        }
        self.focus = None;
        self.adapter.clear_widget_focus();
        true
    }

    fn contains(&self, node: NodeId) -> bool {
        let id = acme_accessibility::to_access_id(node);
        self.overlay
            .as_ref()
            .is_some_and(|overlay| overlay.contains(id))
            || self
                .adapter
                .tree_ref()
                .is_some_and(|tree| tree.nodes.iter().any(|(existing, _)| *existing == id))
    }

    /// Forget the focused node once the tree drops it, so focus returns to
    /// the root and cannot land on a later widget that reuses the ID.
    pub(super) fn sync_focus(&mut self) {
        match self.focus.filter(|node| self.contains(*node)) {
            Some(node) => self.adapter.focus_widget(node),
            None => {
                self.focus = None;
                self.adapter.clear_widget_focus();
            }
        }
    }
}

impl Gallery {
    /// The tree for the platform adapter; the first call starts building it.
    pub(super) fn accessibility_tree_update(&mut self) -> Option<accesskit::TreeUpdate> {
        self.accessibility.wanted = true;
        let mut tree = self.accessibility.adapter.build_tree_update()?;
        for (node, rect) in &self.accessibility.panel_bounds {
            let id = acme_accessibility::to_access_id(*node);
            if let Some((_, exported)) = tree.nodes.iter_mut().find(|(existing, _)| *existing == id)
            {
                exported.set_bounds(accesskit::Rect {
                    x0: f64::from(rect.x),
                    y0: f64::from(rect.y),
                    x1: f64::from(rect.x + rect.width),
                    y1: f64::from(rect.y + rect.height),
                });
            }
        }
        if let Some(scroll_view) = self.accessibility.scroll_view {
            scroll_page_body(&mut tree, scroll_view, self.scroll);
        }
        if let Some(overlay) = &self.accessibility.overlay {
            let root = tree.tree.as_ref().map(|t| t.root);
            if let Some((_, node)) = tree.nodes.iter_mut().find(|(id, _)| Some(*id) == root) {
                node.push_child(overlay.root);
            }
            tree.nodes.extend(overlay.nodes.iter().cloned());
            // The adapter only knows page nodes; a focused snackbar node is set here.
            if let Some(focus) = self
                .accessibility
                .focus
                .map(acme_accessibility::to_access_id)
                && overlay.contains(focus)
            {
                tree.focus = focus;
            }
        }
        Some(tree)
    }

    /// Handle one assistive-technology request. Returns `true` to redraw.
    pub(super) fn accessibility_request(&mut self, request: &accesskit::ActionRequest) -> bool {
        let Some(action) = AccessibilityAction::from_request(request) else {
            return false;
        };
        match action {
            AccessibilityAction::Focus(node) => {
                if !self.accessibility.contains(node) {
                    return false;
                }
                self.accessibility.focus = Some(node);
                self.accessibility.sync_focus();
                true
            }
            AccessibilityAction::Click(node) | AccessibilityAction::Activate(node) => {
                let Some(index) = self.hit_index_of(node) else {
                    // Not a control: nothing to activate.
                    return false;
                };
                self.accessibility.focus = Some(node);
                self.activate(index);
                true
            }
            AccessibilityAction::ScrollIntoView(node) => self.scroll_into_view(node),
            // Text entry (the Mobile search) is owned by its own host; trees
            // and tables expose no expandable rows here.
            AccessibilityAction::SetValue(..)
            | AccessibilityAction::Expand(_)
            | AccessibilityAction::Collapse(_) => false,
        }
    }

    /// Outline the control assistive technology focused, in the theme's ring
    /// colour, where it is painted: page controls move with the scroll and
    /// are clipped to the viewport.
    pub(super) fn paint_accessibility_focus(&self, painter: &mut Painter<'_>, theme: &Theme) {
        let Some(index) = self
            .accessibility
            .focus
            .and_then(|node| self.hit_index_of(node))
        else {
            return;
        };
        let region = &self.button_info[index];
        let [x, y, w, h] = region.rect;
        let gap = FOCUS_RING_WIDTH;
        let ring = Rect::new(x - gap, y - gap, w + 2.0 * gap, h + 2.0 * gap);
        let style = acme_core::RectStyle {
            fill: acme_core::Color::TRANSPARENT,
            radius: theme.radii.md + gap,
            border_width: FOCUS_RING_WIDTH,
            border_color: theme_color(theme.colors.ring),
        };
        if region.scrolled {
            let [cx, cy, cw, ch] = self.viewport_clip;
            let scroll = self.scroll;
            painter.with_clip(Rect::new(cx, cy, cw, ch), |painter| {
                painter.with_offset(0.0, -scroll, |painter| {
                    painter.rect(ring, style);
                });
            });
        } else {
            painter.rect(ring, style);
        }
    }

    /// The hit region of an exported control: snackbar IDs carry
    /// [`OVERLAY_BIT`] and match only snackbar regions, page IDs only page ones.
    pub(super) fn hit_index_of(&self, node: NodeId) -> Option<usize> {
        let overlay = node.get() & OVERLAY_BIT != 0;
        let raw = NodeId::new(node.get() & !OVERLAY_BIT);
        self.hit_nodes
            .iter()
            .zip(&self.button_info)
            .position(|(hit, region)| {
                *hit == raw && snackbar::is_overlay_action(region.message) == overlay
            })
    }

    /// Scroll a control inside the page content into the viewport.
    fn scroll_into_view(&mut self, node: NodeId) -> bool {
        let Some((rect, scrolled)) = self.hit_index_of(node).map(|index| {
            (
                self.button_info[index].rect,
                self.button_info[index].scrolled,
            )
        }) else {
            return false;
        };
        if !scrolled {
            return false;
        }
        let [_, top, _, height] = self.viewport_clip;
        let [_, y, _, h] = rect;
        let visible = (self.scroll + top)..(self.scroll + top + height);
        let next = if y < visible.start {
            y - top
        } else if y + h > visible.end {
            y + h - top - height
        } else {
            return false;
        };
        self.scroll = next.clamp(0.0, self.max_scroll);
        self.sync_hit_layer();
        true
    }
}

/// Move the scroll view's children up by `scroll`, as they are painted.
fn scroll_page_body(tree: &mut accesskit::TreeUpdate, scroll_view: NodeId, scroll: f32) {
    if scroll == 0.0 {
        return;
    }
    let id = acme_accessibility::to_access_id(scroll_view);
    let Some(children) = tree
        .nodes
        .iter()
        .find(|(node, _)| *node == id)
        .map(|(_, node)| node.children().to_vec())
    else {
        return;
    };
    let offset = accesskit::Affine::translate((0.0, -f64::from(scroll)));
    for (node_id, node) in &mut tree.nodes {
        if children.contains(node_id) {
            let transform = node
                .transform()
                .map_or(offset, |existing| offset * *existing);
            node.set_transform(transform);
        }
    }
}

/// Map each layout ID of a detached panel to the retained ID of its widget.
/// Popover and Tooltip lower to their first child's layout node. A subtree
/// whose layout children do not pair one-to-one with its widget children is
/// left unmapped rather than guessed.
pub(super) fn panel_ids(
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
    binding: &acme_widgets::retained_binding::RetainedBinding<'_>,
    out: &mut Vec<(NodeId, NodeId)>,
) {
    let widget = match widget {
        WidgetNode::Popover(popover) => match popover.children.first() {
            Some(anchor) => anchor,
            None => return,
        },
        WidgetNode::Tooltip(tooltip) => &*tooltip.child,
        other => other,
    };
    if let Some(id) = binding.id_for(widget) {
        out.push((layout.id, id));
    }
    let children = widget.children();
    if children.len() == layout.children.len() {
        for (child, child_layout) in children.iter().zip(&layout.children) {
            panel_ids(child, child_layout, binding, out);
        }
    }
}
