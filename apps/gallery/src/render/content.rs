//! Widget-content rendering — DFS dispatch that paints each widget variant.

use acmeui_core::{Color, NodeId, Painter, Rect, RectStyle};
use acmeui_layout::{LayoutNode, LayoutSnapshot};
use acmeui_text::{FontSystem, GlyphAtlas, TextConstraints, TextStyle};
use acmeui_theme::Theme;
use acmeui_widgets::ButtonState;
use acmeui_widgets::WidgetNode;
use acmeui_widgets::label_align_offset;
use acmeui_widgets::painter_bridge::paint_canvas_with_theme;

use crate::render::geometry::{rect_from_array, rect_style, rgba};
use crate::render::style::push_widget_style;
use crate::render::text::{add_shaped_text, add_text};
use crate::types::{GalleryMessage, TEXT_INPUT_MARKER};

/// DFS walk of page content inside the scroll view.
#[allow(clippy::too_many_arguments)]
pub fn render_content(
    painter: &mut Painter<'_>,
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    theme: &Theme,
    scale: f32,
    scroll_y: f32,
    clip: [f32; 4],
    btn_idx: &mut usize,
    hovered: Option<usize>,
    pressed: Option<usize>,
    focused: usize,
    fonts: &mut FontSystem,
    atlas: &mut GlyphAtlas,
    show_focus_rings: bool,
) {
    let colors = theme.colors;
    match widget {
        WidgetNode::Label(l) => {
            if l.text == TEXT_INPUT_MARKER {
                return;
            }
            if let Some(rect) = snapshot.get(layout.id) {
                let fs = l
                    .style
                    .font_size
                    .or(l.font_size)
                    .unwrap_or(theme.typography.body);
                if fs <= 0.0 {
                    return;
                }
                let line_h = l
                    .style
                    .line_height
                    .or(l.line_height)
                    .unwrap_or(fs * theme.typography.line_height);
                let y_text = rect.y - scroll_y + (rect.height - line_h).max(0.0) * 0.5;
                let text_color = l.text_color_in(theme);
                let style = TextStyle {
                    font_size: fs,
                    line_height: line_h,
                    ..TextStyle::default()
                };
                let wrap = match l.wrap {
                    acmeui_widgets::LabelWrap::None => acmeui_text::TextWrap::None,
                    acmeui_widgets::LabelWrap::Word => acmeui_text::TextWrap::WordOrGlyph,
                    acmeui_widgets::LabelWrap::Character => acmeui_text::TextWrap::Glyph,
                };
                let wrapped = l.wrap != acmeui_widgets::LabelWrap::None;
                let truncated = l.style.truncate == Some(true) && !wrapped;
                let shaped = if truncated {
                    fonts.shape_with_ellipsis(&l.text, &style, rect.width, scale)
                } else {
                    fonts.shape(
                        &l.text,
                        &style,
                        TextConstraints {
                            max_width: wrapped.then_some(rect.width),
                            wrap,
                        },
                        scale,
                    )
                };
                let alignment = layout.style.text_align.or(l.style.text_align);
                let text_x = rect.x
                    + label_align_offset(alignment.unwrap_or_default(), rect.width, shaped.width);
                // ROADMAP 130: underline and strikethrough in the text colour.
                let lines: Vec<[f32; 4]> = shaped
                    .line_extents()
                    .into_iter()
                    .filter_map(|(start, end, baseline)| {
                        l.decoration
                            .line_rect(text_x + start, text_x + end, y_text + baseline, fs)
                    })
                    .collect();
                painter.with_clip(rect_from_array(clip), |painter| {
                    for [x, y, w, h] in &lines {
                        painter.rect(
                            Rect::new(*x, *y, *w, *h),
                            RectStyle::solid(rgba(text_color)),
                        );
                    }
                    if alignment.is_some() || truncated {
                        painter.with_clip(
                            Rect::new(rect.x, rect.y - scroll_y, rect.width, rect.height),
                            |painter| {
                                add_shaped_text(
                                    fonts,
                                    atlas,
                                    painter,
                                    &shaped,
                                    [text_x, y_text + shaped.baseline],
                                    text_color,
                                    None,
                                );
                            },
                        );
                    } else {
                        add_shaped_text(
                            fonts,
                            atlas,
                            painter,
                            &shaped,
                            [text_x, y_text + shaped.baseline],
                            text_color,
                            None,
                        );
                    }
                });
            }
        }
        WidgetNode::Button(btn) => {
            if let Some(rect) = snapshot.get(layout.id) {
                let y = rect.y - scroll_y;
                let st = if btn.activate().is_some() {
                    let idx = *btn_idx;
                    *btn_idx += 1;
                    ButtonState {
                        hovered: hovered == Some(idx),
                        pressed: pressed == Some(idx),
                        focused: focused == idx,
                    }
                } else {
                    ButtonState::default()
                };
                let resolved = btn.resolve_style(theme, st);
                painter.rect(
                    Rect::new(rect.x, y, rect.width, rect.height),
                    rect_style(
                        resolved.background,
                        btn.style.border_radius.unwrap_or(theme.radii.md),
                        if st.focused && show_focus_rings {
                            2.0
                        } else {
                            btn.resolved_border_width()
                        },
                        if st.focused && show_focus_rings {
                            resolved.focus
                        } else {
                            resolved.border
                        },
                    ),
                );
                let size = btn.style.font_size.unwrap_or(theme.typography.label);
                // ROADMAP 131: icons sit in the padding the layout reserved.
                let side = acmeui_widgets::icon_size_for(size);
                let top = y + (rect.height - side) * 0.5;
                let (lead, _) = btn.icon_extents(size);
                let default_place = btn.style.text_align.is_none();
                painter.with_clip(rect_from_array(clip), |painter| {
                    if let Some(icon) = btn.leading_icon.filter(|_| default_place) {
                        let x = rect.x + 10.0;
                        acmeui_widgets::paint_icon(
                            painter,
                            icon,
                            Rect::new(x, top, side, side),
                            rgba(resolved.foreground),
                        );
                    }
                    if let Some(icon) = btn.trailing_icon.filter(|_| default_place) {
                        let x = rect.x + rect.width - 10.0 - side;
                        acmeui_widgets::paint_icon(
                            painter,
                            icon,
                            Rect::new(x, top, side, side),
                            rgba(resolved.foreground),
                        );
                    }
                });
                if btn.style.text_align.is_none() {
                    add_text(
                        fonts,
                        atlas,
                        painter,
                        &btn.label,
                        ([rect.x + 10.0 + lead, y + 8.0], size),
                        resolved.foreground,
                        scale,
                        Some(clip),
                        theme.typography.line_height,
                    );
                    return;
                }
                let shaped = fonts.shape(
                    &btn.label,
                    &TextStyle {
                        font_size: size,
                        line_height: btn
                            .style
                            .line_height
                            .unwrap_or(size * theme.typography.line_height),
                        ..TextStyle::default()
                    },
                    TextConstraints::default(),
                    scale,
                );
                let content =
                    btn.content_layout([rect.x, y, rect.width, rect.height], shaped.width, size);
                let origin = [
                    content.label_x,
                    y + (rect.height - shaped.height).max(0.0) / 2.0 + shaped.baseline,
                ];
                let icons = [
                    btn.leading_icon.zip(content.leading),
                    btn.trailing_icon.zip(content.trailing),
                ];
                painter.with_clip(rect_from_array(clip), |painter| {
                    painter.with_clip(Rect::new(rect.x, y, rect.width, rect.height), |painter| {
                        for (icon, [x, y, w, h]) in icons.into_iter().flatten() {
                            let color = rgba(resolved.foreground);
                            acmeui_widgets::paint_icon(painter, icon, Rect::new(x, y, w, h), color);
                        }
                        add_shaped_text(
                            fonts,
                            atlas,
                            painter,
                            &shaped,
                            origin,
                            resolved.foreground,
                            None,
                        );
                    });
                });
            }
        }
        WidgetNode::Canvas(c) => {
            if let Some(rect) = snapshot.get(layout.id) {
                let y = rect.y - scroll_y;
                let canvas_rect = Rect::new(rect.x, y, rect.width, rect.height);
                if rect.width > 0.0 && rect.height > 0.0 {
                    painter.with_clip(rect_from_array(clip), |painter| {
                        paint_canvas_with_theme(c, canvas_rect, theme, painter);
                    });
                }
                if c.activate().is_some() && rect.width > 0.0 && rect.height > 0.0 {
                    let idx = *btn_idx;
                    *btn_idx += 1;
                    if focused == idx && show_focus_rings {
                        painter.rect(
                            canvas_rect,
                            RectStyle::solid(Color::TRANSPARENT)
                                .radius(theme.radii.md)
                                .border(2.0, rgba(colors.ring)),
                        );
                    }
                }
            }
        }
        WidgetNode::Separator(_) => {
            if let Some(rect) = snapshot.get(layout.id) {
                let y = rect.y - scroll_y;
                painter.rect(
                    Rect::new(rect.x, y, rect.width, 1.0),
                    rect_style(colors.border, 0.0, 0.0, colors.border),
                );
            }
        }
        WidgetNode::Tooltip(t) => {
            render_content(
                painter,
                &t.child,
                layout,
                snapshot,
                theme,
                scale,
                scroll_y,
                clip,
                btn_idx,
                hovered,
                pressed,
                focused,
                fonts,
                atlas,
                show_focus_rings,
            );
        }
        WidgetNode::Popover(p) => {
            render_content(
                painter,
                &p.children[0],
                layout,
                snapshot,
                theme,
                scale,
                scroll_y,
                clip,
                btn_idx,
                hovered,
                pressed,
                focused,
                fonts,
                atlas,
                show_focus_rings,
            );
        }
        // Tree: children() is empty; layout leaves pair with visible_nodes().
        WidgetNode::Tree(t) => {
            let visible = t.visible_nodes();
            for (node, child_layout) in visible.iter().zip(layout.children.iter()) {
                if let Some(rect) = snapshot.get(child_layout.id) {
                    let y = rect.y - scroll_y;
                    let selected = t.selected.as_ref() == Some(&node.key);
                    if selected {
                        painter.rect(
                            Rect::new(rect.x, y, rect.width.max(1.0), rect.height.max(1.0)),
                            rect_style(colors.ghost_hover, 0.0, 0.0, colors.ghost_hover),
                        );
                    }
                    if node.has_children {
                        let mark = if node.expanded { "▾" } else { "▸" };
                        add_text(
                            fonts,
                            atlas,
                            painter,
                            mark,
                            ([rect.x + 2.0, y + 2.0], theme.typography.body),
                            colors.muted_foreground,
                            scale,
                            Some(clip),
                            theme.typography.line_height,
                        );
                    }
                }
                paint_label_like(
                    painter,
                    &node.content,
                    child_layout,
                    snapshot,
                    theme,
                    scale,
                    scroll_y,
                    clip,
                    fonts,
                    atlas,
                );
            }
        }
        // Table: layout is header-row + data-row containers.
        WidgetNode::Table(t) => {
            render_table_content(
                painter, t, layout, snapshot, theme, scale, scroll_y, clip, fonts, atlas,
            );
        }
        // DataGrid: same row/column container layout as Table.
        WidgetNode::DataGrid(g) => {
            render_datagrid_content(
                painter, g, layout, snapshot, theme, scale, scroll_y, clip, fonts, atlas,
            );
        }
        // VirtualList: to_layout emits an empty container; paint the visible window.
        WidgetNode::VirtualList(v) => {
            render_vlist_content(
                painter, v, layout, snapshot, theme, scale, scroll_y, clip, fonts, atlas,
            );
        }
        _ => {
            // Render style background / shadow for containers that carry `Style`.
            if let Some(rect) = snapshot.get(layout.id) {
                let style = match widget {
                    WidgetNode::Row(c) | WidgetNode::Column(c) | WidgetNode::Stack(c) => &c.style,
                    WidgetNode::Card(c) => &c.style,
                    WidgetNode::ScrollView(s) => &s.style,
                    _ => return,
                };
                let y = rect.y - scroll_y;
                let r = [rect.x, y, rect.width, rect.height];
                push_widget_style(painter, style, r, theme);
                // Consume the same pre-order slot as collect_hit_regions,
                // before walking any independently actionable children.
                if matches!(widget,
                    WidgetNode::Row(c) | WidgetNode::Column(c) | WidgetNode::Stack(c)
                        if c.message.is_some())
                {
                    let idx = *btn_idx;
                    *btn_idx += 1;
                    if focused == idx && show_focus_rings {
                        painter.rect(
                            rect_from_array(r),
                            RectStyle::solid(Color::TRANSPARENT)
                                .radius(theme.radii.md)
                                .border(2.0, rgba(colors.ring)),
                        );
                    }
                }
            }
            let wc = widget.children();
            for (w, l) in wc.iter().zip(layout.children.iter()) {
                render_content(
                    painter,
                    w,
                    l,
                    snapshot,
                    theme,
                    scale,
                    scroll_y,
                    clip,
                    btn_idx,
                    hovered,
                    pressed,
                    focused,
                    fonts,
                    atlas,
                    show_focus_rings,
                );
            }
        }
    }
}

/// Paint a Label (or nested Label-in-container) at a layout leaf position.
#[allow(clippy::too_many_arguments)]
pub fn paint_label_like(
    painter: &mut Painter<'_>,
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    theme: &Theme,
    scale: f32,
    scroll_y: f32,
    clip: [f32; 4],
    fonts: &mut FontSystem,
    atlas: &mut GlyphAtlas,
) {
    match widget {
        WidgetNode::Label(l) => {
            if l.text == TEXT_INPUT_MARKER {
                return;
            }
            if let Some(rect) = snapshot.get(layout.id) {
                let fs = l.font_size.unwrap_or(theme.typography.body);
                let line_h = fs * theme.typography.line_height;
                let y_text = rect.y - scroll_y + (rect.height - line_h).max(0.0) * 0.5;
                add_text(
                    fonts,
                    atlas,
                    painter,
                    &l.text,
                    ([rect.x + 4.0, y_text], fs),
                    theme.colors.foreground,
                    scale,
                    Some(clip),
                    theme.typography.line_height,
                );
            }
        }
        other => {
            let wc = other.children();
            if wc.is_empty() {
                return;
            }
            for (w, l) in wc.iter().zip(layout.children.iter()) {
                paint_label_like(
                    painter, w, l, snapshot, theme, scale, scroll_y, clip, fonts, atlas,
                );
            }
        }
    }
}

/// Walk the widget+layout tree to find the text‑input marker label.
pub fn find_text_input_marker(
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
) -> Option<NodeId> {
    match widget {
        WidgetNode::Label(l) if l.text == TEXT_INPUT_MARKER => Some(layout.id),
        _ => {
            let wc = widget.children();
            for (w, l) in wc.iter().zip(layout.children.iter()) {
                if let Some(id) = find_text_input_marker(w, l) {
                    return Some(id);
                }
            }
            None
        }
    }
}

/// --- Table rendering sub-function ---
use acmeui_widgets::{DataGrid, Table, VirtualList};

#[allow(clippy::too_many_arguments)]
fn render_table_content(
    painter: &mut Painter<'_>,
    t: &Table<GalleryMessage>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    theme: &Theme,
    scale: f32,
    scroll_y: f32,
    clip: [f32; 4],
    fonts: &mut FontSystem,
    atlas: &mut GlyphAtlas,
) {
    let colors = theme.colors;
    let mut row_i = 0usize;
    if !t.columns.is_empty() {
        if let Some(header_row) = layout.children.get(row_i) {
            if let Some(hr) = snapshot.get(header_row.id) {
                let y = hr.y - scroll_y;
                painter.rect(
                    Rect::new(hr.x, y, hr.width.max(1.0), hr.height.max(1.0)),
                    rect_style(colors.surface, 0.0, 1.0, colors.border),
                );
            }
            for (col, cell_layout) in t.columns.iter().zip(header_row.children.iter()) {
                paint_label_like(
                    painter,
                    &col.header,
                    cell_layout,
                    snapshot,
                    theme,
                    scale,
                    scroll_y,
                    clip,
                    fonts,
                    atlas,
                );
            }
        }
        row_i += 1;
    }
    for (display_i, data_row) in t.rows.iter().enumerate() {
        let Some(row_layout) = layout.children.get(row_i) else {
            break;
        };
        if t.selected_row == Some(display_i)
            && let Some(rr) = snapshot.get(row_layout.id)
        {
            let y = rr.y - scroll_y;
            painter.rect(
                Rect::new(rr.x, y, rr.width.max(1.0), rr.height.max(1.0)),
                rect_style(colors.ghost_hover, 0.0, 0.0, colors.ghost_hover),
            );
        }
        for (cell, cell_layout) in data_row.cells.iter().zip(row_layout.children.iter()) {
            paint_label_like(
                painter,
                cell,
                cell_layout,
                snapshot,
                theme,
                scale,
                scroll_y,
                clip,
                fonts,
                atlas,
            );
        }
        row_i += 1;
    }
}

/// DataGrid rendering sub-function.
#[allow(clippy::too_many_arguments)]
fn render_datagrid_content(
    painter: &mut Painter<'_>,
    g: &DataGrid<GalleryMessage>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    theme: &Theme,
    scale: f32,
    scroll_y: f32,
    clip: [f32; 4],
    fonts: &mut FontSystem,
    atlas: &mut GlyphAtlas,
) {
    let mut row_i = 0usize;
    if !g.columns.is_empty() {
        if let Some(header_row) = layout.children.get(row_i) {
            for (col, cell_layout) in g.columns.iter().zip(header_row.children.iter()) {
                paint_label_like(
                    painter,
                    &col.header,
                    cell_layout,
                    snapshot,
                    theme,
                    scale,
                    scroll_y,
                    clip,
                    fonts,
                    atlas,
                );
            }
        }
        row_i += 1;
    }
    for data_row in &g.rows {
        let Some(row_layout) = layout.children.get(row_i) else {
            break;
        };
        for (cell, cell_layout) in data_row.cells.iter().zip(row_layout.children.iter()) {
            paint_label_like(
                painter,
                cell,
                cell_layout,
                snapshot,
                theme,
                scale,
                scroll_y,
                clip,
                fonts,
                atlas,
            );
        }
        row_i += 1;
    }
}

/// VirtualList rendering sub-function.
#[allow(clippy::too_many_arguments)]
fn render_vlist_content(
    painter: &mut Painter<'_>,
    v: &VirtualList<GalleryMessage>,
    layout: &LayoutNode,
    snapshot: &LayoutSnapshot,
    theme: &Theme,
    scale: f32,
    scroll_y: f32,
    clip: [f32; 4],
    fonts: &mut FontSystem,
    atlas: &mut GlyphAtlas,
) {
    let colors = theme.colors;
    if let Some(rect) = snapshot.get(layout.id) {
        let (first, last) = v.visible_range();
        let item_h = v.item_height.unwrap_or(32.0).max(1.0);
        let list_clip = [
            rect.x.max(clip[0]),
            (rect.y - scroll_y).max(clip[1]),
            rect.width.min(clip[2]),
            rect.height.min(clip[3]),
        ];
        for i in first..last {
            let Some(child) = v.children.get(i) else {
                break;
            };
            let y = rect.y + (i as f32 * item_h) - v.scroll_offset - scroll_y;
            if let WidgetNode::Label(l) = child {
                add_text(
                    fonts,
                    atlas,
                    painter,
                    &l.text,
                    (
                        [rect.x + 4.0, y + 2.0],
                        l.font_size.unwrap_or(theme.typography.body),
                    ),
                    colors.foreground,
                    scale,
                    Some(list_clip),
                    theme.typography.line_height,
                );
            }
        }
    }
}

/// Return a static key for shared hit-test lookups.
pub fn tree_key_static(key: &str) -> Option<&'static str> {
    const ALL: &[&str] = &[
        "docs",
        "docs_readme",
        "docs_guide",
        "docs_zh",
        "docs_zh_ime",
        "docs_zh_a11y",
        "images",
        "img_logo",
        "img_banner",
        "code",
        "code_src",
        "code_main",
        "code_lib",
        "code_toml",
    ];
    ALL.iter().copied().find(|&k| k == key)
}
