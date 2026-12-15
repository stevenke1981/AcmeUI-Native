//! Immediate-mode painting bridge between [`WidgetNode`], [`LayoutSnapshot`],
//! [`Theme`], and [`acmeui_core::Painter`].

use crate::overlay::{Dialog, Menu, Popover, PopoverPlacement};
use crate::{Canvas, CardVariant, WidgetNode};
use acmeui_core::{Color, Logical, NodeId, Painter, Rect, RectStyle};
use acmeui_layout::{
    LayoutEngine, LayoutNode, LayoutRect, LayoutSnapshot, Length, WidgetLayoutContext,
};
use acmeui_theme::{Theme, ThemeColor};
use std::collections::HashMap;

pub(crate) const OVERLAY_SYNTHETIC_BASE: u64 = 1 << 56;
const DIALOG_CONTENT_PADDING: f32 = 16.0;
const POPOVER_GAP: f32 = 4.0;
const POPOVER_MAX_WIDTH: f32 = 320.0;
const POPOVER_MAX_HEIGHT: f32 = 480.0;
const MENU_DEFAULT_WIDTH: f32 = 200.0;
const MENU_PADDING: f32 = 4.0;
const MENU_ITEM_GAP: f32 = 2.0;
const MENU_SEPARATOR_HEIGHT: f32 = 9.0;
const MENU_MIN_ITEM_HEIGHT: f32 = 24.0;

#[inline]
fn safe_coord(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

#[inline]
fn safe_extent(v: f32) -> f32 {
    if v.is_finite() { v.max(0.0) } else { 0.0 }
}

pub(crate) fn theme_layout_context(theme: &Theme) -> WidgetLayoutContext {
    WidgetLayoutContext {
        body_font_size: theme.typography.body,
        body_line_height: (theme.typography.body * theme.typography.line_height).max(1.0),
        label_font_size: theme.typography.label,
        control_height: theme.control_heights.md,
        scale_factor: 1.0,
    }
}

pub(crate) fn default_layout_context() -> WidgetLayoutContext {
    WidgetLayoutContext {
        body_font_size: 14.0,
        body_line_height: 21.0,
        label_font_size: 13.0,
        control_height: 34.0,
        scale_factor: 1.0,
    }
}

fn max_layout_node_id(node: &LayoutNode) -> u64 {
    node.children
        .iter()
        .map(max_layout_node_id)
        .fold(node.id.get(), u64::max)
}

fn shift_snapshot(raw: &LayoutSnapshot, dx: f32, dy: f32) -> LayoutSnapshot {
    let mut shifted = raw.clone();
    let ox = safe_coord(dx);
    let oy = safe_coord(dy);
    for (id, rect) in raw.iter() {
        shifted.insert(
            id,
            LayoutRect {
                x: rect.x + ox,
                y: rect.y + oy,
                width: rect.width,
                height: rect.height,
            },
        );
    }
    shifted
}

pub(crate) fn layout_detached_subtree<M>(
    widget: &WidgetNode<M>,
    context: &WidgetLayoutContext,
    origin_x: f32,
    origin_y: f32,
    available_w: f32,
    available_h: f32,
    next_synthetic: &mut u64,
) -> Option<(LayoutNode, LayoutSnapshot)> {
    let start = (*next_synthetic).max(OVERLAY_SYNTHETIC_BASE);
    let layout = widget.to_layout_subtree_with_context(NodeId::new(start), context);
    *next_synthetic = max_layout_node_id(&layout)
        .saturating_add(1)
        .max(start.saturating_add(1));
    let w = safe_extent(available_w).max(1.0);
    let h = safe_extent(available_h).max(1.0);
    let raw = LayoutEngine::new().compute(&layout, (w, h)).ok()?;
    let shifted = shift_snapshot(&raw, origin_x, origin_y);
    Some((layout, shifted))
}

pub(crate) fn resolve_dialog_geometry<M>(
    d: &Dialog<M>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    context: &WidgetLayoutContext,
    next_synthetic: &mut u64,
) -> (Rect<Logical>, Option<(LayoutNode, LayoutSnapshot)>) {
    let raw_rect =
        node_logical_rect(snapshot, layout.id).unwrap_or_else(|| Rect::new(0.0, 0.0, 0.0, 0.0));
    let fallback_w = match d.width {
        Length::Px(w) if w > 0.0 => w,
        Length::Percent(p) if p > 0.0 => (480.0 * p).max(120.0),
        _ => 480.0,
    };
    let box_w = if raw_rect.size.width.get() > 0.0 {
        raw_rect.size.width.get()
    } else {
        fallback_w
    };
    let max_content_h = match d.height {
        Length::Px(h) if h > 0.0 => (h - DIALOG_CONTENT_PADDING * 2.0).max(1.0),
        _ => 600.0,
    };
    let content_avail_w = (box_w - DIALOG_CONTENT_PADDING * 2.0).max(1.0);

    if layout.children.is_empty() {
        let content_x = raw_rect.origin.x.get() + DIALOG_CONTENT_PADDING;
        let content_y = raw_rect.origin.y.get() + DIALOG_CONTENT_PADDING;
        let detached = layout_detached_subtree(
            &d.content,
            context,
            content_x,
            content_y,
            content_avail_w,
            max_content_h,
            next_synthetic,
        );
        let measured_h = detached
            .as_ref()
            .and_then(|(l, s)| s.get(l.id).map(|r| r.height))
            .unwrap_or(0.0);
        let box_h = if raw_rect.size.height.get() > 0.0 {
            raw_rect.size.height.get()
        } else {
            (measured_h + DIALOG_CONTENT_PADDING * 2.0).max(48.0)
        };
        (
            Rect::new(
                raw_rect.origin.x.get(),
                raw_rect.origin.y.get(),
                box_w,
                box_h,
            ),
            detached,
        )
    } else {
        let box_h = if raw_rect.size.height.get() > 0.0 {
            raw_rect.size.height.get()
        } else {
            match d.height {
                Length::Px(h) if h > 0.0 => h,
                _ => 200.0,
            }
        };
        (
            Rect::new(
                raw_rect.origin.x.get(),
                raw_rect.origin.y.get(),
                box_w,
                box_h,
            ),
            None,
        )
    }
}

pub(crate) fn resolve_popover_overlay<M>(
    p: &Popover<M>,
    anchor_layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    context: &WidgetLayoutContext,
    next_synthetic: &mut u64,
) -> Option<(Rect<Logical>, LayoutNode, LayoutSnapshot)> {
    if !p.open {
        return None;
    }
    let content = p.children.get(1)?;
    let anchor = node_logical_rect(snapshot, anchor_layout.id)?;
    let (content_layout, local_snap) = layout_detached_subtree(
        content,
        context,
        0.0,
        0.0,
        POPOVER_MAX_WIDTH,
        POPOVER_MAX_HEIGHT,
        next_synthetic,
    )?;
    let root_rect = local_snap.get(content_layout.id).copied()?;
    let w = safe_extent(root_rect.width).max(1.0);
    let h = safe_extent(root_rect.height).max(1.0);
    let ax = anchor.origin.x.get();
    let ay = anchor.origin.y.get();
    let aw = anchor.size.width.get();
    let ah = anchor.size.height.get();
    let (ox, oy) = match p.placement {
        PopoverPlacement::Bottom => (ax, ay + ah + POPOVER_GAP),
        PopoverPlacement::Top => (ax, (ay - h - POPOVER_GAP).max(0.0)),
        PopoverPlacement::Right => (ax + aw + POPOVER_GAP, ay),
        PopoverPlacement::Left => ((ax - w - POPOVER_GAP).max(0.0), ay),
    };
    let shifted = shift_snapshot(&local_snap, ox, oy);
    Some((Rect::new(ox, oy, w, h), content_layout, shifted))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MenuItemLayout {
    pub index: usize,
    pub rect: Rect<Logical>,
    pub separator: bool,
    pub disabled: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MenuGeometry {
    pub container_rect: Rect<Logical>,
    pub items: Vec<MenuItemLayout>,
}

pub(crate) fn resolve_menu_geometry<M>(
    m: &Menu<M>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    context: &WidgetLayoutContext,
) -> Option<MenuGeometry> {
    if !m.open {
        return None;
    }
    let raw_rect = node_logical_rect(snapshot, layout.id)?;
    let origin_x = raw_rect.origin.x.get();
    let origin_y = raw_rect.origin.y.get();
    let box_w = if raw_rect.size.width.get() > 0.0 {
        raw_rect.size.width.get()
    } else {
        MENU_DEFAULT_WIDTH
    };
    let item_height = safe_extent(context.control_height).max(MENU_MIN_ITEM_HEIGHT);
    let inner_w = (box_w - MENU_PADDING * 2.0).max(1.0);
    let item_x = origin_x + MENU_PADDING;
    let mut cursor_y = origin_y + MENU_PADDING;
    let mut items = Vec::with_capacity(m.items.len());
    for (index, item) in m.items.iter().enumerate() {
        if index > 0 {
            cursor_y += MENU_ITEM_GAP;
        }
        let item_h = if item.separator {
            MENU_SEPARATOR_HEIGHT
        } else {
            item_height
        };
        let rect = Rect::new(item_x, cursor_y, inner_w, item_h);
        items.push(MenuItemLayout {
            index,
            rect,
            separator: item.separator,
            disabled: item.disabled,
        });
        cursor_y += item_h;
    }
    let box_h = if m.items.is_empty() {
        raw_rect.size.height.get()
    } else {
        (cursor_y - origin_y) + MENU_PADDING
    };
    Some(MenuGeometry {
        container_rect: Rect::new(origin_x, origin_y, box_w, box_h),
        items,
    })
}

fn dialog_scrim_color(theme: &Theme) -> Color {
    let base = theme.shadows.xl.color;
    let min_alpha = match theme.mode {
        acmeui_theme::ThemeMode::Light => 0.36,
        acmeui_theme::ThemeMode::Dark => 0.56,
    };
    let alpha = if base.alpha.is_finite() {
        base.alpha.clamp(min_alpha, 0.75)
    } else {
        min_alpha
    };
    theme_color(base.with_alpha(alpha))
}

pub(crate) fn resolved_cell_snapshot(
    table_rect: Option<Rect<Logical>>,
    row_rect: Option<Rect<Logical>>,
    col_widths: &[f32],
    col_idx: usize,
    col_count: usize,
    cell_layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
) -> Option<(Rect<Logical>, Option<LayoutSnapshot>)> {
    let raw = node_logical_rect(snapshot, cell_layout.id);
    if let Some(r) = raw
        && has_area(r)
    {
        return Some((r, None));
    }
    let count = col_count.max(1);
    let col_width_at = |idx: usize| -> f32 {
        col_widths
            .get(idx)
            .copied()
            .filter(|w| w.is_finite() && *w > 0.0)
            .unwrap_or_else(|| {
                let total_w = row_rect
                    .map(|r| r.size.width.get())
                    .filter(|w| *w > 0.0)
                    .or_else(|| table_rect.map(|r| r.size.width.get()).filter(|w| *w > 0.0))
                    .unwrap_or(120.0 * count as f32);
                total_w / count as f32
            })
    };
    let origin = row_rect
        .map(|r| r.origin)
        .or_else(|| raw.map(|r| r.origin))
        .or_else(|| table_rect.map(|r| r.origin))?;
    let x = origin.x.get() + (0..col_idx).map(col_width_at).sum::<f32>();
    let y = raw.map(|r| r.origin.y.get()).unwrap_or(origin.y.get());
    let w = col_width_at(col_idx);
    let h = raw
        .map(|r| r.size.height.get())
        .filter(|h| *h > 0.0)
        .or_else(|| row_rect.map(|r| r.size.height.get()).filter(|h| *h > 0.0))
        .unwrap_or(24.0);
    let resolved = Rect::new(x, y, w, h);
    let mut cell_snap = LayoutSnapshot::default();
    cell_snap.insert(
        cell_layout.id,
        LayoutRect {
            x,
            y,
            width: w,
            height: h,
        },
    );
    Some((resolved, Some(cell_snap)))
}

/// Convert a semantic [`ThemeColor`] into an [`acmeui_core::Color`].
#[inline]
pub fn theme_color(color: ThemeColor) -> Color {
    Color::rgba(color.red, color.green, color.blue, color.alpha)
}

/// Convert a laid-out [`LayoutRect`] into a logical [`Rect<Logical>`], sanitizing
/// any non-finite or negative extents.
#[inline]
pub fn layout_rect_to_logical(rect: LayoutRect) -> Rect<Logical> {
    Rect::new(
        safe_coord(rect.x),
        safe_coord(rect.y),
        safe_extent(rect.width),
        safe_extent(rect.height),
    )
}

/// Resolve the logical bounding rectangle of `node_id` from `snapshot`.
#[inline]
pub fn node_logical_rect(snapshot: &LayoutSnapshot, node_id: NodeId) -> Option<Rect<Logical>> {
    snapshot.get(node_id).copied().map(layout_rect_to_logical)
}

/// Paint a single [`Canvas`] widget into `painter` using `rect` and semantic `theme` tokens.
pub fn paint_canvas_with_theme<M>(
    canvas: &Canvas<M>,
    rect: Rect<Logical>,
    theme: &Theme,
    painter: &mut Painter<'_>,
) {
    canvas.paint_into(painter, rect, theme);
}

/// Paint only [`Canvas`] nodes in a widget tree (plus `ScrollView` clipping/scrolling),
/// leaving standard widgets to an external primitive renderer.
pub fn paint_widget_tree_canvases<M>(
    widget: &WidgetNode<M>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    theme: &Theme,
    painter: &mut Painter<'_>,
) {
    let empty_scroll = HashMap::new();
    let mut next_synthetic = OVERLAY_SYNTHETIC_BASE;
    paint_tree_inner(
        widget,
        layout,
        snapshot,
        theme,
        painter,
        None,
        &empty_scroll,
        false,
        &mut next_synthetic,
    );
}

/// Paint a widget tree into `painter` using `layout`, `snapshot`, and semantic [`Theme`] tokens,
/// emitting primitives for [`Canvas`], [`Card`](WidgetNode::Card), [`Button`](WidgetNode::Button),
/// [`TextInput`](WidgetNode::TextInput), [`Separator`](WidgetNode::Separator),
/// open [`Menu`] panels, and open [`Dialog`] panels (with themed backdrop scrims for modal
/// dialogs using the root node's snapshot rect as fallback viewport) while clipping
/// [`ScrollView`](WidgetNode::ScrollView) viewports.
pub fn paint_widget_tree_overlays_or_primitives<M>(
    widget: &WidgetNode<M>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    theme: &Theme,
    painter: &mut Painter<'_>,
) {
    let empty_scroll = HashMap::new();
    let mut next_synthetic = OVERLAY_SYNTHETIC_BASE;
    let viewport = node_logical_rect(snapshot, layout.id);
    paint_tree_inner(
        widget,
        layout,
        snapshot,
        theme,
        painter,
        viewport,
        &empty_scroll,
        true,
        &mut next_synthetic,
    );
}

/// Variant of [`paint_widget_tree_overlays_or_primitives`] that uses an explicit
/// `viewport` rectangle for full-viewport overlays such as modal [`Dialog`] scrims.
pub fn paint_widget_tree_with_viewport<M>(
    widget: &WidgetNode<M>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    theme: &Theme,
    viewport: Rect<Logical>,
    painter: &mut Painter<'_>,
) {
    let empty_scroll = HashMap::new();
    paint_widget_tree_with_viewport_and_scroll(
        widget,
        layout,
        snapshot,
        theme,
        viewport,
        &empty_scroll,
        painter,
    );
}

/// Variant of [`paint_widget_tree_overlays_or_primitives`] that combines an explicit
/// `viewport` rectangle for modal [`Dialog`] scrims with per-`ScrollView` `scroll_offsets`.
pub fn paint_widget_tree_with_viewport_and_scroll<M>(
    widget: &WidgetNode<M>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    theme: &Theme,
    viewport: Rect<Logical>,
    scroll_offsets: &HashMap<NodeId, (f32, f32)>,
    painter: &mut Painter<'_>,
) {
    let mut next_synthetic = OVERLAY_SYNTHETIC_BASE;
    paint_tree_inner(
        widget,
        layout,
        snapshot,
        theme,
        painter,
        Some(viewport),
        scroll_offsets,
        true,
        &mut next_synthetic,
    );
}

/// Variant of [`paint_widget_tree_overlays_or_primitives`] that applies per-`ScrollView`
/// scroll offsets `(scroll_x, scroll_y)` alongside viewport clipping.
pub fn paint_widget_tree_with_scroll<M>(
    widget: &WidgetNode<M>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    theme: &Theme,
    scroll_offsets: &HashMap<NodeId, (f32, f32)>,
    painter: &mut Painter<'_>,
) {
    let mut next_synthetic = OVERLAY_SYNTHETIC_BASE;
    let viewport = node_logical_rect(snapshot, layout.id);
    paint_tree_inner(
        widget,
        layout,
        snapshot,
        theme,
        painter,
        viewport,
        scroll_offsets,
        true,
        &mut next_synthetic,
    );
}

/// Convenience helper that compiles sequential layout IDs starting at `root_id`
/// and invokes [`paint_widget_tree_overlays_or_primitives`].
pub fn paint_widget_tree_from_root_id<M: Clone>(
    widget: &WidgetNode<M>,
    root_id: NodeId,
    snapshot: &LayoutSnapshot,
    theme: &Theme,
    painter: &mut Painter<'_>,
) {
    let layout = widget.to_layout(root_id);
    paint_widget_tree_overlays_or_primitives(widget, &layout, snapshot, theme, painter);
}

fn has_area(rect: Rect<Logical>) -> bool {
    rect.size.width.get() > 0.0 && rect.size.height.get() > 0.0
}

#[allow(clippy::too_many_arguments)]
fn paint_tree_inner<M>(
    widget: &WidgetNode<M>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    theme: &Theme,
    painter: &mut Painter<'_>,
    viewport: Option<Rect<Logical>>,
    scroll_offsets: &HashMap<NodeId, (f32, f32)>,
    draw_primitives: bool,
    next_synthetic: &mut u64,
) {
    match widget {
        WidgetNode::Tooltip(t) => {
            paint_tree_inner(
                &t.child,
                layout,
                snapshot,
                theme,
                painter,
                viewport,
                scroll_offsets,
                draw_primitives,
                next_synthetic,
            );
        }
        WidgetNode::Popover(p) => {
            if let Some(anchor) = p.children.first() {
                paint_tree_inner(
                    anchor,
                    layout,
                    snapshot,
                    theme,
                    painter,
                    viewport,
                    scroll_offsets,
                    draw_primitives,
                    next_synthetic,
                );
            }
            if p.open
                && let Some(content) = p.children.get(1)
            {
                let ctx = theme_layout_context(theme);
                if let Some((_overlay_rect, content_layout, overlay_snapshot)) =
                    resolve_popover_overlay(p, layout, snapshot, &ctx, next_synthetic)
                {
                    paint_tree_inner(
                        content,
                        &content_layout,
                        &overlay_snapshot,
                        theme,
                        painter,
                        viewport,
                        scroll_offsets,
                        draw_primitives,
                        next_synthetic,
                    );
                }
            }
        }
        WidgetNode::Canvas(c) => {
            if let Some(rect) = node_logical_rect(snapshot, layout.id)
                && has_area(rect)
            {
                paint_canvas_with_theme(c, rect, theme, painter);
            }
        }
        WidgetNode::ScrollView(sv) => {
            if let Some(rect) = node_logical_rect(snapshot, layout.id) {
                let (sx, sy) = scroll_offsets
                    .get(&layout.id)
                    .copied()
                    .unwrap_or((0.0, 0.0));
                painter.with_clip(rect, |p| {
                    p.with_offset(-safe_coord(sx), -safe_coord(sy), |p| {
                        for (child, child_layout) in sv.children.iter().zip(&layout.children) {
                            paint_tree_inner(
                                child,
                                child_layout,
                                snapshot,
                                theme,
                                p,
                                viewport,
                                scroll_offsets,
                                draw_primitives,
                                next_synthetic,
                            );
                        }
                    });
                });
            } else {
                for (child, child_layout) in sv.children.iter().zip(&layout.children) {
                    paint_tree_inner(
                        child,
                        child_layout,
                        snapshot,
                        theme,
                        painter,
                        viewport,
                        scroll_offsets,
                        draw_primitives,
                        next_synthetic,
                    );
                }
            }
        }
        WidgetNode::Card(card) => {
            if draw_primitives
                && let Some(rect) = node_logical_rect(snapshot, layout.id)
                && has_area(rect)
            {
                // A theme token (`Styled::bg`) follows the active theme; a fixed
                // `background_color` comes next, then the variant's surface.
                let bg = card
                    .style
                    .background
                    .map(|token| token.resolve(theme))
                    .or(card.background_color)
                    .unwrap_or(match card.variant {
                        CardVariant::Muted => theme.colors.muted,
                        _ => theme.colors.surface,
                    });
                let (border_width, border_color) = match card.variant {
                    // Interactive marks the keyboard-owner / focused card: draw the
                    // focus ring token, 2px unless the card styles its own width.
                    CardVariant::Interactive => (
                        card.style.border_width.unwrap_or(2.0),
                        theme_color(theme.colors.ring),
                    ),
                    CardVariant::Outlined | CardVariant::Elevated => {
                        (1.0, theme_color(theme.colors.border))
                    }
                    CardVariant::Plain | CardVariant::Muted => (0.0, Color::TRANSPARENT),
                };
                painter.rect(
                    rect,
                    RectStyle::solid(theme_color(bg))
                        .radius(card.border_radius.unwrap_or(theme.radii.md))
                        .border(border_width, border_color),
                );
            }
            for (child, child_layout) in card.children.iter().zip(&layout.children) {
                paint_tree_inner(
                    child,
                    child_layout,
                    snapshot,
                    theme,
                    painter,
                    viewport,
                    scroll_offsets,
                    draw_primitives,
                    next_synthetic,
                );
            }
        }
        WidgetNode::Button(b) => {
            if draw_primitives
                && let Some(rect) = node_logical_rect(snapshot, layout.id)
                && has_area(rect)
            {
                let resolved = b.resolve_style(theme, crate::inputs::ButtonState::default());
                painter.rect(
                    rect,
                    RectStyle::solid(theme_color(resolved.background))
                        .radius(b.style.border_radius.unwrap_or(theme.radii.md))
                        .border(b.resolved_border_width(), theme_color(resolved.border)),
                );
            }
        }
        WidgetNode::TextInput(ti) => {
            if draw_primitives
                && let Some(rect) = node_logical_rect(snapshot, layout.id)
                && has_area(rect)
            {
                let fill = if ti.disabled {
                    theme.colors.disabled_bg
                } else {
                    theme.colors.surface
                };
                let border = if ti.invalid {
                    theme.colors.danger
                } else {
                    theme.colors.input
                };
                painter.rect(
                    rect,
                    RectStyle::solid(theme_color(fill))
                        .radius(theme.radii.sm)
                        .border(1.0, theme_color(border)),
                );
            }
        }
        WidgetNode::Separator(_) => {
            if draw_primitives
                && let Some(rect) = node_logical_rect(snapshot, layout.id)
                && has_area(rect)
            {
                painter.fill_rect(rect, theme_color(theme.colors.border));
            }
        }
        WidgetNode::Dialog(d) => {
            if d.open {
                if draw_primitives
                    && d.modal
                    && let Some(vp) = viewport
                    && has_area(vp)
                {
                    painter.fill_rect(vp, dialog_scrim_color(theme));
                }
                let ctx = theme_layout_context(theme);
                let (panel_rect, detached) =
                    resolve_dialog_geometry(d, layout, snapshot, &ctx, next_synthetic);
                if draw_primitives && has_area(panel_rect) {
                    painter.rect(
                        panel_rect,
                        RectStyle::solid(theme_color(theme.colors.surface_overlay))
                            .radius(theme.radii.lg)
                            .border(1.0, theme_color(theme.colors.border)),
                    );
                }
                if let Some((content_layout, content_snapshot)) = detached {
                    paint_tree_inner(
                        &d.content,
                        &content_layout,
                        &content_snapshot,
                        theme,
                        painter,
                        viewport,
                        scroll_offsets,
                        draw_primitives,
                        next_synthetic,
                    );
                } else if let Some(content_layout) = layout.children.first() {
                    paint_tree_inner(
                        &d.content,
                        content_layout,
                        snapshot,
                        theme,
                        painter,
                        viewport,
                        scroll_offsets,
                        draw_primitives,
                        next_synthetic,
                    );
                }
            }
        }
        WidgetNode::Menu(m) => {
            if draw_primitives && m.open {
                let ctx = theme_layout_context(theme);
                if let Some(geom) = resolve_menu_geometry(m, layout, snapshot, &ctx)
                    && has_area(geom.container_rect)
                {
                    painter.rect(
                        geom.container_rect,
                        RectStyle::solid(theme_color(theme.colors.surface_overlay))
                            .radius(theme.radii.md)
                            .border(1.0, theme_color(theme.colors.border)),
                    );
                    for item_layout in &geom.items {
                        if !has_area(item_layout.rect) {
                            continue;
                        }
                        if item_layout.separator {
                            let line_y = item_layout.rect.origin.y.get()
                                + (item_layout.rect.size.height.get() - 1.0).max(0.0) * 0.5;
                            let divider = Rect::new(
                                item_layout.rect.origin.x.get(),
                                line_y,
                                item_layout.rect.size.width.get(),
                                1.0,
                            );
                            painter.fill_rect(divider, theme_color(theme.colors.border));
                        } else {
                            let fill = if item_layout.disabled {
                                theme.colors.disabled_bg
                            } else {
                                theme.colors.surface_overlay
                            };
                            painter.rect(
                                item_layout.rect,
                                RectStyle::solid(theme_color(fill)).radius(theme.radii.sm),
                            );
                            if !m.items[item_layout.index].children.is_empty()
                                && item_layout.rect.size.width.get() >= 14.
                            {
                                let r = item_layout.rect;
                                let x = r.origin.x.get() + r.size.width.get() - 8.;
                                let y = r.origin.y.get() + r.size.height.get() / 2.;
                                let ink = theme_color(if item_layout.disabled {
                                    theme.colors.disabled_foreground
                                } else {
                                    theme.colors.foreground
                                });
                                let tip = acmeui_core::Point::new(x + 3., y);
                                painter.line(acmeui_core::Point::new(x, y - 3.), tip, 1.5, ink);
                                painter.line(tip, acmeui_core::Point::new(x, y + 3.), 1.5, ink);
                            }
                        }
                    }
                }
            }
        }
        WidgetNode::Table(t) => {
            let table_rect = node_logical_rect(snapshot, layout.id);
            let col_widths: Vec<f32> = t.columns.iter().map(|c| c.width).collect();
            let ctx = theme_layout_context(theme);
            let skip_headers = layout.children.len().saturating_sub(t.rows.len());
            // ROADMAP 204: the header cells paint too; only the rows did, so
            // a header's canvas or button never showed.
            if let Some(header_layout) = layout.children.first().filter(|_| skip_headers > 0) {
                let header_rect = node_logical_rect(snapshot, header_layout.id);
                for (col_idx, (column, cell_layout)) in
                    t.columns.iter().zip(&header_layout.children).enumerate()
                {
                    paint_table_grid_cell(
                        &column.header,
                        cell_layout,
                        table_rect,
                        header_rect,
                        &col_widths,
                        col_idx,
                        t.columns.len(),
                        snapshot,
                        theme,
                        &ctx,
                        painter,
                        viewport,
                        scroll_offsets,
                        draw_primitives,
                        next_synthetic,
                    );
                }
            }
            for (row, row_layout) in t.rows.iter().zip(layout.children.iter().skip(skip_headers)) {
                let row_rect = node_logical_rect(snapshot, row_layout.id);
                let col_count = row.cells.len();
                for (col_idx, (cell, cell_layout)) in
                    row.cells.iter().zip(&row_layout.children).enumerate()
                {
                    paint_table_grid_cell(
                        cell,
                        cell_layout,
                        table_rect,
                        row_rect,
                        &col_widths,
                        col_idx,
                        col_count,
                        snapshot,
                        theme,
                        &ctx,
                        painter,
                        viewport,
                        scroll_offsets,
                        draw_primitives,
                        next_synthetic,
                    );
                }
            }
        }
        WidgetNode::DataGrid(g) => {
            let table_rect = node_logical_rect(snapshot, layout.id);
            let col_widths: Vec<f32> = g.columns.iter().map(|c| c.width).collect();
            let ctx = theme_layout_context(theme);
            let skip_headers = layout.children.len().saturating_sub(g.rows.len());
            // ROADMAP 204: the header cells paint too; only the rows did, so
            // a header's canvas or button never showed.
            if let Some(header_layout) = layout.children.first().filter(|_| skip_headers > 0) {
                let header_rect = node_logical_rect(snapshot, header_layout.id);
                for (col_idx, (column, cell_layout)) in
                    g.columns.iter().zip(&header_layout.children).enumerate()
                {
                    paint_table_grid_cell(
                        &column.header,
                        cell_layout,
                        table_rect,
                        header_rect,
                        &col_widths,
                        col_idx,
                        g.columns.len(),
                        snapshot,
                        theme,
                        &ctx,
                        painter,
                        viewport,
                        scroll_offsets,
                        draw_primitives,
                        next_synthetic,
                    );
                }
            }
            for (row, row_layout) in g.rows.iter().zip(layout.children.iter().skip(skip_headers)) {
                let row_rect = node_logical_rect(snapshot, row_layout.id);
                let col_count = row.cells.len();
                for (col_idx, (cell, cell_layout)) in
                    row.cells.iter().zip(&row_layout.children).enumerate()
                {
                    paint_table_grid_cell(
                        cell,
                        cell_layout,
                        table_rect,
                        row_rect,
                        &col_widths,
                        col_idx,
                        col_count,
                        snapshot,
                        theme,
                        &ctx,
                        painter,
                        viewport,
                        scroll_offsets,
                        draw_primitives,
                        next_synthetic,
                    );
                }
            }
        }
        WidgetNode::Row(_)
        | WidgetNode::Column(_)
        | WidgetNode::Stack(_)
        | WidgetNode::VirtualList(_)
        | WidgetNode::NavRail(_)
        | WidgetNode::Sidebar(_)
        | WidgetNode::TabBar(_)
        | WidgetNode::Breadcrumb(_) => {
            for (child, child_layout) in widget.children().iter().zip(&layout.children) {
                paint_tree_inner(
                    child,
                    child_layout,
                    snapshot,
                    theme,
                    painter,
                    viewport,
                    scroll_offsets,
                    draw_primitives,
                    next_synthetic,
                );
            }
        }
        // ROADMAP 205: each visible node's content paints in its row; a
        // tree painted nothing.
        WidgetNode::Tree(t) => {
            for ((node, _), row_layout) in t.visible_tree_nodes().into_iter().zip(&layout.children)
            {
                if let Some(content_layout) = row_layout.children.first() {
                    paint_tree_inner(
                        &node.content,
                        content_layout,
                        snapshot,
                        theme,
                        painter,
                        viewport,
                        scroll_offsets,
                        draw_primitives,
                        next_synthetic,
                    );
                }
            }
        }
        WidgetNode::Label(_) => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_table_grid_cell<M>(
    cell: &WidgetNode<M>,
    cell_layout: &LayoutNode,
    table_rect: Option<Rect<Logical>>,
    row_rect: Option<Rect<Logical>>,
    col_widths: &[f32],
    col_idx: usize,
    col_count: usize,
    snapshot: &LayoutSnapshot,
    theme: &Theme,
    ctx: &WidgetLayoutContext,
    painter: &mut Painter<'_>,
    viewport: Option<Rect<Logical>>,
    scroll_offsets: &HashMap<NodeId, (f32, f32)>,
    draw_primitives: bool,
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
            paint_tree_inner(
                cell,
                &sub_layout,
                &sub_snapshot,
                theme,
                painter,
                viewport,
                scroll_offsets,
                draw_primitives,
                next_synthetic,
            );
        }
    } else {
        let snap = override_snap.as_ref().unwrap_or(snapshot);
        paint_tree_inner(
            cell,
            cell_layout,
            snap,
            theme,
            painter,
            viewport,
            scroll_offsets,
            draw_primitives,
            next_synthetic,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{button, canvas, card, column, scroll_view};
    use acmeui_core::DrawCommand;
    use acmeui_layout::LayoutEngine;

    #[test]
    fn theme_color_and_rect_helpers_convert_cleanly() {
        let tc = Theme::dark().colors.primary;
        let c = theme_color(tc);
        assert_eq!(c, Color::rgba(tc.red, tc.green, tc.blue, tc.alpha));

        let lr = LayoutRect {
            x: f32::NAN,
            y: 12.0,
            width: -5.0,
            height: 24.0,
        };
        let logical = layout_rect_to_logical(lr);
        assert_eq!(logical, Rect::new(0.0, 12.0, 0.0, 24.0));
    }

    #[test]
    fn a_card_background_token_follows_the_theme_and_wins_over_a_fixed_colour() {
        use crate::card;
        use acmeui_style::{ColorToken, Styled};
        for theme in [Theme::light(), Theme::dark()] {
            let root = column::<()>()
                .child(
                    card::<()>()
                        .key("token")
                        .padding(8.0)
                        .bg(ColorToken::Ring)
                        .build(),
                )
                .child(
                    card::<()>()
                        .key("both")
                        .padding(8.0)
                        .background_color(theme.colors.danger)
                        .bg(ColorToken::Success)
                        .build(),
                )
                .child(
                    card::<()>()
                        .key("fixed")
                        .padding(8.0)
                        .background_color(theme.colors.info)
                        .build(),
                )
                .build();
            let layout = root.to_layout(NodeId::new(1));
            let snapshot = LayoutEngine::new()
                .compute(&layout, (400.0, 300.0))
                .unwrap();
            let mut painter = Painter::new();
            paint_widget_tree_overlays_or_primitives(
                &root,
                &layout,
                &snapshot,
                &theme,
                &mut painter,
            );
            let fills: Vec<_> = painter
                .finish()
                .commands()
                .iter()
                .filter_map(|cmd| match cmd {
                    DrawCommand::Quad(q) => Some(q.color),
                    _ => None,
                })
                .collect();
            assert_eq!(
                fills,
                [
                    theme_color(theme.colors.ring),
                    theme_color(theme.colors.success),
                    theme_color(theme.colors.info)
                ]
            );
        }
    }

    #[test]
    fn paint_widget_tree_invokes_canvas_with_theme_tokens() {
        let theme = Theme::light();
        let expected_color = theme_color(theme.colors.accent);
        let root = column::<()>()
            .child(
                canvas::<()>()
                    .key("bar")
                    .size(120.0, 40.0)
                    .paint(|painter, rect, th| {
                        painter.fill_rect(rect, theme_color(th.colors.accent));
                    }),
            )
            .build();

        let layout = root.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new()
            .compute(&layout, (400.0, 200.0))
            .unwrap();
        let mut painter = Painter::new();
        paint_widget_tree_overlays_or_primitives(&root, &layout, &snapshot, &theme, &mut painter);
        let scene = painter.finish();

        let quads: Vec<_> = scene
            .commands()
            .iter()
            .filter_map(|cmd| match cmd {
                DrawCommand::Quad(q) => Some(q),
                _ => None,
            })
            .collect();
        assert_eq!(quads.len(), 1);
        assert_eq!(quads[0].color, expected_color);
        assert_eq!(quads[0].rect.size.width.get(), 120.0);
        assert_eq!(quads[0].rect.size.height.get(), 40.0);
    }

    #[test]
    fn paint_widget_tree_clips_scroll_view_and_skips_offscreen_canvas() {
        let theme = Theme::dark();
        let root = scroll_view::<()>("sv")
            .viewport_height(50.0)
            .child(
                column::<()>()
                    .child(
                        canvas::<()>()
                            .key("top")
                            .size(100.0, 40.0)
                            .paint(|p, r, t| p.fill_rect(r, theme_color(t.colors.primary))),
                    )
                    .child(
                        canvas::<()>()
                            .key("offscreen")
                            .size(100.0, 40.0)
                            .paint(|p, r, t| p.fill_rect(r, theme_color(t.colors.danger))),
                    ),
            )
            .build();

        let layout = root.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new().compute(&layout, (200.0, 50.0)).unwrap();
        let mut offsets = HashMap::new();
        offsets.insert(layout.id, (0.0, 60.0));

        let mut painter = Painter::new();
        paint_widget_tree_with_scroll(&root, &layout, &snapshot, &theme, &offsets, &mut painter);
        let scene = painter.finish();

        let quads: Vec<_> = scene
            .commands()
            .iter()
            .filter_map(|cmd| match cmd {
                DrawCommand::Quad(q) => Some(q),
                _ => None,
            })
            .collect();
        // Only the second canvas (y=40..80 shifted by -60 => -20..20) intersects clip 0..50!
        // First canvas (y=0..40 shifted by -60 => -60..-20) is culled.
        assert_eq!(quads.len(), 1);
        assert_eq!(quads[0].color, theme_color(theme.colors.danger));
    }

    #[test]
    fn paint_widget_tree_canvases_skips_button_and_card_chrome() {
        let theme = Theme::light();
        let root = card::<()>()
            .child(button::<()>("ok", "OK").on_click(()))
            .child(
                canvas::<()>()
                    .size(50.0, 20.0)
                    .paint(|p, r, t| p.fill_rect(r, theme_color(t.colors.info))),
            )
            .build();

        let layout = root.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new()
            .compute(&layout, (200.0, 200.0))
            .unwrap();
        let mut painter = Painter::new();
        paint_widget_tree_canvases(&root, &layout, &snapshot, &theme, &mut painter);
        let scene = painter.finish();

        assert_eq!(scene.commands().len(), 1);
    }

    /// ROADMAP 063: the SDK bridge paints Button chrome only (the core
    /// `Painter` has no text primitive), so alignment must not change a byte
    /// of its Scene, and an unaligned button must equal the pre-063 chrome.
    #[test]
    fn bridge_button_paint_is_identical_for_any_text_align() {
        use acmeui_style::{Styled, TextAlign};
        let theme = Theme::light();
        let scene_for = |align: Option<TextAlign>| {
            let mut b = button::<()>("ok", "Save changes").full_width(true);
            if let Some(a) = align {
                b = b.text_align(a);
            }
            let root = column::<()>().width(240.0).child(b.on_click(())).build();
            let layout = root.to_layout(NodeId::new(1));
            let snapshot = LayoutEngine::new()
                .compute(&layout, (400.0, 200.0))
                .unwrap();
            let rect = node_logical_rect(&snapshot, layout.children[0].id).unwrap();
            let mut painter = Painter::new();
            paint_widget_tree_overlays_or_primitives(
                &root,
                &layout,
                &snapshot,
                &theme,
                &mut painter,
            );
            (painter.finish(), rect)
        };
        let (unset, rect) = scene_for(None);
        // Pre-063 reference: exactly one bordered, rounded chrome quad.
        let resolved = button::<()>("ok", "Save changes")
            .resolve_style(&theme, crate::inputs::ButtonState::default());
        let mut reference = Painter::new();
        reference.rect(
            rect,
            RectStyle::solid(theme_color(resolved.background))
                .radius(theme.radii.md)
                .border(1.0, theme_color(resolved.border)),
        );
        let reference = reference.finish();
        assert_eq!(unset, reference);
        assert_eq!(format!("{unset:?}"), format!("{reference:?}"));
        for align in [TextAlign::Left, TextAlign::Center, TextAlign::Right] {
            let (scene, _) = scene_for(Some(align));
            assert_eq!(format!("{scene:?}"), format!("{unset:?}"), "{align:?}");
        }
    }

    /// Paints a single fixed-size card and returns its chrome quad's
    /// (border_width, border_color).
    fn card_chrome(builder: crate::CardBuilder<()>, theme: &Theme) -> (f32, Color) {
        use acmeui_layout::Length;
        use acmeui_style::prelude::*;
        let root = builder.w(Length::px(120.0)).h(Length::px(60.0)).build();
        let layout = root.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new()
            .compute(&layout, (200.0, 200.0))
            .unwrap();
        let mut painter = Painter::new();
        paint_widget_tree_overlays_or_primitives(&root, &layout, &snapshot, theme, &mut painter);
        let scene = painter.finish();
        let quad = scene
            .commands()
            .iter()
            .find_map(|cmd| match cmd {
                DrawCommand::Quad(q) => Some(q),
                _ => None,
            })
            .expect("card chrome quad");
        (quad.border_width, quad.border_color)
    }

    #[test]
    fn interactive_card_draws_ring_border_and_other_variants_are_unchanged() {
        use acmeui_style::prelude::*;
        let theme = Theme::light();
        let ring = theme_color(theme.colors.ring);
        let border = theme_color(theme.colors.border);
        assert_ne!(ring, border, "test needs distinct ring/border tokens");

        // Interactive: focus ring colour at the default 2px.
        assert_eq!(
            card_chrome(card::<()>().variant(CardVariant::Interactive), &theme),
            (2.0, ring)
        );
        // Interactive honours an explicit style border width.
        assert_eq!(
            card_chrome(
                card::<()>()
                    .variant(CardVariant::Interactive)
                    .border_width(3.0),
                &theme
            ),
            (3.0, ring)
        );
        // Outlined / Elevated keep the 1px theme border.
        for variant in [CardVariant::Outlined, CardVariant::Elevated] {
            assert_eq!(
                card_chrome(card::<()>().variant(variant), &theme),
                (1.0, border),
                "{variant:?}"
            );
        }
        // Plain / Muted stay borderless.
        for variant in [CardVariant::Plain, CardVariant::Muted] {
            assert_eq!(
                card_chrome(card::<()>().variant(variant), &theme).0,
                0.0,
                "{variant:?}"
            );
        }
    }

    #[test]
    fn detached_dialog_and_popover_keep_text_alignment_and_scroll_metrics() {
        use crate::{dialog, label, popover};
        use acmeui_style::{Styled, TextAlign};

        let content = |align| {
            scroll_view::<()>("overlay-scroll")
                .viewport_height(30.0)
                .child(crate::label_builder("First").text_align(align).build())
                .child(label("Second"))
                .child(label("Third"))
                .build()
        };
        let dialog = dialog("dialog", content(TextAlign::Right)).open(true);
        let popover = popover("popover", label("Anchor"))
            .open(true)
            .content(content(TextAlign::Center));
        let anchor = LayoutNode::leaf(NodeId::new(1), acmeui_layout::LayoutStyle::default());
        let mut snapshot = LayoutSnapshot::default();
        snapshot.insert(
            anchor.id,
            LayoutRect {
                x: 40.0,
                y: 20.0,
                width: 100.0,
                height: 24.0,
            },
        );
        let context = default_layout_context();
        let mut next_synthetic = OVERLAY_SYNTHETIC_BASE;
        let (_, detached_dialog) =
            resolve_dialog_geometry(&dialog, &anchor, &snapshot, &context, &mut next_synthetic);
        let (_, popover_layout, popover_snapshot) =
            resolve_popover_overlay(&popover, &anchor, &snapshot, &context, &mut next_synthetic)
                .unwrap();
        for ((layout, detached), align, x, y) in [
            (detached_dialog.unwrap(), TextAlign::Right, 56.0, 36.0),
            (
                (popover_layout, popover_snapshot),
                TextAlign::Center,
                40.0,
                44.0 + POPOVER_GAP,
            ),
        ] {
            let label_id = layout.children[0].id;
            let rect = detached.get(label_id).unwrap();
            assert_eq!((rect.x, rect.y), (x, y));
            assert_eq!(detached.text_align(label_id), Some(align));
            assert_eq!(detached.text_align(layout.children[1].id), None);
            let metrics = detached.scroll_metrics(layout.id).unwrap();
            assert_eq!(metrics.viewport_height, 30.0);
            assert!(metrics.content_height > metrics.viewport_height);
        }
    }

    #[test]
    fn paint_widget_tree_renders_open_dialog_content_and_popover_overlay() {
        use crate::{dialog, label, popover, row};

        let theme = Theme::light();
        let root = column::<()>()
            .child(
                popover(
                    "pop",
                    row::<()>()
                        .child(button("anchor_a", "A"))
                        .child(button("anchor_b", "B")),
                )
                .open(true)
                .content(
                    card::<()>().child(
                        canvas::<()>()
                            .key("pop_canvas")
                            .size(48.0, 24.0)
                            .paint(|p, r, t| p.fill_rect(r, theme_color(t.colors.success))),
                    ),
                )
                .build(),
            )
            .child(
                dialog(
                    "dlg",
                    column::<()>()
                        .child(label("Proceed?"))
                        .child(button("confirm", "Confirm"))
                        .child(
                            canvas::<()>()
                                .key("dlg_canvas")
                                .size(32.0, 16.0)
                                .paint(|p, r, t| p.fill_rect(r, theme_color(t.colors.accent))),
                        )
                        .build(),
                )
                .open(true)
                .width(280.0)
                .build(),
            )
            .build();

        let layout = root.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new()
            .compute(&layout, (400.0, 400.0))
            .unwrap();
        let mut painter = Painter::new();
        paint_widget_tree_overlays_or_primitives(&root, &layout, &snapshot, &theme, &mut painter);
        let scene = painter.finish_checked().expect("valid scene");

        let quads: Vec<_> = scene
            .commands()
            .iter()
            .filter_map(|cmd| match cmd {
                DrawCommand::Quad(q) => Some(q),
                _ => None,
            })
            .collect();
        // Should include anchor buttons, popover canvas/card, dialog panel, confirm button, and dialog canvas.
        assert!(
            quads
                .iter()
                .any(|q| q.color == theme_color(theme.colors.success)),
            "popover overlay canvas must paint"
        );
        assert!(
            quads
                .iter()
                .any(|q| q.color == theme_color(theme.colors.accent)),
            "dialog content canvas must paint even with Length::Auto height"
        );
    }

    #[test]
    fn paint_widget_tree_renders_headerless_table_and_compound_cells() {
        use crate::{DataGridColumn, DataGridRow, TableRow, datagrid, row, table};

        let theme = Theme::light();
        let root = column::<()>()
            .child(
                table::<()>("headless")
                    .add_row(TableRow::new(vec![
                        row::<()>()
                            .child(button("row0_btn", "Row0"))
                            .child(
                                canvas::<()>()
                                    .size(20.0, 12.0)
                                    .paint(|p, r, t| p.fill_rect(r, theme_color(t.colors.warning))),
                            )
                            .build(),
                    ]))
                    .build(),
            )
            .child(
                datagrid::<()>("grid")
                    .column(DataGridColumn::new("col", crate::label("Col"), 160.0))
                    .add_row(DataGridRow::new(vec![
                        row::<()>()
                            .child(
                                canvas::<()>()
                                    .size(20.0, 12.0)
                                    .paint(|p, r, t| p.fill_rect(r, theme_color(t.colors.danger))),
                            )
                            .build(),
                    ]))
                    .build(),
            )
            .build();

        let layout = root.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new()
            .compute(&layout, (300.0, 200.0))
            .unwrap();
        let mut painter = Painter::new();
        paint_widget_tree_overlays_or_primitives(&root, &layout, &snapshot, &theme, &mut painter);
        let scene = painter.finish_checked().expect("valid scene");

        let colors: Vec<_> = scene
            .commands()
            .iter()
            .filter_map(|cmd| match cmd {
                DrawCommand::Quad(q) => Some(q.color),
                _ => None,
            })
            .collect();
        assert!(
            colors.contains(&theme_color(theme.colors.warning)),
            "headerless table row 0 compound cell must render"
        );
        assert!(
            colors.contains(&theme_color(theme.colors.danger)),
            "datagrid compound cell must render"
        );
    }

    /// ROADMAP 205: each visible tree node's content paints in its row,
    /// indented by its depth; an unsized tree lays out every visible node.
    #[test]
    fn tree_rows_paint_their_content_indented_by_depth() {
        use crate::{TreeNode, tree};

        let theme = Theme::light();
        let swatch = |pick: fn(&Theme) -> acmeui_theme::ThemeColor| {
            canvas::<()>()
                .size(10.0, 10.0)
                .paint(move |p, r, t| p.fill_rect(r, theme_color(pick(t))))
                .build()
        };
        let mut sample = tree::<()>("t").indent(16.0).child(
            TreeNode::new("root", swatch(|t| t.colors.warning))
                .expanded(true)
                .child(TreeNode::new("leaf", swatch(|t| t.colors.danger))),
        );
        for i in 0..5 {
            sample = sample.child(TreeNode::new(format!("n{i}"), crate::label("n")));
        }
        let root = column::<()>().child(sample.build()).build();
        let layout = root.to_layout(NodeId::new(1));
        assert_eq!(
            layout.children[0].children.len(),
            7,
            "every visible node has a row"
        );
        let snapshot = LayoutEngine::new()
            .compute(&layout, (300.0, 400.0))
            .unwrap();
        let mut painter = Painter::new();
        paint_widget_tree_overlays_or_primitives(&root, &layout, &snapshot, &theme, &mut painter);
        let scene = painter.finish_checked().expect("valid scene");
        let at = |color| {
            scene.commands().iter().find_map(|cmd| match cmd {
                DrawCommand::Quad(q) if q.color == color => {
                    Some((q.rect.origin.x.get(), q.rect.origin.y.get()))
                }
                _ => None,
            })
        };
        let parent = at(theme_color(theme.colors.warning)).expect("the root's content paints");
        let child = at(theme_color(theme.colors.danger)).expect("the child's content paints");
        assert_eq!(child.0 - parent.0, 16.0, "one indent level");
        assert!(child.1 >= parent.1 + 24.0, "the child's row is below");
    }

    /// ROADMAP 204: header cells paint, and each row cell lies on its
    /// column, in both a table and a data grid.
    #[test]
    fn grid_headers_paint_and_row_cells_sit_on_their_columns() {
        use crate::{DataGridColumn, DataGridRow, TableColumn, TableRow, datagrid, table};

        let theme = Theme::light();
        let swatch = |w: f32| {
            canvas::<()>()
                .size(w, 12.0)
                .paint(|p, r, t| p.fill_rect(r, theme_color(t.colors.warning)))
                .build()
        };
        let root = column::<()>()
            .child(
                table::<()>("t")
                    .column(TableColumn::new("a", swatch(10.0), 100.0))
                    .column(TableColumn::new("b", crate::label("B"), 60.0))
                    .add_row(TableRow::new(vec![crate::label("x"), swatch(30.0)]))
                    .build(),
            )
            .child(
                datagrid::<()>("g")
                    .column(DataGridColumn::new("a", swatch(10.0), 80.0))
                    .column(DataGridColumn::new("b", crate::label("B"), 60.0))
                    .add_row(DataGridRow::new(vec![crate::label("x"), swatch(30.0)]))
                    .build(),
            )
            .build();
        let layout = root.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new()
            .compute(&layout, (400.0, 300.0))
            .unwrap();
        let mut painter = Painter::new();
        paint_widget_tree_overlays_or_primitives(&root, &layout, &snapshot, &theme, &mut painter);
        let scene = painter.finish_checked().expect("valid scene");
        let warm = theme_color(theme.colors.warning);
        let mut quads: Vec<(f32, f32)> = scene
            .commands()
            .iter()
            .filter_map(|cmd| match cmd {
                DrawCommand::Quad(q) if q.color == warm => {
                    Some((q.rect.origin.x.get(), q.rect.size.width.get()))
                }
                _ => None,
            })
            .collect();
        quads.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        // A swatch fills its cell: the header swatches fill the first column
        // at x 0, and the row swatches fill the 60 px second column, after
        // the first: 100 px in the table, 80 px in the grid.
        assert_eq!(
            quads,
            [(0.0, 80.0), (0.0, 100.0), (80.0, 60.0), (100.0, 60.0)]
        );
        for (grid, width) in [(&layout.children[0], 100.0), (&layout.children[1], 80.0)] {
            let cell = &grid.children[1].children[0];
            assert_eq!(cell.style.width, acmeui_layout::Length::px(width));
        }
    }

    #[test]
    fn open_modal_dialog_paints_scrim_before_panel_and_non_modal_or_closed_do_not() {
        use crate::{dialog, label};

        let theme = Theme::light();
        let make_tree = |open: bool, modal: bool| {
            column::<()>()
                .size(400.0, 300.0)
                .child(
                    dialog("dlg", label("Body"))
                        .open(open)
                        .modal(modal)
                        .width(240.0)
                        .build(),
                )
                .build()
        };

        let render_quads = |root: &WidgetNode<()>| {
            let layout = root.to_layout(NodeId::new(1));
            let snapshot = LayoutEngine::new()
                .compute(&layout, (400.0, 300.0))
                .unwrap();
            let mut painter = Painter::new();
            paint_widget_tree_overlays_or_primitives(
                root,
                &layout,
                &snapshot,
                &theme,
                &mut painter,
            );
            let scene = painter.finish_checked().expect("valid scene");
            scene
                .commands()
                .iter()
                .filter_map(|cmd| match cmd {
                    DrawCommand::Quad(q) => Some(*q),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };

        // Open + modal: full-viewport scrim BEFORE dialog panel.
        let modal_quads = render_quads(&make_tree(true, true));
        assert!(
            modal_quads.len() >= 2,
            "open modal dialog must paint scrim + panel, got {modal_quads:?}"
        );
        assert_eq!(modal_quads[0].rect, Rect::new(0.0, 0.0, 400.0, 300.0));
        assert!(
            modal_quads[0].color.a > 0.0 && modal_quads[0].color.a < 1.0,
            "scrim should be translucent: {:?}",
            modal_quads[0].color
        );
        assert_ne!(
            modal_quads[0].color,
            theme_color(theme.colors.surface_overlay)
        );
        assert_eq!(
            modal_quads[1].color,
            theme_color(theme.colors.surface_overlay)
        );
        assert_eq!(modal_quads[1].rect.size.width.get(), 240.0);

        // Open + non-modal: panel only, no scrim.
        let non_modal_quads = render_quads(&make_tree(true, false));
        assert_eq!(non_modal_quads.len(), 1);
        assert_eq!(
            non_modal_quads[0].color,
            theme_color(theme.colors.surface_overlay)
        );
        assert_eq!(non_modal_quads[0].rect.size.width.get(), 240.0);

        // Closed + modal: paints nothing.
        let closed_quads = render_quads(&make_tree(false, true));
        assert!(closed_quads.is_empty(), "closed dialog must paint nothing");
    }

    #[test]
    fn menu_parent_indicator_uses_the_theme_ink() {
        let theme = Theme::dark();
        for parent in [false, true] {
            let mut item = crate::menu_item::<()>("parent", "More");
            if parent {
                item = item.submenu(crate::menu_item("child", "Child"));
            }
            let menu = crate::menu("file").open(true).item(item).build();
            let layout = menu.to_layout(NodeId::new(1));
            let snap = LayoutEngine::new().compute(&layout, (240., 200.)).unwrap();
            let mut painter = Painter::new();
            paint_widget_tree_overlays_or_primitives(&menu, &layout, &snap, &theme, &mut painter);
            let scene = painter.finish_checked().unwrap();
            assert_eq!(scene.commands().iter().any(|cmd| matches!(cmd, DrawCommand::Mesh { triangles,color }
                if *color == theme_color(theme.colors.foreground) && !triangles.is_empty() && triangles.iter().flatten().all(|p|p.x.get()>170.))), parent);
        }
    }

    #[test]
    fn open_menu_paints_container_items_separator_and_disabled_styling() {
        use crate::{menu, menu_item};

        for theme in [Theme::light(), Theme::dark()] {
            let open_menu = menu::<()>("file")
                .open(true)
                .item(menu_item("new", "New").on_click(()))
                .separator()
                .item(menu_item("save", "Save").disabled(true).on_click(()))
                .build();
            let layout =
                open_menu.to_layout_with_context(NodeId::new(1), &theme_layout_context(&theme));
            let snapshot = LayoutEngine::new()
                .compute(&layout, (400.0, 400.0))
                .unwrap();
            let mut painter = Painter::new();
            paint_widget_tree_overlays_or_primitives(
                &open_menu,
                &layout,
                &snapshot,
                &theme,
                &mut painter,
            );
            let scene = painter.finish_checked().expect("valid scene");
            let quads: Vec<_> = scene
                .commands()
                .iter()
                .filter_map(|cmd| match cmd {
                    DrawCommand::Quad(q) => Some(*q),
                    _ => None,
                })
                .collect();

            // Expect container + enabled item + 1px separator + disabled item = 4 quads.
            assert_eq!(
                quads.len(),
                4,
                "expected container + 3 item quads, got {quads:?}"
            );
            assert_eq!(quads[0].color, theme_color(theme.colors.surface_overlay));
            assert_eq!(quads[0].border_color, theme_color(theme.colors.border));
            assert_eq!(quads[0].radius, theme.radii.md);

            // Enabled item
            assert_eq!(quads[1].color, theme_color(theme.colors.surface_overlay));
            // Separator line
            assert_eq!(quads[2].color, theme_color(theme.colors.border));
            assert_eq!(quads[2].rect.size.height.get(), 1.0);
            // Disabled item uses disabled_bg and differs from enabled item
            assert_eq!(quads[3].color, theme_color(theme.colors.disabled_bg));
            assert_ne!(quads[3].color, quads[1].color);

            // Closed menu paints nothing.
            let closed_menu = menu::<()>("file")
                .open(false)
                .item(menu_item("new", "New").on_click(()))
                .build();
            let closed_layout =
                closed_menu.to_layout_with_context(NodeId::new(1), &theme_layout_context(&theme));
            let closed_snapshot = LayoutEngine::new()
                .compute(&closed_layout, (400.0, 400.0))
                .unwrap();
            let mut closed_painter = Painter::new();
            paint_widget_tree_overlays_or_primitives(
                &closed_menu,
                &closed_layout,
                &closed_snapshot,
                &theme,
                &mut closed_painter,
            );
            assert!(
                closed_painter.finish().commands().is_empty(),
                "closed menu must paint nothing"
            );
        }
    }

    #[test]
    fn paint_widget_tree_with_viewport_uses_explicit_scrim_bounds_and_canvases_skips_overlay_chrome()
     {
        use crate::{dialog, label, menu, menu_item};

        let root_dialog = dialog::<()>("dlg", label("Confirm"))
            .open(true)
            .modal(true)
            .width(240.0)
            .build();
        let layout = root_dialog.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new()
            .compute(&layout, (300.0, 200.0))
            .unwrap();
        let explicit_vp = Rect::new(0.0, 0.0, 800.0, 600.0);

        for theme in [Theme::light(), Theme::dark()] {
            let mut vp_painter = Painter::new();
            paint_widget_tree_with_viewport(
                &root_dialog,
                &layout,
                &snapshot,
                &theme,
                explicit_vp,
                &mut vp_painter,
            );
            let vp_quads: Vec<_> = vp_painter
                .finish_checked()
                .expect("valid scene")
                .commands()
                .iter()
                .filter_map(|cmd| match cmd {
                    DrawCommand::Quad(q) => Some(*q),
                    _ => None,
                })
                .collect();
            assert_eq!(vp_quads.len(), 2);
            assert_eq!(vp_quads[0].rect, explicit_vp);
            assert!(vp_quads[0].color.a > 0.0 && vp_quads[0].color.a < 1.0);
            assert_eq!(vp_quads[1].rect.size.width.get(), 240.0);
            assert_eq!(vp_quads[1].color, theme_color(theme.colors.surface_overlay));
        }

        // `paint_widget_tree_canvases` must skip modal scrim, dialog panel, and open menu chrome.
        let theme = Theme::light();
        let combo = column::<()>()
            .size(400.0, 300.0)
            .child(root_dialog)
            .child(
                menu::<()>("m")
                    .open(true)
                    .item(menu_item("a", "Alpha"))
                    .build(),
            )
            .build();
        let combo_layout = combo.to_layout(NodeId::new(1));
        let combo_snap = LayoutEngine::new()
            .compute(&combo_layout, (400.0, 300.0))
            .unwrap();
        let mut canvas_painter = Painter::new();
        paint_widget_tree_canvases(
            &combo,
            &combo_layout,
            &combo_snap,
            &theme,
            &mut canvas_painter,
        );
        assert!(
            canvas_painter.finish().commands().is_empty(),
            "canvases-only pass must not paint scrim or menu chrome"
        );
    }

    #[test]
    fn resolve_menu_geometry_respects_open_state_and_context_item_height() {
        use crate::{menu, menu_item};

        let m = menu::<()>("file")
            .open(true)
            .item(menu_item("new", "New"))
            .separator()
            .item(menu_item("save", "Save").disabled(true));
        let node = WidgetNode::Menu(m.clone());
        let ctx = WidgetLayoutContext {
            control_height: 44.0,
            ..default_layout_context()
        };
        let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
        let snapshot = LayoutEngine::new()
            .compute(&layout, (300.0, 300.0))
            .unwrap();

        let geom = resolve_menu_geometry(&m, &layout, &snapshot, &ctx).expect("open menu geometry");
        assert_eq!(geom.container_rect.size.width.get(), 200.0);
        assert_eq!(geom.items.len(), 3);
        assert_eq!(geom.items[0].rect.size.height.get(), 44.0);
        assert!(geom.items[1].separator);
        assert_eq!(geom.items[1].rect.size.height.get(), MENU_SEPARATOR_HEIGHT);
        assert!(geom.items[2].disabled);
        assert_eq!(geom.items[2].rect.size.height.get(), 44.0);

        let closed = m.open(false);
        assert!(resolve_menu_geometry(&closed, &layout, &snapshot, &ctx).is_none());
    }

    #[test]
    fn paint_widget_tree_with_viewport_and_scroll_combines_explicit_scrim_and_scroll_offset() {
        use crate::{button, dialog, scroll_view};

        let sv = scroll_view::<()>("scroll")
            .viewport_height(60.0)
            .child(
                column::<()>()
                    .size(120.0, 80.0)
                    .child(button("item", "Item"))
                    .build(),
            )
            .build();
        let dlg = dialog::<()>("dlg", sv).open(true).modal(true).build();
        let root = column::<()>().size(200.0, 200.0).child(dlg).build();
        let layout = root.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new()
            .compute(&layout, (200.0, 200.0))
            .unwrap();
        let scroll_id = layout.children[0].children[0].id;
        let scroll_offsets = HashMap::from([(scroll_id, (0.0, 25.0))]);
        let explicit_vp = Rect::new(0.0, 0.0, 640.0, 480.0);
        let theme = Theme::light();

        let mut painter = Painter::new();
        paint_widget_tree_with_viewport_and_scroll(
            &root,
            &layout,
            &snapshot,
            &theme,
            explicit_vp,
            &scroll_offsets,
            &mut painter,
        );
        let scene = painter.finish_checked().expect("valid scene");
        let commands = scene.commands();
        let has_scrim = commands
            .iter()
            .any(|cmd| matches!(cmd, DrawCommand::Quad(q) if q.rect == explicit_vp));
        assert!(has_scrim, "explicit viewport scrim must be painted");
        assert!(
            commands
                .iter()
                .any(|cmd| matches!(cmd, DrawCommand::PushClip(_))),
            "scroll view clip must be emitted when scroll_offsets are supplied"
        );
    }
}
