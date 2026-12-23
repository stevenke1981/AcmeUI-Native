//! Immediate-mode hit-testing bridge connecting [`WidgetNode`], [`LayoutSnapshot`],
//! [`acmeui_core::HitTestLayer`], and [`acmeui_core::ClickDetector`].

use crate::WidgetNode;
use crate::canvas::{CanvasPointer, CanvasPointerFn};
use crate::painter_bridge::{
    OVERLAY_SYNTHETIC_BASE, default_layout_context, layout_detached_subtree, node_logical_rect,
    resolve_dialog_geometry, resolve_menu_geometry, resolve_popover_overlay,
    resolved_cell_snapshot,
};
use crate::retained_binding::RetainedBinding;
use acmeui_core::{
    ClickDetector, CursorHint, HitBehavior, HitRegionSpec, HitResult, HitTestLayer, HitZLayer,
    Logical, NodeId, Point, PointerOutcome, Rect,
};
use acmeui_layout::{LayoutNode, LayoutSnapshot, WidgetLayoutContext};
use std::collections::HashMap;
use std::sync::Arc;

/// Outcome of routing pointer events against a [`HitTestLayer`] and message table.
#[derive(Clone, Debug, PartialEq)]
pub struct DispatchedPointerEvents<M> {
    /// Raw outcomes returned by [`ClickDetector`].
    pub outcomes: Vec<PointerOutcome>,
    /// Application messages emitted by primary clicks in `outcomes`.
    pub messages: Vec<M>,
    /// Currently hovered node after handling the event.
    pub hovered: Option<NodeId>,
    /// Currently pressed node after handling the event.
    pub pressed: Option<NodeId>,
    /// Effective pointer cursor hint after handling the event.
    pub cursor: CursorHint,
}

/// A canvas with a pointer callback and where it is on screen.
pub struct PointerRegion<M> {
    /// The whole canvas in viewport coordinates, before any clip.
    pub bounds: Rect<Logical>,
    pub callback: Arc<CanvasPointerFn<M>>,
}

impl<M> Clone for PointerRegion<M> {
    fn clone(&self) -> Self {
        Self {
            bounds: self.bounds,
            callback: Arc::clone(&self.callback),
        }
    }
}

impl<M> std::fmt::Debug for PointerRegion<M> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PointerRegion")
            .field("bounds", &self.bounds)
            .finish_non_exhaustive()
    }
}

/// The callback and the place of a press, held by the detector for its drag.
struct Grab<M> {
    callback: Arc<CanvasPointerFn<M>>,
    start: Point<Logical>,
}

/// The messages of canvas pointer callbacks for primary-button presses and
/// drags in `outcomes`, which come from `detector`; `region` finds the canvas
/// of a node. A drag uses the callback of its press and the current bounds.
pub fn pointer_messages<M: 'static>(
    detector: &mut ClickDetector,
    outcomes: &[PointerOutcome],
    region: impl Fn(NodeId) -> Option<PointerRegion<M>>,
) -> Vec<M> {
    let xy = |p: Point<Logical>| [p.x.get(), p.y.get()];
    outcomes
        .iter()
        .filter_map(|outcome| {
            let (id, at) = match *outcome {
                PointerOutcome::Pressed {
                    id, button, point, ..
                } => {
                    let pressed = region(id).filter(|_| button == 0);
                    detector.hold(pressed.map(|r| {
                        Arc::new(Grab {
                            callback: r.callback,
                            start: point,
                        }) as _
                    }));
                    (id, point)
                }
                PointerOutcome::DragStart {
                    id, current_point, ..
                }
                | PointerOutcome::DragMove {
                    id, current_point, ..
                } => (id, current_point),
                PointerOutcome::Released { .. } | PointerOutcome::Cancelled { .. } => {
                    detector.hold(None);
                    return None;
                }
                _ => return None,
            };
            let grab = detector.held()?.downcast_ref::<Grab<M>>()?;
            let bounds = region(id)?.bounds;
            let origin = xy(bounds.origin);
            let local = |p: Point<Logical>| [xy(p)[0] - origin[0], xy(p)[1] - origin[1]];
            Some((grab.callback)(CanvasPointer {
                position: local(at),
                start: local(grab.start),
                size: [bounds.size.width.get(), bounds.size.height.get()],
            }))
        })
        .collect()
}

/// What the collected regions send.
struct Bindings<M> {
    clicks: HashMap<NodeId, M>,
    pointers: HashMap<NodeId, PointerRegion<M>>,
}

impl<M> Bindings<M> {
    fn insert(&mut self, id: NodeId, message: M) {
        self.clicks.insert(id, message);
    }
}

/// Built hit-test layer paired with clickable `NodeId -> M` message resolution.
#[derive(Clone, Debug)]
pub struct HitRegistry<M> {
    pub layer: HitTestLayer,
    pub messages: HashMap<NodeId, M>,
    /// Canvases with an enabled pointer callback (ROADMAP 237).
    pub pointers: HashMap<NodeId, PointerRegion<M>>,
}

impl<M> Default for HitRegistry<M> {
    fn default() -> Self {
        Self {
            layer: HitTestLayer::new(),
            messages: HashMap::new(),
            pointers: HashMap::new(),
        }
    }
}

impl<M: Clone> HitRegistry<M> {
    /// Perform a single hit test at `point`.
    pub fn hit_test(&self, point: Point<Logical>) -> Option<HitResult> {
        self.layer.hit_test(point)
    }

    /// Resolve the message bound to `id`, if any.
    pub fn message_for(&self, id: NodeId) -> Option<&M> {
        self.messages.get(&id)
    }

    /// Forward a pointer move through `detector` and collect hover/drag state.
    pub fn handle_pointer_move(
        &self,
        detector: &mut ClickDetector,
        point: Point<Logical>,
    ) -> DispatchedPointerEvents<M>
    where
        M: 'static,
    {
        let events = dispatch_pointer_move(detector, &self.layer, &self.messages, point);
        self.with_pointer_messages(detector, events)
    }

    /// Forward a pointer button transition through `detector` and resolve emitted messages.
    pub fn handle_pointer_button(
        &self,
        detector: &mut ClickDetector,
        button: u16,
        pressed: bool,
        point: Point<Logical>,
        time_secs: f64,
    ) -> DispatchedPointerEvents<M>
    where
        M: 'static,
    {
        let events = dispatch_pointer_button(
            detector,
            &self.layer,
            &self.messages,
            button,
            pressed,
            point,
            time_secs,
        );
        self.with_pointer_messages(detector, events)
    }

    fn with_pointer_messages(
        &self,
        detector: &mut ClickDetector,
        mut events: DispatchedPointerEvents<M>,
    ) -> DispatchedPointerEvents<M>
    where
        M: 'static,
    {
        let region = |id| self.pointers.get(&id).cloned();
        let sent = pointer_messages(detector, &events.outcomes, region);
        events.messages.extend(sent);
        events
    }
}

/// Build a [`HitRegistry`] from a widget tree, its matching [`LayoutNode`], [`LayoutSnapshot`],
/// and viewport bounds (used for full-screen modal scrims).
pub fn build_hit_layer<M: Clone>(
    widget: &WidgetNode<M>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    viewport: Rect<Logical>,
) -> HitRegistry<M> {
    let empty_scroll = HashMap::new();
    build_hit_layer_with_scroll(widget, layout, snapshot, viewport, &empty_scroll)
}

/// Build a [`HitRegistry`] with explicit per-`ScrollView` scroll offsets `(scroll_x, scroll_y)`.
pub fn build_hit_layer_with_scroll<M: Clone>(
    widget: &WidgetNode<M>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    viewport: Rect<Logical>,
    scroll_offsets: &HashMap<NodeId, (f32, f32)>,
) -> HitRegistry<M> {
    build_hit_layer_with_context_and_scroll(
        widget,
        layout,
        &default_layout_context(),
        snapshot,
        viewport,
        scroll_offsets,
    )
}

/// Build a [`HitRegistry`] using an explicit [`WidgetLayoutContext`] for
/// detached overlay and compound-cell geometry resolution.
pub fn build_hit_layer_with_context<M: Clone>(
    widget: &WidgetNode<M>,
    layout: &LayoutNode,
    context: &WidgetLayoutContext,
    snapshot: &LayoutSnapshot,
    viewport: Rect<Logical>,
) -> HitRegistry<M> {
    let empty_scroll = HashMap::new();
    build_hit_layer_with_context_and_scroll(
        widget,
        layout,
        context,
        snapshot,
        viewport,
        &empty_scroll,
    )
}

/// Build a [`HitRegistry`] combining an explicit [`WidgetLayoutContext`] with
/// per-`ScrollView` `scroll_offsets`.
pub fn build_hit_layer_with_context_and_scroll<M: Clone>(
    widget: &WidgetNode<M>,
    layout: &LayoutNode,
    context: &WidgetLayoutContext,
    snapshot: &LayoutSnapshot,
    viewport: Rect<Logical>,
    scroll_offsets: &HashMap<NodeId, (f32, f32)>,
) -> HitRegistry<M> {
    let mut layer = HitTestLayer::new();
    let mut messages = Bindings {
        clicks: HashMap::new(),
        pointers: HashMap::new(),
    };
    let mut next_synthetic = OVERLAY_SYNTHETIC_BASE;
    collect_hit_regions(
        widget,
        layout,
        context,
        snapshot,
        viewport,
        scroll_offsets,
        HitZLayer::Base.z_value(),
        &mut layer,
        &mut messages,
        &mut next_synthetic,
    );
    HitRegistry {
        layer,
        messages: messages.clicks,
        pointers: messages.pointers,
    }
}

/// Convenience builder deriving the [`LayoutNode`] sequentially from `root_id`.
pub fn build_hit_layer_from_root_id<M: Clone>(
    widget: &WidgetNode<M>,
    root_id: NodeId,
    snapshot: &LayoutSnapshot,
    viewport: Rect<Logical>,
) -> HitRegistry<M> {
    let layout = widget.to_layout(root_id);
    build_hit_layer(widget, &layout, snapshot, viewport)
}

/// Convenience builder deriving the [`LayoutNode`] from a [`RetainedBinding`].
pub fn build_hit_layer_with_binding<M: Clone>(
    widget: &WidgetNode<M>,
    binding: &RetainedBinding<'_>,
    context: &WidgetLayoutContext,
    snapshot: &LayoutSnapshot,
    viewport: Rect<Logical>,
) -> HitRegistry<M> {
    let layout = widget.to_layout_with_binding(binding, context);
    build_hit_layer_with_context(widget, &layout, context, snapshot, viewport)
}

/// Extract application messages for primary-button [`PointerOutcome::Clicked`] events.
pub fn dispatch_pointer_outcomes<M: Clone>(
    outcomes: &[PointerOutcome],
    messages: &HashMap<NodeId, M>,
) -> Vec<M> {
    let mut emitted = Vec::new();
    for outcome in outcomes {
        if let PointerOutcome::Clicked { id, button, .. } = outcome
            && *button == 0
            && let Some(msg) = messages.get(id)
        {
            emitted.push(msg.clone());
        }
    }
    emitted
}

/// Process a pointer move with `detector`, `layer`, and `messages`. Canvas
/// pointer callbacks need [`HitRegistry::handle_pointer_move`].
pub fn dispatch_pointer_move<M: Clone>(
    detector: &mut ClickDetector,
    layer: &HitTestLayer,
    messages: &HashMap<NodeId, M>,
    point: Point<Logical>,
) -> DispatchedPointerEvents<M> {
    let outcomes = detector.on_pointer_move(layer, point);
    let emitted = dispatch_pointer_outcomes(&outcomes, messages);
    DispatchedPointerEvents {
        outcomes,
        messages: emitted,
        hovered: detector.hovered(),
        pressed: detector.pressed(),
        cursor: detector.cursor(),
    }
}

/// Process a pointer button press/release with `detector`, `layer`, and
/// `messages`. Canvas pointer callbacks need
/// [`HitRegistry::handle_pointer_button`].
pub fn dispatch_pointer_button<M: Clone>(
    detector: &mut ClickDetector,
    layer: &HitTestLayer,
    messages: &HashMap<NodeId, M>,
    button: u16,
    pressed: bool,
    point: Point<Logical>,
    time_secs: f64,
) -> DispatchedPointerEvents<M> {
    let outcomes = detector.on_pointer_button(layer, button, pressed, point, time_secs);
    let emitted = dispatch_pointer_outcomes(&outcomes, messages);
    DispatchedPointerEvents {
        outcomes,
        messages: emitted,
        hovered: detector.hovered(),
        pressed: detector.pressed(),
        cursor: detector.cursor(),
    }
}

fn has_area(rect: Rect<Logical>) -> bool {
    rect.size.width.get() > 0.0 && rect.size.height.get() > 0.0
}

fn next_overlay_z(active_z: i32, floor: HitZLayer) -> i32 {
    if active_z >= floor.z_value() {
        active_z.saturating_add(1)
    } else {
        floor.z_value()
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_dialog_hits<M: Clone>(
    d: &crate::Dialog<M>,
    dismiss: Option<(NodeId, &M)>,
    layout: &LayoutNode,
    context: &WidgetLayoutContext,
    snapshot: &LayoutSnapshot,
    viewport: Rect<Logical>,
    scroll_offsets: &HashMap<NodeId, (f32, f32)>,
    active_z: i32,
    layer: &mut HitTestLayer,
    messages: &mut Bindings<M>,
    next_synthetic: &mut u64,
) {
    if d.open {
        let scrim_z = next_overlay_z(active_z, HitZLayer::Modal);
        if d.modal && has_area(viewport) {
            layer.with_z_index(scrim_z, |layer| {
                if let Some((id, message)) = dismiss {
                    layer.push_viewport_region(
                        HitRegionSpec::rect(id, viewport).behavior(HitBehavior::Opaque),
                    );
                    messages.insert(id, message.clone());
                } else {
                    layer.push_region(
                        HitRegionSpec::rect(layout.id, viewport)
                            .enabled(false)
                            .behavior(HitBehavior::Opaque),
                    );
                }
            });
        }
        let (dialog_rect, detached) =
            resolve_dialog_geometry(d, layout, snapshot, context, next_synthetic);
        let modal_content_z = scrim_z.saturating_add(1);
        layer.with_z_index(modal_content_z, |layer| {
            if has_area(dialog_rect) {
                layer.push_region(
                    HitRegionSpec::rect(layout.id, dialog_rect)
                        .enabled(false)
                        .behavior(HitBehavior::Opaque),
                );
            }
            if let Some((content_layout, content_snapshot)) = detached {
                collect_hit_regions(
                    &d.content,
                    &content_layout,
                    context,
                    &content_snapshot,
                    viewport,
                    scroll_offsets,
                    modal_content_z,
                    layer,
                    messages,
                    next_synthetic,
                );
            } else if let Some(content_layout) = layout.children.first() {
                collect_hit_regions(
                    &d.content,
                    content_layout,
                    context,
                    snapshot,
                    viewport,
                    scroll_offsets,
                    modal_content_z,
                    layer,
                    messages,
                    next_synthetic,
                );
            }
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_hit_regions<M: Clone>(
    widget: &WidgetNode<M>,
    layout: &LayoutNode,
    context: &WidgetLayoutContext,
    snapshot: &LayoutSnapshot,
    viewport: Rect<Logical>,
    scroll_offsets: &HashMap<NodeId, (f32, f32)>,
    active_z: i32,
    layer: &mut HitTestLayer,
    messages: &mut Bindings<M>,
    next_synthetic: &mut u64,
) {
    match widget {
        WidgetNode::Tooltip(t) => {
            collect_hit_regions(
                &t.child,
                layout,
                context,
                snapshot,
                viewport,
                scroll_offsets,
                active_z,
                layer,
                messages,
                next_synthetic,
            );
        }
        WidgetNode::Popover(p) => {
            if let Some(anchor) = p.children.first() {
                collect_hit_regions(
                    anchor,
                    layout,
                    context,
                    snapshot,
                    viewport,
                    scroll_offsets,
                    active_z,
                    layer,
                    messages,
                    next_synthetic,
                );
            }
            if p.open
                && let Some(content) = p.children.get(1)
            {
                if let Some((overlay_rect, content_layout, overlay_snapshot)) =
                    resolve_popover_overlay(p, layout, snapshot, context, next_synthetic)
                {
                    let overlay_box_id = NodeId::new(*next_synthetic);
                    *next_synthetic = (*next_synthetic).saturating_add(1);
                    let overlay_z = next_overlay_z(active_z, HitZLayer::Overlay);
                    layer.with_z_index(overlay_z, |layer| {
                        if has_area(overlay_rect) {
                            layer.push_region(
                                HitRegionSpec::rect(overlay_box_id, overlay_rect)
                                    .enabled(false)
                                    .behavior(HitBehavior::Opaque),
                            );
                        }
                        collect_hit_regions(
                            content,
                            &content_layout,
                            context,
                            &overlay_snapshot,
                            viewport,
                            scroll_offsets,
                            overlay_z,
                            layer,
                            messages,
                            next_synthetic,
                        );
                    });
                }
            }
        }
        WidgetNode::Button(b) => {
            if let Some(rect) = node_logical_rect(snapshot, layout.id)
                && has_area(rect)
            {
                let cursor = if b.disabled {
                    CursorHint::NotAllowed
                } else {
                    CursorHint::Pointer
                };
                layer.push_region(
                    HitRegionSpec::rect(layout.id, rect)
                        .enabled(!b.disabled)
                        .behavior(HitBehavior::Opaque)
                        .cursor(cursor),
                );
                if let Some(msg) = b.activate() {
                    messages.insert(layout.id, msg.clone());
                }
            }
        }
        WidgetNode::TextInput(ti) => {
            if let Some(rect) = node_logical_rect(snapshot, layout.id)
                && has_area(rect)
            {
                let cursor = if ti.disabled {
                    CursorHint::NotAllowed
                } else {
                    CursorHint::Text
                };
                layer.push_region(
                    HitRegionSpec::rect(layout.id, rect)
                        .enabled(!ti.disabled)
                        .behavior(HitBehavior::Opaque)
                        .cursor(cursor),
                );
                if !ti.disabled
                    && let Some(msg) = &ti.message
                {
                    messages.insert(layout.id, msg.clone());
                }
            }
        }
        WidgetNode::Canvas(c) => {
            if let Some(rect) = node_logical_rect(snapshot, layout.id)
                && has_area(rect)
                && (c.is_interactive() || c.cursor.is_some())
            {
                let default_cursor = if c.disabled {
                    CursorHint::NotAllowed
                } else if c.is_interactive() {
                    CursorHint::Pointer
                } else {
                    CursorHint::Default
                };
                let behavior = if c.is_interactive() {
                    HitBehavior::Opaque
                } else {
                    HitBehavior::Translucent
                };
                layer.push_region(
                    HitRegionSpec::rect(layout.id, rect)
                        .enabled(!c.disabled)
                        .behavior(behavior)
                        .cursor(c.cursor.unwrap_or(default_cursor)),
                );
                if let Some(msg) = c.activate() {
                    messages.insert(layout.id, msg.clone());
                }
                if let Some(callback) = c.pointer() {
                    let (dx, dy) = layer.current_offset();
                    let bounds = Rect::new(
                        rect.origin.x.get() + dx,
                        rect.origin.y.get() + dy,
                        rect.size.width.get(),
                        rect.size.height.get(),
                    );
                    let callback = Arc::clone(callback);
                    messages
                        .pointers
                        .insert(layout.id, PointerRegion { bounds, callback });
                }
            }
        }
        WidgetNode::Column(c) if crate::overlay::is_backdrop(c) => {
            let (Some(message), [panel], [child_layout]) = (
                &c.message,
                c.children.as_slice(),
                layout.children.as_slice(),
            ) else {
                return;
            };
            if let WidgetNode::Dialog(d) = panel {
                collect_dialog_hits(
                    d,
                    Some((layout.id, message)),
                    child_layout,
                    context,
                    snapshot,
                    viewport,
                    scroll_offsets,
                    active_z,
                    layer,
                    messages,
                    next_synthetic,
                );
                return;
            }
            let z = next_overlay_z(active_z, HitZLayer::Overlay);
            layer.with_z_index(z, |layer| {
                layer.push_viewport_region(
                    HitRegionSpec::rect(layout.id, viewport).behavior(HitBehavior::Opaque),
                );
                messages.insert(layout.id, message.clone());
                if let Some(rect) = node_logical_rect(snapshot, child_layout.id) {
                    layer.push_region(
                        HitRegionSpec::rect(child_layout.id, rect)
                            .enabled(false)
                            .behavior(HitBehavior::Opaque),
                    );
                }
                collect_hit_regions(
                    panel,
                    child_layout,
                    context,
                    snapshot,
                    viewport,
                    scroll_offsets,
                    z,
                    layer,
                    messages,
                    next_synthetic,
                );
            });
        }
        WidgetNode::Row(c) | WidgetNode::Column(c) | WidgetNode::Stack(c) => {
            layer.with_node(layout.id, |layer| {
                if let Some(msg) = &c.message
                    && let Some(rect) = node_logical_rect(snapshot, layout.id)
                    && has_area(rect)
                {
                    layer.push_region(
                        HitRegionSpec::rect(layout.id, rect)
                            .enabled(true)
                            .behavior(HitBehavior::Opaque)
                            .cursor(CursorHint::Pointer),
                    );
                    messages.insert(layout.id, msg.clone());
                }
                for (child, child_layout) in c.children.iter().zip(&layout.children) {
                    collect_hit_regions(
                        child,
                        child_layout,
                        context,
                        snapshot,
                        viewport,
                        scroll_offsets,
                        active_z,
                        layer,
                        messages,
                        next_synthetic,
                    );
                }
            });
        }
        WidgetNode::ScrollView(sv) => {
            layer.with_node(layout.id, |layer| {
                if let Some(rect) = node_logical_rect(snapshot, layout.id) {
                    let (sx, sy) = scroll_offsets
                        .get(&layout.id)
                        .copied()
                        .unwrap_or((0.0, 0.0));
                    layer.with_scroll_viewport(rect, sx, sy, |layer| {
                        for (child, child_layout) in sv.children.iter().zip(&layout.children) {
                            collect_hit_regions(
                                child,
                                child_layout,
                                context,
                                snapshot,
                                viewport,
                                scroll_offsets,
                                active_z,
                                layer,
                                messages,
                                next_synthetic,
                            );
                        }
                    });
                } else {
                    for (child, child_layout) in sv.children.iter().zip(&layout.children) {
                        collect_hit_regions(
                            child,
                            child_layout,
                            context,
                            snapshot,
                            viewport,
                            scroll_offsets,
                            active_z,
                            layer,
                            messages,
                            next_synthetic,
                        );
                    }
                }
            });
        }
        WidgetNode::Dialog(d) => collect_dialog_hits(
            d,
            None,
            layout,
            context,
            snapshot,
            viewport,
            scroll_offsets,
            active_z,
            layer,
            messages,
            next_synthetic,
        ),
        WidgetNode::Menu(m) => {
            if let Some(geom) = resolve_menu_geometry(m, layout, snapshot, context)
                && has_area(geom.container_rect)
            {
                let menu_z = next_overlay_z(active_z, HitZLayer::Overlay);
                layer.with_z_index(menu_z, |layer| {
                    layer.with_node(layout.id, |layer| {
                        layer.push_region(
                            HitRegionSpec::rect(layout.id, geom.container_rect)
                                .enabled(false)
                                .behavior(HitBehavior::Opaque),
                        );
                        for (item, item_layout) in m.items.iter().zip(&geom.items) {
                            if item.separator || !has_area(item_layout.rect) {
                                continue;
                            }
                            let item_id = NodeId::new(*next_synthetic);
                            *next_synthetic = (*next_synthetic).saturating_add(1);
                            let cursor = if item.disabled {
                                CursorHint::NotAllowed
                            } else {
                                CursorHint::Pointer
                            };
                            layer.push_region(
                                HitRegionSpec::rect(item_id, item_layout.rect)
                                    .enabled(!item.disabled)
                                    .behavior(HitBehavior::Opaque)
                                    .cursor(cursor)
                                    .tag(item_layout.index as u64),
                            );
                            if let Some(msg) = item.activate() {
                                messages.insert(item_id, msg.clone());
                            }
                        }
                    });
                });
            }
        }
        WidgetNode::Card(_)
        | WidgetNode::VirtualList(_)
        | WidgetNode::NavRail(_)
        | WidgetNode::Sidebar(_)
        | WidgetNode::TabBar(_)
        | WidgetNode::Breadcrumb(_) => {
            layer.with_node(layout.id, |layer| {
                for (child, child_layout) in widget.children().iter().zip(&layout.children) {
                    collect_hit_regions(
                        child,
                        child_layout,
                        context,
                        snapshot,
                        viewport,
                        scroll_offsets,
                        active_z,
                        layer,
                        messages,
                        next_synthetic,
                    );
                }
            });
        }
        WidgetNode::Table(t) => {
            layer.with_node(layout.id, |layer| {
                let table_rect = node_logical_rect(snapshot, layout.id);
                let col_widths: Vec<f32> = t.columns.iter().map(|c| c.width).collect();
                let skip_headers = layout.children.len().saturating_sub(t.rows.len());
                for (row, row_layout) in
                    t.rows.iter().zip(layout.children.iter().skip(skip_headers))
                {
                    let row_rect = node_logical_rect(snapshot, row_layout.id);
                    let col_count = row.cells.len();
                    for (col_idx, (cell, cell_layout)) in
                        row.cells.iter().zip(&row_layout.children).enumerate()
                    {
                        collect_table_grid_cell(
                            cell,
                            cell_layout,
                            table_rect,
                            row_rect,
                            &col_widths,
                            col_idx,
                            col_count,
                            snapshot,
                            viewport,
                            scroll_offsets,
                            active_z,
                            context,
                            layer,
                            messages,
                            next_synthetic,
                        );
                    }
                }
            });
        }
        WidgetNode::DataGrid(g) => {
            layer.with_node(layout.id, |layer| {
                let table_rect = node_logical_rect(snapshot, layout.id);
                let col_widths: Vec<f32> = g.columns.iter().map(|c| c.width).collect();
                let skip_headers = layout.children.len().saturating_sub(g.rows.len());
                for (row, row_layout) in
                    g.rows.iter().zip(layout.children.iter().skip(skip_headers))
                {
                    let row_rect = node_logical_rect(snapshot, row_layout.id);
                    let col_count = row.cells.len();
                    for (col_idx, (cell, cell_layout)) in
                        row.cells.iter().zip(&row_layout.children).enumerate()
                    {
                        collect_table_grid_cell(
                            cell,
                            cell_layout,
                            table_rect,
                            row_rect,
                            &col_widths,
                            col_idx,
                            col_count,
                            snapshot,
                            viewport,
                            scroll_offsets,
                            active_z,
                            context,
                            layer,
                            messages,
                            next_synthetic,
                        );
                    }
                }
            });
        }
        // ROADMAP 205: each visible node's content takes hits in its row.
        WidgetNode::Tree(t) => {
            layer.with_node(layout.id, |layer| {
                for ((node, _), row_layout) in
                    t.visible_tree_nodes().into_iter().zip(&layout.children)
                {
                    if let Some(content_layout) = row_layout.children.first() {
                        collect_hit_regions(
                            &node.content,
                            content_layout,
                            context,
                            snapshot,
                            viewport,
                            scroll_offsets,
                            active_z,
                            layer,
                            messages,
                            next_synthetic,
                        );
                    }
                }
            });
        }
        WidgetNode::Label(_) | WidgetNode::Separator(_) => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_table_grid_cell<M: Clone>(
    cell: &WidgetNode<M>,
    cell_layout: &LayoutNode,
    table_rect: Option<Rect<Logical>>,
    row_rect: Option<Rect<Logical>>,
    col_widths: &[f32],
    col_idx: usize,
    col_count: usize,
    snapshot: &LayoutSnapshot,
    viewport: Rect<Logical>,
    scroll_offsets: &HashMap<NodeId, (f32, f32)>,
    active_z: i32,
    ctx: &WidgetLayoutContext,
    layer: &mut HitTestLayer,
    messages: &mut Bindings<M>,
    next_synthetic: &mut u64,
) {
    let Some((cell_rect, override_snap)) = resolved_cell_snapshot(
        table_rect,
        row_rect,
        col_widths,
        col_idx,
        col_count,
        cell_layout,
        snapshot,
    ) else {
        return;
    };
    if !cell.children().is_empty() && cell_layout.children.is_empty() {
        if let Some((sub_layout, sub_snapshot)) = layout_detached_subtree(
            cell,
            ctx,
            cell_rect.origin.x.get(),
            cell_rect.origin.y.get(),
            cell_rect.size.width.get(),
            cell_rect.size.height.get(),
            next_synthetic,
        ) {
            collect_hit_regions(
                cell,
                &sub_layout,
                ctx,
                &sub_snapshot,
                viewport,
                scroll_offsets,
                active_z,
                layer,
                messages,
                next_synthetic,
            );
        }
    } else {
        let snap = override_snap.as_ref().unwrap_or(snapshot);
        collect_hit_regions(
            cell,
            cell_layout,
            ctx,
            snap,
            viewport,
            scroll_offsets,
            active_z,
            layer,
            messages,
            next_synthetic,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        button, canvas, column, dialog, label, nav_item, nav_rail, row, scroll_view, sidebar,
        stack, tab_bar, text_input,
    };
    use acmeui_layout::{LayoutEngine, WidgetLayoutContext};

    fn test_ctx() -> WidgetLayoutContext {
        WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 20.0,
            label_font_size: 13.0,
            control_height: 36.0,
            scale_factor: 1.0,
        }
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Msg {
        Back,
        Front,
        CanvasTap,
        RowTap,
        Tab(usize),
        Nav(usize),
        SidebarBtn,
        InputFocus,
        First,
        Second,
    }

    fn viewport_rect(w: f32, h: f32) -> Rect<Logical> {
        Rect::new(0.0, 0.0, w, h)
    }

    #[test]
    fn stack_z_order_occlusion_picks_topmost_child() {
        let root = stack::<Msg>()
            .size(200.0, 100.0)
            .child(button::<Msg>("back", "Back").on_click(Msg::Back))
            .child(
                canvas::<Msg>()
                    .key("front")
                    .size(200.0, 100.0)
                    .on_click(Msg::Front),
            )
            .build();

        let layout = root.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new()
            .compute(&layout, (200.0, 100.0))
            .unwrap();
        let registry = build_hit_layer(&root, &layout, &snapshot, viewport_rect(200.0, 100.0));

        let mut detector = ClickDetector::new();
        let center = Point::new(50.0, 20.0);
        let mv = registry.handle_pointer_move(&mut detector, center);
        assert_eq!(mv.cursor, CursorHint::Pointer);

        let _ = registry.handle_pointer_button(&mut detector, 0, true, center, 0.1);
        let up = registry.handle_pointer_button(&mut detector, 0, false, center, 0.2);
        assert_eq!(up.messages, vec![Msg::Front]);
    }

    #[test]
    fn scroll_view_clips_outside_items_and_shifts_scrolled_items() {
        let root = scroll_view::<Msg>("sv")
            .viewport_height(50.0)
            .child(button::<Msg>("b1", "One button").on_click(Msg::First))
            .child(button::<Msg>("b2", "Two button").on_click(Msg::Second))
            .build();

        let layout = root.to_layout_with_context(NodeId::new(1), &test_ctx());
        let snapshot = LayoutEngine::new()
            .compute(&layout, (200.0, 200.0))
            .unwrap();
        let sv_rect = node_logical_rect(&snapshot, layout.id).unwrap();
        let b2_rect = node_logical_rect(&snapshot, layout.children[1].id).unwrap();
        assert!(
            b2_rect.origin.y.get() >= 30.0,
            "b2 should overflow below initial y=0: {b2_rect:?}, sv={sv_rect:?}"
        );

        let scroll_y = b2_rect.origin.y.get();
        let mut offsets = HashMap::new();
        offsets.insert(layout.id, (0.0, scroll_y));
        let registry = build_hit_layer_with_scroll(
            &root,
            &layout,
            &snapshot,
            viewport_rect(200.0, 200.0),
            &offsets,
        );

        let mut detector = ClickDetector::new();
        let in_viewport = Point::new(b2_rect.origin.x.get() + 4.0, 10.0);
        let _ = registry.handle_pointer_button(&mut detector, 0, true, in_viewport, 0.1);
        let up = registry.handle_pointer_button(&mut detector, 0, false, in_viewport, 0.2);
        assert_eq!(up.messages, vec![Msg::Second]);

        // Below scroll viewport (y=60 > viewport_height 50): clipped!
        assert!(
            registry
                .hit_test(Point::new(b2_rect.origin.x.get() + 4.0, 60.0))
                .is_none()
        );
    }

    #[test]
    fn disabled_button_and_disabled_canvas_block_activation_and_show_not_allowed() {
        let root = stack::<Msg>()
            .size(200.0, 100.0)
            .child(button::<Msg>("underlying", "Under").on_click(Msg::Back))
            .child(
                canvas::<Msg>()
                    .key("disabled_canvas")
                    .size(200.0, 100.0)
                    .on_click(Msg::CanvasTap)
                    .disabled(true),
            )
            .build();

        let layout = root.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new()
            .compute(&layout, (200.0, 100.0))
            .unwrap();
        let registry = build_hit_layer(&root, &layout, &snapshot, viewport_rect(200.0, 100.0));

        // Disabled opaque canvas occludes underlying button and yields no hit!
        assert!(registry.hit_test(Point::new(20.0, 10.0)).is_none());

        let btn_only = button::<Msg>("disabled_btn", "No")
            .disabled(true)
            .on_click(Msg::First);
        let btn_layout = btn_only.to_layout(NodeId::new(1));
        let btn_snap = LayoutEngine::new()
            .compute(&btn_layout, (200.0, 100.0))
            .unwrap();
        let btn_reg = build_hit_layer(
            &btn_only,
            &btn_layout,
            &btn_snap,
            viewport_rect(200.0, 100.0),
        );
        assert!(btn_reg.hit_test(Point::new(10.0, 10.0)).is_none());
        assert!(btn_reg.messages.is_empty());
    }

    #[test]
    fn open_modal_dialog_scrim_blocks_underlying_clicks() {
        let open_root = stack::<Msg>()
            .size(300.0, 200.0)
            .child(button::<Msg>("under", "Under").on_click(Msg::Back))
            .child(
                dialog::<Msg>("dlg", label("Confirm"))
                    .open(true)
                    .modal(true)
                    .build(),
            )
            .build();

        let layout = open_root.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new()
            .compute(&layout, (300.0, 200.0))
            .unwrap();
        let registry = build_hit_layer(&open_root, &layout, &snapshot, viewport_rect(300.0, 200.0));

        // Scrim blocks hits across the whole viewport, even outside dialog box or on underlying button.
        assert!(registry.hit_test(Point::new(10.0, 10.0)).is_none());
        assert!(registry.hit_test(Point::new(290.0, 190.0)).is_none());

        // When closed, the underlying button is clickable.
        let closed_root = stack::<Msg>()
            .size(300.0, 200.0)
            .child(button::<Msg>("under", "Under").on_click(Msg::Back))
            .child(
                dialog::<Msg>("dlg", label("Confirm"))
                    .open(false)
                    .modal(true)
                    .build(),
            )
            .build();
        let layout2 = closed_root.to_layout_with_context(NodeId::new(1), &test_ctx());
        let snapshot2 = LayoutEngine::new()
            .compute(&layout2, (300.0, 200.0))
            .unwrap();
        let registry2 = build_hit_layer(
            &closed_root,
            &layout2,
            &snapshot2,
            viewport_rect(300.0, 200.0),
        );
        let hit = registry2
            .hit_test(Point::new(10.0, 10.0))
            .expect("underlying button clickable when modal closed");
        assert_eq!(registry2.message_for(hit.id), Some(&Msg::Back));
    }

    #[test]
    fn clickable_containers_text_input_and_navigation_widgets_dispatch() {
        let root = column::<Msg>()
            .gap(4.0)
            .child(
                row::<Msg>()
                    .size(160.0, 32.0)
                    .on_click(Msg::RowTap)
                    .child(label("Checkbox-like row")),
            )
            .child(
                text_input::<Msg>("search")
                    .placeholder("Search")
                    .on_change(Msg::InputFocus),
            )
            .child(
                tab_bar::<Msg>("tabs")
                    .selected(0)
                    .item(crate::navigation::TabItem::new("One").on_click(Msg::Tab(0)))
                    .item(crate::navigation::TabItem::new("Two").on_click(Msg::Tab(1)))
                    .build(),
            )
            .child(
                nav_rail::<Msg>("rail")
                    .item(nav_item("Home").on_click(Msg::Nav(0)))
                    .build(),
            )
            .child(
                sidebar::<Msg>("sb")
                    .child(button::<Msg>("sb_btn", "Nav").on_click(Msg::SidebarBtn))
                    .build(),
            )
            .build();

        let layout = root.to_layout_with_context(NodeId::new(1), &test_ctx());
        let snapshot = LayoutEngine::new()
            .compute(&layout, (400.0, 400.0))
            .unwrap();
        let registry = build_hit_layer(&root, &layout, &snapshot, viewport_rect(400.0, 400.0));

        // Verify TextInput cursor is Text
        let input_id = layout.children[1].id;
        let input_rect = node_logical_rect(&snapshot, input_id).unwrap();
        let input_hit = registry
            .hit_test(Point::new(
                input_rect.origin.x.get() + 5.0,
                input_rect.origin.y.get() + 5.0,
            ))
            .expect("text input hit");
        assert_eq!(input_hit.cursor, CursorHint::Text);
        assert_eq!(registry.message_for(input_hit.id), Some(&Msg::InputFocus));

        // Clickable Row fires RowTap
        let row_rect = node_logical_rect(&snapshot, layout.children[0].id).unwrap();
        let row_pt = Point::new(
            row_rect.origin.x.get() + 10.0,
            row_rect.origin.y.get() + 10.0,
        );
        let mut detector = ClickDetector::new();
        let _ = registry.handle_pointer_button(&mut detector, 0, true, row_pt, 0.1);
        let res = registry.handle_pointer_button(&mut detector, 0, false, row_pt, 0.2);
        assert_eq!(res.messages, vec![Msg::RowTap]);

        // Unselected Tab(1), Nav(0), SidebarBtn all registered in message map
        let values: Vec<&Msg> = registry.messages.values().collect();
        assert!(values.contains(&&Msg::Tab(1)));
        assert!(values.contains(&&Msg::Nav(0)));
        assert!(values.contains(&&Msg::SidebarBtn));
    }

    #[test]
    fn open_modal_dialog_allows_clicking_confirm_button_and_blocks_underlay() {
        let root = stack::<Msg>()
            .size(400.0, 300.0)
            .child(button::<Msg>("under", "Under").on_click(Msg::Back))
            .child(
                dialog::<Msg>(
                    "confirm_dlg",
                    column::<Msg>()
                        .gap(8.0)
                        .child(label("Save changes?"))
                        .child(
                            row::<Msg>()
                                .gap(8.0)
                                .child(button::<Msg>("cancel", "Cancel").on_click(Msg::First))
                                .child(button::<Msg>("ok", "Confirm").on_click(Msg::Second))
                                .build(),
                        )
                        .build(),
                )
                .open(true)
                .modal(true)
                .width(300.0)
                .build(),
            )
            .build();

        let layout = root.to_layout_with_context(NodeId::new(1), &test_ctx());
        let snapshot = LayoutEngine::new()
            .compute(&layout, (400.0, 300.0))
            .unwrap();
        let registry = build_hit_layer(&root, &layout, &snapshot, viewport_rect(400.0, 300.0));

        // Both dialog buttons are registered with non-zero hit regions above the modal scrim.
        let mut confirm_id = None;
        for (id, msg) in &registry.messages {
            if *msg == Msg::Second {
                confirm_id = Some(*id);
            }
        }
        let confirm_id = confirm_id.expect("dialog Confirm button must register a hit region");
        let entry = registry
            .layer
            .to_flat_entries()
            .into_iter()
            .find(|e| e.id == confirm_id)
            .expect("Confirm region present in HitTestLayer");
        let r = entry.bounds;
        let center = Point::new(
            r.origin.x.get() + r.size.width.get() * 0.5,
            r.origin.y.get() + r.size.height.get() * 0.5,
        );

        let mut detector = ClickDetector::new();
        let _ = registry.handle_pointer_button(&mut detector, 0, true, center, 0.1);
        let up = registry.handle_pointer_button(&mut detector, 0, false, center, 0.2);
        assert_eq!(up.messages, vec![Msg::Second]);

        // Scrim still blocks clicks outside the dialog.
        assert!(registry.hit_test(Point::new(390.0, 290.0)).is_none());
    }

    #[test]
    fn open_popover_places_overlay_above_anchor_without_stealing_anchor_children() {
        use crate::{card, popover};

        let anchor = row::<Msg>()
            .gap(8.0)
            .child(button::<Msg>("a1", "Open").on_click(Msg::First))
            .child(button::<Msg>("a2", "Extra").on_click(Msg::Back))
            .build();
        let root = column::<Msg>()
            .child(
                popover("pop", anchor)
                    .open(true)
                    .content(
                        card::<Msg>()
                            .child(button::<Msg>("menu_item", "Pick Item").on_click(Msg::Front)),
                    )
                    .build(),
            )
            .build();

        let layout = root.to_layout_with_context(NodeId::new(1), &test_ctx());
        let snapshot = LayoutEngine::new()
            .compute(&layout, (400.0, 300.0))
            .unwrap();
        let registry = build_hit_layer(&root, &layout, &snapshot, viewport_rect(400.0, 300.0));

        // Anchor's second child stays at Base z-layer, not promoted to Overlay.
        let a2_id = layout.children[0].children[1].id;
        let a2_rect = node_logical_rect(&snapshot, a2_id).unwrap();
        let a2_center = Point::new(
            a2_rect.origin.x.get() + a2_rect.size.width.get() * 0.5,
            a2_rect.origin.y.get() + a2_rect.size.height.get() * 0.5,
        );
        assert_eq!(
            registry.hit_test(a2_center).map(|h| (h.id, h.z_layer)),
            Some((a2_id, HitZLayer::Base.z_value()))
        );

        // Popover overlay button is registered on HitZLayer::Overlay and clickable.
        let menu_id = registry
            .messages
            .iter()
            .find_map(|(id, m)| (*m == Msg::Front).then_some(*id))
            .expect("popover item registered");
        let entry = registry
            .layer
            .to_flat_entries()
            .into_iter()
            .find(|e| e.id == menu_id)
            .expect("popover item region");
        let r = entry.bounds;
        let center = Point::new(
            r.origin.x.get() + r.size.width.get() * 0.5,
            r.origin.y.get() + r.size.height.get() * 0.5,
        );
        assert_eq!(
            registry.hit_test(center).map(|h| (h.id, h.z_layer)),
            Some((menu_id, HitZLayer::Overlay.z_value()))
        );
        let mut detector = ClickDetector::new();
        let _ = registry.handle_pointer_button(&mut detector, 0, true, center, 0.1);
        let up = registry.handle_pointer_button(&mut detector, 0, false, center, 0.2);
        assert_eq!(up.messages, vec![Msg::Front]);
    }

    #[test]
    fn headerless_table_and_compound_cells_register_clickable_regions() {
        use crate::{DataGridColumn, DataGridRow, TableRow, datagrid, table};

        let root = column::<Msg>()
            .gap(8.0)
            .child(
                table::<Msg>("headless")
                    .add_row(TableRow::new(vec![
                        button::<Msg>("row0", "Row0").on_click(Msg::First),
                        row::<Msg>()
                            .child(button::<Msg>("compound_btn", "Edit").on_click(Msg::Second))
                            .build(),
                    ]))
                    .build(),
            )
            .child(
                datagrid::<Msg>("grid")
                    .column(DataGridColumn::new("c1", label("C1"), 150.0))
                    .add_row(DataGridRow::new(vec![
                        row::<Msg>()
                            .child(button::<Msg>("grid_btn", "Inspect").on_click(Msg::Front))
                            .build(),
                    ]))
                    .build(),
            )
            .build();

        let layout = root.to_layout_with_context(NodeId::new(1), &test_ctx());
        let snapshot = LayoutEngine::new()
            .compute(&layout, (400.0, 300.0))
            .unwrap();
        let registry = build_hit_layer(&root, &layout, &snapshot, viewport_rect(400.0, 300.0));

        let flat = registry.layer.to_flat_entries();
        for expected in [Msg::First, Msg::Second, Msg::Front] {
            let id = registry
                .messages
                .iter()
                .find_map(|(id, m)| (*m == expected).then_some(*id))
                .unwrap_or_else(|| panic!("missing clickable region for {expected:?}"));
            let entry = flat.iter().find(|e| e.id == id).unwrap();
            let r = entry.bounds;
            let center = Point::new(
                r.origin.x.get() + r.size.width.get() * 0.5,
                r.origin.y.get() + r.size.height.get() * 0.5,
            );
            let mut detector = ClickDetector::new();
            let _ = registry.handle_pointer_button(&mut detector, 0, true, center, 0.1);
            let up = registry.handle_pointer_button(&mut detector, 0, false, center, 0.2);
            assert_eq!(up.messages, vec![expected]);
        }
    }

    /// ROADMAP 205: a visible tree node's content takes clicks in its row,
    /// nested ones included; a collapsed node's children take none.
    #[test]
    fn tree_node_contents_register_clickable_regions() {
        use crate::{TreeNode, tree};

        let root = column::<Msg>()
            .child(
                tree::<Msg>("t")
                    .child(
                        TreeNode::new("a", button::<Msg>("a", "A").on_click(Msg::First))
                            .expanded(true)
                            .child(TreeNode::new(
                                "b",
                                button::<Msg>("b", "B").on_click(Msg::Second),
                            )),
                    )
                    .child(TreeNode::new("c", label("C")).child(TreeNode::new(
                        "d",
                        button::<Msg>("d", "D").on_click(Msg::Front),
                    ))),
            )
            .build();
        let layout = root.to_layout_with_context(NodeId::new(1), &test_ctx());
        let snapshot = LayoutEngine::new()
            .compute(&layout, (400.0, 300.0))
            .unwrap();
        let registry = build_hit_layer(&root, &layout, &snapshot, viewport_rect(400.0, 300.0));
        let flat = registry.layer.to_flat_entries();
        let mut ys = Vec::new();
        for expected in [Msg::First, Msg::Second] {
            let id = registry
                .messages
                .iter()
                .find_map(|(id, m)| (*m == expected).then_some(*id))
                .unwrap_or_else(|| panic!("missing clickable region for {expected:?}"));
            let r = flat.iter().find(|e| e.id == id).unwrap().bounds;
            ys.push(r.origin.y.get());
            let center = Point::new(
                r.origin.x.get() + r.size.width.get() * 0.5,
                r.origin.y.get() + r.size.height.get() * 0.5,
            );
            let mut detector = ClickDetector::new();
            let _ = registry.handle_pointer_button(&mut detector, 0, true, center, 0.1);
            let up = registry.handle_pointer_button(&mut detector, 0, false, center, 0.2);
            assert_eq!(up.messages, vec![expected]);
        }
        assert!(ys[1] > ys[0], "the child's row is below its parent's");
        assert!(
            !registry.messages.values().any(|m| *m == Msg::Front),
            "a collapsed node's child takes no clicks"
        );
    }

    #[test]
    fn build_hit_layer_with_binding_uses_custom_context_for_detached_overlays() {
        use crate::{popover, retained_binding::bind_retained, view_bridge::widget_to_views};
        use acmeui_core::RetainedTree;

        let custom_ctx = WidgetLayoutContext {
            body_font_size: 16.0,
            body_line_height: 24.0,
            label_font_size: 14.0,
            control_height: 72.0,
            scale_factor: 1.0,
        };
        let roots = [popover::<Msg>("pop", label("Anchor"))
            .open(true)
            .content(
                column::<Msg>()
                    .child(text_input::<Msg>("ti").on_change(Msg::InputFocus))
                    .child(button::<Msg>("ok", "Confirm").on_click(Msg::First))
                    .build(),
            )
            .build()];

        let mut tree = RetainedTree::new();
        tree.reconcile_roots(&widget_to_views(&roots)).unwrap();
        let binding = bind_retained(&roots, &tree);
        let layout = roots[0].to_layout_with_binding(&binding, &custom_ctx);
        let snapshot = LayoutEngine::new()
            .compute(&layout, (400.0, 400.0))
            .unwrap();
        let registry = build_hit_layer_with_binding(
            &roots[0],
            &binding,
            &custom_ctx,
            &snapshot,
            viewport_rect(400.0, 400.0),
        );

        let anchor_rect = node_logical_rect(&snapshot, layout.id).unwrap();
        let popover_top = anchor_rect.origin.y.get() + anchor_rect.size.height.get() + 4.0;
        // With control_height = 72.0, TextInput occupies [popover_top, popover_top + 72.0)
        // and the Confirm button starts at popover_top + 72.0 (not 34.0 from default_layout_context).
        let ok_id = registry
            .messages
            .iter()
            .find_map(|(id, msg)| (*msg == Msg::First).then_some(*id))
            .expect("popover Confirm button registered");
        let ok_entry = registry
            .layer
            .to_flat_entries()
            .into_iter()
            .find(|e| e.id == ok_id)
            .expect("Confirm region present");
        assert!(
            ok_entry.bounds.origin.y.get() >= popover_top + 70.0,
            "Confirm button should reflect custom control_height=72.0, got {:?}",
            ok_entry.bounds
        );

        let ok_center = Point::new(
            ok_entry.bounds.origin.x.get() + ok_entry.bounds.size.width.get() * 0.5,
            ok_entry.bounds.origin.y.get() + ok_entry.bounds.size.height.get() * 0.5,
        );
        let mut detector = ClickDetector::new();
        let _ = registry.handle_pointer_button(&mut detector, 0, true, ok_center, 0.1);
        let up = registry.handle_pointer_button(&mut detector, 0, false, ok_center, 0.2);
        assert_eq!(up.messages, vec![Msg::First]);
    }

    #[test]
    fn open_menu_registers_per_item_hit_regions_and_blocks_disabled_or_separator() {
        use crate::{menu, menu_item};

        let open_root = stack::<Msg>()
            .size(300.0, 300.0)
            .child(button::<Msg>("under", "Under").on_click(Msg::Back))
            .child(
                menu::<Msg>("file")
                    .open(true)
                    .item(menu_item("new", "New").on_click(Msg::First))
                    .separator()
                    .item(menu_item("cut", "Cut").disabled(true).on_click(Msg::Second))
                    .item(menu_item("paste", "Paste").on_click(Msg::Front))
                    .build(),
            )
            .build();

        let ctx = test_ctx();
        let layout = open_root.to_layout_with_context(NodeId::new(1), &ctx);
        let snapshot = LayoutEngine::new()
            .compute(&layout, (300.0, 300.0))
            .unwrap();
        let registry = build_hit_layer_with_context(
            &open_root,
            &layout,
            &ctx,
            &snapshot,
            viewport_rect(300.0, 300.0),
        );

        // Only enabled actionable items register messages.
        assert!(
            registry.messages.values().any(|m| *m == Msg::First),
            "enabled menu item 0 must register message"
        );
        assert!(
            registry.messages.values().any(|m| *m == Msg::Front),
            "enabled menu item 3 must register message"
        );
        assert!(
            !registry.messages.values().any(|m| *m == Msg::Second),
            "disabled menu item must not register message"
        );

        let click_item = |msg: Msg| {
            let id = registry
                .messages
                .iter()
                .find_map(|(id, m)| (*m == msg).then_some(*id))
                .unwrap();
            let entry = registry
                .layer
                .to_flat_entries()
                .into_iter()
                .find(|e| e.id == id)
                .unwrap();
            let pt = Point::new(
                entry.bounds.origin.x.get() + entry.bounds.size.width.get() * 0.5,
                entry.bounds.origin.y.get() + entry.bounds.size.height.get() * 0.5,
            );
            assert_eq!(
                registry.hit_test(pt).map(|h| (h.id, h.z_layer, h.cursor)),
                Some((id, HitZLayer::Overlay.z_value(), CursorHint::Pointer))
            );
            let mut detector = ClickDetector::new();
            let _ = registry.handle_pointer_button(&mut detector, 0, true, pt, 0.1);
            let up = registry.handle_pointer_button(&mut detector, 0, false, pt, 0.2);
            assert_eq!(up.messages, vec![msg]);
        };

        click_item(Msg::First);
        click_item(Msg::Front);

        // Verify 1:1 geometry alignment with `resolve_menu_geometry`, plus separator & disabled blocking.
        let menu_widget = match &open_root {
            WidgetNode::Stack(s) => match &s.children[1] {
                WidgetNode::Menu(m) => m,
                _ => panic!("expected Menu"),
            },
            _ => panic!("expected Stack"),
        };
        let menu_layout = &layout.children[1];
        let geom = resolve_menu_geometry(menu_widget, menu_layout, &snapshot, &ctx)
            .expect("open menu geometry");
        let center_of = |r: Rect<Logical>| {
            Point::new(
                r.origin.x.get() + r.size.width.get() * 0.5,
                r.origin.y.get() + r.size.height.get() * 0.5,
            )
        };

        // Separator (index 1): blocks underlying button and emits no hit or message.
        let sep_pt = center_of(geom.items[1].rect);
        assert!(registry.hit_test(sep_pt).is_none());

        // Disabled item (index 2): blocks underlying button, has exact bounds & NotAllowed cursor.
        let disabled_pt = center_of(geom.items[2].rect);
        assert!(registry.hit_test(disabled_pt).is_none());
        let disabled_hits = registry.layer.hit_test_all(disabled_pt);
        assert_eq!(disabled_hits.len(), 1);
        assert!(!disabled_hits[0].enabled);
        assert_eq!(disabled_hits[0].cursor, CursorHint::NotAllowed);
        assert_eq!(disabled_hits[0].tag, 2);
        assert_eq!(disabled_hits[0].bounds, geom.items[2].rect);
        let mut detector = ClickDetector::new();
        let _ = registry.handle_pointer_button(&mut detector, 0, true, disabled_pt, 0.1);
        let disabled_up = registry.handle_pointer_button(&mut detector, 0, false, disabled_pt, 0.2);
        assert!(disabled_up.messages.is_empty());

        // Menu container padding gap blocks underlying button.
        let pad_pt = Point::new(
            geom.container_rect.origin.x.get() + 1.0,
            geom.container_rect.origin.y.get() + 1.0,
        );
        assert!(registry.hit_test(pad_pt).is_none());

        // Enabled item rects match `resolve_menu_geometry` and carry item index tags.
        let hit0 = registry.hit_test(center_of(geom.items[0].rect)).unwrap();
        assert_eq!(hit0.bounds, geom.items[0].rect);
        assert_eq!(hit0.tag, 0);
        let hit3 = registry.hit_test(center_of(geom.items[3].rect)).unwrap();
        assert_eq!(hit3.bounds, geom.items[3].rect);
        assert_eq!(hit3.tag, 3);

        // Closed menu registers no item messages and lets underlying button work.
        let closed_root = stack::<Msg>()
            .size(300.0, 300.0)
            .child(button::<Msg>("under", "Under").on_click(Msg::Back))
            .child(
                menu::<Msg>("file")
                    .open(false)
                    .item(menu_item("new", "New").on_click(Msg::First))
                    .build(),
            )
            .build();
        let closed_layout = closed_root.to_layout_with_context(NodeId::new(1), &ctx);
        let closed_snap = LayoutEngine::new()
            .compute(&closed_layout, (300.0, 300.0))
            .unwrap();
        let closed_reg = build_hit_layer(
            &closed_root,
            &closed_layout,
            &closed_snap,
            viewport_rect(300.0, 300.0),
        );
        assert!(
            !closed_reg.messages.values().any(|m| *m == Msg::First),
            "closed menu must register no item messages"
        );
        let under_hit = closed_reg
            .hit_test(Point::new(5.0, 5.0))
            .expect("underlying button clickable when menu closed");
        assert_eq!(closed_reg.message_for(under_hit.id), Some(&Msg::Back));
    }

    #[test]
    fn build_hit_layer_with_context_aligns_detached_dialog_and_menu_rects() {
        use crate::{menu, menu_item};
        use acmeui_layout::LayoutRect;

        let custom_ctx = WidgetLayoutContext {
            body_font_size: 16.0,
            body_line_height: 24.0,
            label_font_size: 14.0,
            control_height: 64.0,
            scale_factor: 1.0,
        };

        // Detached dialog (leaf layout node with no pre-laid-out child nodes).
        let dlg = dialog::<Msg>(
            "detached_dlg",
            column::<Msg>()
                .child(text_input::<Msg>("ti"))
                .child(button::<Msg>("confirm", "Confirm").on_click(Msg::Second))
                .build(),
        )
        .open(true)
        .modal(true)
        .width(260.0)
        .build();
        let dlg_leaf = LayoutNode::leaf(NodeId::new(1), acmeui_layout::LayoutStyle::default());
        let mut dlg_snap = LayoutSnapshot::default();
        dlg_snap.insert(
            dlg_leaf.id,
            LayoutRect {
                x: 20.0,
                y: 10.0,
                width: 260.0,
                height: 200.0,
            },
        );
        let dlg_reg = build_hit_layer_with_context(
            &dlg,
            &dlg_leaf,
            &custom_ctx,
            &dlg_snap,
            viewport_rect(400.0, 400.0),
        );
        let confirm_id = dlg_reg
            .messages
            .iter()
            .find_map(|(id, m)| (*m == Msg::Second).then_some(*id))
            .expect("detached dialog Confirm button registered");
        let confirm_entry = dlg_reg
            .layer
            .to_flat_entries()
            .into_iter()
            .find(|e| e.id == confirm_id)
            .unwrap();
        // Dialog y=10 + padding 16 + TextInput custom control_height 64 = y >= 90.0.
        assert!(
            confirm_entry.bounds.origin.y.get() >= 90.0,
            "detached dialog child hit rect must use custom context control_height=64.0, got {:?}",
            confirm_entry.bounds
        );

        // Open menu with custom context uses the exact same `resolve_menu_geometry`.
        let m = menu::<Msg>("ctx_menu")
            .open(true)
            .item(menu_item("one", "One").on_click(Msg::First))
            .item(menu_item("two", "Two").on_click(Msg::Second))
            .build();
        let m_layout = m.to_layout_with_context(NodeId::new(1), &custom_ctx);
        let m_snap = LayoutEngine::new()
            .compute(&m_layout, (300.0, 300.0))
            .unwrap();
        let m_reg = build_hit_layer_with_context(
            &m,
            &m_layout,
            &custom_ctx,
            &m_snap,
            viewport_rect(300.0, 300.0),
        );
        let WidgetNode::Menu(menu_inner) = &m else {
            unreachable!();
        };
        let geom = resolve_menu_geometry(menu_inner, &m_layout, &m_snap, &custom_ctx).unwrap();
        assert_eq!(geom.items[1].rect.size.height.get(), 64.0);
        let hit2 = m_reg
            .hit_test(Point::new(
                geom.items[1].rect.origin.x.get() + 10.0,
                geom.items[1].rect.origin.y.get() + 32.0,
            ))
            .expect("second item hit at custom height");
        assert_eq!(m_reg.message_for(hit2.id), Some(&Msg::Second));
        assert_eq!(hit2.bounds, geom.items[1].rect);
    }

    #[test]
    fn open_menu_and_popover_inside_dialog_receive_hits_above_dialog_blocking_layer() {
        use crate::{menu, menu_item, popover};

        let ctx = test_ctx();
        let root = dialog::<Msg>(
            "modal_with_menu_and_popover",
            column::<Msg>()
                .child(
                    menu::<Msg>("dlg_menu")
                        .open(true)
                        .item(menu_item("save", "Save").on_click(Msg::First))
                        .separator()
                        .item(
                            menu_item("del", "Delete")
                                .disabled(true)
                                .on_click(Msg::Back),
                        )
                        .build(),
                )
                .child(
                    popover::<Msg>("dlg_popover", label("Anchor"))
                        .open(true)
                        .content(button::<Msg>("pop_btn", "Inside Popover").on_click(Msg::Second))
                        .build(),
                )
                .build(),
        )
        .open(true)
        .modal(true)
        .width(260.0)
        .build();

        let layout = root.to_layout_with_context(NodeId::new(1), &ctx);
        let snapshot = LayoutEngine::new()
            .compute(&layout, (400.0, 400.0))
            .unwrap();
        let registry = build_hit_layer_with_context(
            &root,
            &layout,
            &ctx,
            &snapshot,
            viewport_rect(400.0, 400.0),
        );

        let menu_item_entry = {
            let id = registry
                .messages
                .iter()
                .find_map(|(id, m)| (*m == Msg::First).then_some(*id))
                .expect("menu item inside dialog registered");
            registry
                .layer
                .to_flat_entries()
                .into_iter()
                .find(|e| e.id == id)
                .unwrap()
        };
        let menu_pt = Point::new(
            menu_item_entry.bounds.origin.x.get() + 8.0,
            menu_item_entry.bounds.origin.y.get() + 8.0,
        );
        let menu_hit = registry
            .hit_test(menu_pt)
            .expect("menu item inside dialog must be reachable");
        assert_eq!(menu_hit.id, menu_item_entry.id);
        assert!(
            menu_hit.z_layer > HitZLayer::Modal.z_value() + 1,
            "menu inside dialog must sit above dialog Z ({}), got {}",
            HitZLayer::Modal.z_value() + 1,
            menu_hit.z_layer
        );

        let pop_entry = {
            let id = registry
                .messages
                .iter()
                .find_map(|(id, m)| (*m == Msg::Second).then_some(*id))
                .expect("popover button inside dialog registered");
            registry
                .layer
                .to_flat_entries()
                .into_iter()
                .find(|e| e.id == id)
                .unwrap()
        };
        let pop_pt = Point::new(
            pop_entry.bounds.origin.x.get() + 8.0,
            pop_entry.bounds.origin.y.get() + 8.0,
        );
        let pop_hit = registry
            .hit_test(pop_pt)
            .expect("popover inside dialog must be reachable");
        assert_eq!(pop_hit.id, pop_entry.id);
        assert!(
            pop_hit.z_layer > HitZLayer::Modal.z_value() + 1,
            "popover inside dialog must sit above dialog Z ({}), got {}",
            HitZLayer::Modal.z_value() + 1,
            pop_hit.z_layer
        );
    }

    #[test]
    fn build_hit_layer_with_context_and_scroll_combines_custom_height_and_scroll_offset() {
        use crate::{menu, menu_item};

        let ctx = WidgetLayoutContext {
            control_height: 50.0,
            ..test_ctx()
        };
        let sv = scroll_view::<Msg>("sv")
            .viewport_height(100.0)
            .child(
                menu::<Msg>("scrolled_menu")
                    .open(true)
                    .item(menu_item("a", "A").on_click(Msg::First))
                    .item(menu_item("b", "B").on_click(Msg::Second))
                    .item(menu_item("c", "C").on_click(Msg::Front))
                    .build(),
            )
            .build();
        let root = column::<Msg>().size(220.0, 100.0).child(sv).build();
        let layout = root.to_layout_with_context(NodeId::new(1), &ctx);
        let snapshot = LayoutEngine::new()
            .compute(&layout, (220.0, 100.0))
            .unwrap();
        let scroll_id = layout.children[0].id;
        let scroll_offsets = HashMap::from([(scroll_id, (0.0, 60.0))]);
        let registry = build_hit_layer_with_context_and_scroll(
            &root,
            &layout,
            &ctx,
            &snapshot,
            viewport_rect(220.0, 100.0),
            &scroll_offsets,
        );

        // Unscrolled (`108..158`) falls outside `100px` ScrollView; `scroll_y = 60` moves it to `48..98`.
        let unscrolled_registry = build_hit_layer_with_context(
            &root,
            &layout,
            &ctx,
            &snapshot,
            viewport_rect(220.0, 100.0),
        );
        let third_id = registry
            .messages
            .iter()
            .find_map(|(id, m)| (*m == Msg::Front).then_some(*id))
            .expect("third menu item registered");
        let third_entry = registry
            .layer
            .to_flat_entries()
            .into_iter()
            .find(|e| e.id == third_id)
            .unwrap();
        assert_eq!(third_entry.bounds.size.height.get(), 50.0);
        let hit_pt = Point::new(
            third_entry.bounds.origin.x.get() + 10.0,
            third_entry.bounds.origin.y.get() + 10.0,
        );
        // Before scrolling, `hit_pt` lands on item B (`Msg::Second`); scrolling shifts item C into `hit_pt`.
        let unscrolled_hit = unscrolled_registry
            .hit_test(hit_pt)
            .expect("unscrolled point lands inside item B");
        assert_eq!(
            unscrolled_registry.message_for(unscrolled_hit.id),
            Some(&Msg::Second)
        );
        let hit = registry
            .hit_test(hit_pt)
            .expect("scrolled custom-height third menu item is clickable inside viewport");
        assert_eq!(registry.message_for(hit.id), Some(&Msg::Front));
    }

    /// ROADMAP 237: a press and each drag move report where they are on the
    /// canvas, scrolled and outside it too; other buttons report nothing.
    #[test]
    fn canvas_pointer_callbacks_follow_a_press_and_its_drag() {
        type Seen = (&'static str, [f32; 2], [f32; 2], [f32; 2]);
        let track = |name, disabled| {
            crate::scroll_view::<Seen>("scroll")
                .child(
                    crate::column::<Seen>()
                        .child(crate::canvas::canvas::<Seen>().size(200.0, 40.0))
                        .child(
                            crate::canvas::canvas::<Seen>()
                                .size(200.0, 20.0)
                                .disabled(disabled)
                                .on_pointer(move |p| (name, p.position, p.start, p.size)),
                        )
                        .build(),
                )
                .build()
        };
        let registry = |name, disabled| {
            let widget = track(name, disabled);
            let layout = widget.to_layout(NodeId::new(1));
            let snapshot = acmeui_layout::LayoutEngine::new()
                .compute(&layout, (200.0, 50.0))
                .unwrap();
            let scroll = HashMap::from([(layout.id, (0.0, 10.0))]);
            build_hit_layer_with_scroll(
                &widget,
                &layout,
                &snapshot,
                Rect::new(0.0, 0.0, 200.0, 50.0),
                &scroll,
            )
        };
        let hits = registry("pressed", false);
        let mut detector = ClickDetector::new();
        let size = [200.0, 20.0];
        let at = Point::new;
        // The track is at y 40, scrolled by 10.
        let down = hits.handle_pointer_button(&mut detector, 0, true, at(50.0, 35.0), 0.0);
        assert_eq!(down.messages, [("pressed", [50.0, 5.0], [50.0, 5.0], size)]);
        let start = hits.handle_pointer_move(&mut detector, at(80.0, 35.0));
        assert_eq!(
            start.messages,
            [("pressed", [80.0, 5.0], [50.0, 5.0], size)]
        );
        // A rebuilt canvas does not replace the callback of the press.
        let hits = registry("rebuilt", false);
        let outside = hits.handle_pointer_move(&mut detector, at(260.0, 5.0));
        assert_eq!(
            outside.messages,
            [("pressed", [260.0, -25.0], [50.0, 5.0], size)]
        );
        let up = hits.handle_pointer_button(&mut detector, 0, false, at(260.0, 5.0), 0.1);
        assert!(up.messages.is_empty());
        let hover = hits.handle_pointer_move(&mut detector, at(60.0, 35.0));
        assert!(hover.messages.is_empty());
        let right = hits.handle_pointer_button(&mut detector, 1, true, at(50.0, 35.0), 0.2);
        assert!(right.messages.is_empty());
        let _ = hits.handle_pointer_button(&mut detector, 1, false, at(50.0, 35.0), 0.3);

        let off = registry("off", true);
        let down = off.handle_pointer_button(&mut detector, 0, true, at(50.0, 35.0), 0.4);
        assert!(down.messages.is_empty(), "disabled");
    }
}
