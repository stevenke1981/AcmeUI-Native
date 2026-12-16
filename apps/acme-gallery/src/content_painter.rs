//! Painter-path rendering of Gallery page content.
//!
//! [`render_content_painter`] walks the widget and layout trees together and
//! paints each node. Every widget kind has its own function here; the shared
//! per-walk state travels in [`ContentPaint`].

use super::*;

/// State shared by one content walk.
struct ContentPaint<'a> {
    snapshot: &'a acmeui_layout::LayoutSnapshot,
    theme: &'a Theme,
    scale: f32,
    scroll_y: f32,
    clip: [f32; 4],
    /// Index of the next hit region; advanced in hit-region order.
    btn_idx: &'a mut usize,
    hovered: Option<usize>,
    pressed: Option<usize>,
    fonts: &'a mut FontSystem,
    atlas: &'a mut GlyphAtlas,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_content_painter(
    painter: &mut Painter<'_>,
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
    snapshot: &acmeui_layout::LayoutSnapshot,
    theme: &Theme,
    scale: f32,
    scroll_y: f32,
    clip: [f32; 4],
    btn_idx: &mut usize,
    hovered: Option<usize>,
    pressed: Option<usize>,
    fonts: &mut FontSystem,
    atlas: &mut GlyphAtlas,
) {
    let mut cx = ContentPaint {
        snapshot,
        theme,
        scale,
        scroll_y,
        clip,
        btn_idx,
        hovered,
        pressed,
        fonts,
        atlas,
    };
    paint_content(painter, &mut cx, widget, layout);
}

fn paint_content(
    painter: &mut Painter<'_>,
    cx: &mut ContentPaint<'_>,
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
) {
    paint_row_background(painter, cx, widget, layout);
    match widget {
        WidgetNode::Label(l) => paint_label(painter, cx, l, layout),
        WidgetNode::Button(btn) => paint_button(painter, cx, btn, layout),
        WidgetNode::Separator(_) => paint_separator(painter, cx, layout),
        WidgetNode::Card(c) => {
            paint_card_surface(painter, cx, c, layout);
            paint_children(painter, cx, widget, layout);
        }
        // ROADMAP 193: an open inline dialog draws its panel, as the SDK
        // painter's does; it painted only its content, so a fixed-size
        // dialog showed as a gap. ROADMAP 227: a modal one draws it too. It
        // was left to the overlay pass, which runs only for a dismissible
        // modal, so the Overlay page's modal had no panel; that pass still
        // paints its scrim and the panel again on top.
        WidgetNode::Dialog(d) if d.open => {
            paint_dialog_panel(painter, cx, layout);
            paint_children(painter, cx, widget, layout);
        }
        // ROADMAP 201: a scroll view clips its children to its viewport, as
        // the SDK painter's does; they painted past it, over what follows.
        WidgetNode::ScrollView(_) => {
            let Some(rect) = cx.snapshot.get(layout.id).copied() else {
                return paint_children(painter, cx, widget, layout);
            };
            // The painter intersects nested clips, so the children's own
            // clips stay inside the viewport.
            painter.with_clip(
                Rect::new(rect.x, rect.y - cx.scroll_y, rect.width, rect.height),
                |painter| paint_children(painter, cx, widget, layout),
            );
        }
        // ROADMAP 204: a table paints its headers and each row's cells on
        // their column layouts. Its flat cell list did not line up with the
        // header and row layouts, so the cells stacked down the left edge.
        WidgetNode::Table(t) => paint_grid(
            painter,
            cx,
            layout,
            t.columns.iter().map(|c| &c.header),
            t.rows.iter().map(|r| r.cells.as_slice()),
        ),
        WidgetNode::DataGrid(g) => paint_grid(
            painter,
            cx,
            layout,
            g.columns.iter().map(|c| &c.header),
            g.rows.iter().map(|r| r.cells.as_slice()),
        ),
        // ROADMAP 205: each visible tree node's content paints in its row.
        WidgetNode::Tree(t) => {
            for (node, row) in t.visible_nodes().iter().zip(&layout.children) {
                if let Some(content) = row.children.first() {
                    paint_content(painter, cx, &node.content, content);
                }
            }
        }
        WidgetNode::Canvas(c) => paint_canvas(painter, cx, c, layout),
        WidgetNode::TextInput(ti) => paint_text_input(painter, cx, ti, layout),
        WidgetNode::Tooltip(t) => paint_content(painter, cx, &t.child, layout),
        WidgetNode::Popover(p) => paint_content(painter, cx, &p.children[0], layout),
        _ => paint_children(painter, cx, widget, layout),
    }
}

fn paint_children(
    painter: &mut Painter<'_>,
    cx: &mut ContentPaint<'_>,
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
) {
    let wc = widget.children();
    for (w, l) in wc.iter().zip(layout.children.iter()) {
        paint_content(painter, cx, w, l);
    }
}

/// Paint a table's or data grid's header cells, when it has a header row,
/// then each row's cells, on the header and row layouts (ROADMAP 204).
fn paint_grid<'w>(
    painter: &mut Painter<'_>,
    cx: &mut ContentPaint<'_>,
    layout: &LayoutNode,
    headers: impl ExactSizeIterator<Item = &'w WidgetNode<GalleryMessage>>,
    rows: impl ExactSizeIterator<Item = &'w [WidgetNode<GalleryMessage>]>,
) {
    let header_rows = layout.children.len().saturating_sub(rows.len());
    if header_rows > 0 && headers.len() > 0 {
        for (header, cell) in headers.zip(&layout.children[0].children) {
            paint_content(painter, cx, header, cell);
        }
    }
    for (cells, row) in rows.zip(layout.children.iter().skip(header_rows)) {
        for (widget, cell) in cells.iter().zip(&row.children) {
            paint_content(painter, cx, widget, cell);
        }
    }
}

/// Collapsible rows take a hit index; styled rows and stacks paint their fill.
fn paint_row_background(
    painter: &mut Painter<'_>,
    cx: &mut ContentPaint<'_>,
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
) {
    let (snapshot, theme, scroll_y) = (cx.snapshot, cx.theme, cx.scroll_y);
    let (hovered, pressed) = (cx.hovered, cx.pressed);
    let btn_idx = &mut *cx.btn_idx;
    let colors = theme.colors;
    let row_index = collapsible::row_action(widget).and_then(|_| {
        snapshot.get(layout.id).map(|_| {
            let index = *btn_idx;
            *btn_idx += 1;
            index
        })
    });
    // Styled rows and stacks include switch tracks, card media and avatars.
    if let WidgetNode::Row(container) | WidgetNode::Stack(container) = widget {
        if let (Some(background), Some(rect)) =
            (container.style.background, snapshot.get(layout.id))
        {
            let fill = match row_index {
                Some(index) if pressed == Some(index) => {
                    if background == acmeui_widgets::style::ColorToken::DangerSoft {
                        colors.danger_soft
                    } else {
                        colors.ghost_pressed
                    }
                }
                Some(index) if hovered == Some(index) => {
                    if background == acmeui_widgets::style::ColorToken::DangerSoft {
                        colors.danger_soft
                    } else {
                        colors.ghost_hover
                    }
                }
                _ => background.resolve(theme),
            };
            painter.rect(
                Rect::new(rect.x, rect.y - scroll_y, rect.width, rect.height),
                RectStyle::solid(theme_color(fill))
                    .radius(container.style.border_radius.unwrap_or(0.0)),
            );
        }
    }
}

fn paint_label(
    painter: &mut Painter<'_>,
    cx: &mut ContentPaint<'_>,
    l: &acmeui_widgets::Label,
    layout: &LayoutNode,
) {
    let (snapshot, theme, scale, scroll_y, clip) =
        (cx.snapshot, cx.theme, cx.scale, cx.scroll_y, cx.clip);
    let (fonts, atlas) = (&mut *cx.fonts, &mut *cx.atlas);
    if l.font_size.is_some_and(|fs| fs <= 0.0) {
        return;
    }
    if let Some(rect) = snapshot.get(layout.id) {
        let fs = l
            .style
            .font_size
            .or(l.font_size)
            .unwrap_or(theme.typography.body);
        let y_text = rect.y - scroll_y;
        let text_color = l.text_color_in(theme);

        let mut display_text = l.text.as_str();
        let wrap = match l.wrap {
            acmeui_widgets::LabelWrap::None => acmeui_text::TextWrap::None,
            acmeui_widgets::LabelWrap::Word => acmeui_text::TextWrap::WordOrGlyph,
            acmeui_widgets::LabelWrap::Character => acmeui_text::TextWrap::Glyph,
        };
        let wrapped = l.wrap != acmeui_widgets::LabelWrap::None;
        let alignment = layout.style.text_align.or(l.style.text_align);
        let truncated = l.style.truncate == Some(true) && !wrapped;
        let mut text_x = rect.x;
        // Color swatch label: "\x01{color_name}|{display_text}"
        if let Some((color_name, display)) = l
            .text
            .strip_prefix('\x01')
            .and_then(|rest| rest.split_once('|'))
        {
            if let Some(swatch_color) = resolve_swatch_color(theme, color_name) {
                let swatch_size = fs * 0.85;
                let swatch_x = rect.x + 4.0;
                let swatch_y = y_text + (fs * 1.5 - swatch_size).max(0.0) / 2.0;
                painter.rect(
                    Rect::new(swatch_x, swatch_y, swatch_size, swatch_size),
                    RectStyle::solid(theme_color(swatch_color))
                        .radius(theme.radii.sm.min(swatch_size / 2.0)),
                );
                display_text = display;
                text_x = swatch_x + swatch_size + 8.0;
            }
        }
        let style = TextStyle {
            font_size: fs,
            line_height: l
                .style
                .line_height
                .or(l.line_height)
                .unwrap_or(fs * theme.typography.line_height),
            ..TextStyle::default()
        };
        let available = (rect.width - (text_x - rect.x)).max(0.0);
        let shaped = if truncated {
            fonts.shape_with_ellipsis(display_text, &style, available, scale)
        } else {
            fonts.shape(
                display_text,
                &style,
                TextConstraints {
                    max_width: wrapped.then_some(available),
                    wrap,
                },
                scale,
            )
        };
        text_x += acmeui_widgets::label_align_offset(
            alignment.unwrap_or_default(),
            available,
            shaped.width,
        );
        // ROADMAP 130: underline and strikethrough, one line per visual
        // line, in the text colour.
        let lines: Vec<[f32; 4]> = shaped
            .line_extents()
            .into_iter()
            .filter_map(|(start, end, baseline)| {
                l.decoration
                    .line_rect(text_x + start, text_x + end, y_text + baseline, fs)
            })
            .collect();
        let paint_lines = |painter: &mut Painter<'_>| {
            for [x, y, w, h] in &lines {
                painter.rect(
                    Rect::new(*x, *y, *w, *h),
                    RectStyle::solid(theme_color(text_color)),
                );
            }
        };
        let prepared = fonts.prepare(&shaped, atlas);
        let primitive = text_primitive_from_prepared(
            [text_x, y_text + shaped.baseline],
            theme_color(text_color),
            prepared,
        );
        if alignment.is_some() || truncated {
            let [x, y, w, h] = intersect_clip([rect.x, y_text, rect.width, rect.height], clip);
            painter.with_clip(Rect::new(x, y, w, h), |painter| {
                paint_lines(painter);
                painter.text_primitive(primitive);
            });
        } else {
            paint_lines(painter);
            painter.text_primitive(primitive);
        }
    }
}

fn paint_button(
    painter: &mut Painter<'_>,
    cx: &mut ContentPaint<'_>,
    btn: &acmeui_widgets::Button<GalleryMessage>,
    layout: &LayoutNode,
) {
    let (snapshot, theme, scale, scroll_y, clip) =
        (cx.snapshot, cx.theme, cx.scale, cx.scroll_y, cx.clip);
    let (hovered, pressed) = (cx.hovered, cx.pressed);
    let btn_idx = &mut *cx.btn_idx;
    let (fonts, atlas) = (&mut *cx.fonts, &mut *cx.atlas);
    if let Some(rect) = snapshot.get(layout.id) {
        let y = rect.y - scroll_y;
        let st = button_state_for_render(btn, btn_idx, hovered, pressed);
        let resolved = btn.resolve_style(theme, st);
        painter.rect(
            Rect::new(rect.x, y, rect.width, rect.height),
            RectStyle::solid(theme_color(resolved.background))
                .radius(btn.style.border_radius.unwrap_or(theme.radii.md))
                .border(btn.resolved_border_width(), theme_color(resolved.border)),
        );
        let shaped = fonts.shape(
            &btn.label,
            &TextStyle {
                font_size: theme.typography.label,
                line_height: theme.typography.label * theme.typography.line_height,
                ..TextStyle::default()
            },
            TextConstraints {
                max_width: None,
                wrap: acmeui_text::TextWrap::None,
            },
            scale,
        );
        let prepared = fonts.prepare(&shaped, atlas);
        let btn_clip = intersect_clip([rect.x, y, rect.width, rect.height], clip);
        // ROADMAP 131: the icons and the label are placed as one group.
        let content = btn.content_layout(
            [rect.x, y, rect.width, rect.height],
            shaped.width,
            theme.typography.label,
        );
        let origin = [
            content.label_x,
            y + (rect.height - shaped.height).max(0.0) / 2.0 + shaped.baseline,
        ];
        let icons = [
            btn.leading_icon.zip(content.leading),
            btn.trailing_icon.zip(content.trailing),
        ];
        painter.with_clip(
            Rect::new(btn_clip[0], btn_clip[1], btn_clip[2], btn_clip[3]),
            |painter| {
                for (icon, [x, y, w, h]) in icons.into_iter().flatten() {
                    acmeui_widgets::paint_icon(
                        painter,
                        icon,
                        Rect::new(x, y, w, h),
                        theme_color(resolved.foreground),
                    );
                }
                painter.text_primitive(text_primitive_from_prepared(
                    origin,
                    theme_color(resolved.foreground),
                    prepared,
                ));
            },
        );
    }
}

fn paint_separator(painter: &mut Painter<'_>, cx: &mut ContentPaint<'_>, layout: &LayoutNode) {
    let (snapshot, scroll_y, colors) = (cx.snapshot, cx.scroll_y, cx.theme.colors);
    if let Some(rect) = snapshot.get(layout.id) {
        let y = rect.y - scroll_y;
        painter.fill_rect(
            Rect::new(rect.x, y, rect.width, 1.0),
            theme_color(colors.border),
        );
    }
}

fn paint_card_surface(
    painter: &mut Painter<'_>,
    cx: &mut ContentPaint<'_>,
    c: &acmeui_widgets::Card<GalleryMessage>,
    layout: &LayoutNode,
) {
    let (snapshot, theme, scroll_y) = (cx.snapshot, cx.theme, cx.scroll_y);
    let colors = theme.colors;
    if let Some(rect) = snapshot.get(layout.id) {
        let y = rect.y - scroll_y;
        // A theme token (`Styled::bg`) follows the active theme, then a fixed colour.
        let (bg, border) = if let Some(custom_bg) = c
            .style
            .background
            .map(|token| token.resolve(theme))
            .or(c.background_color)
        {
            (custom_bg, colors.border)
        } else {
            match c.variant {
                CardVariant::Elevated => (colors.surface, colors.border),
                // ROADMAP 214: as the SDK painter (it was `background`).
                CardVariant::Outlined => (colors.surface, colors.border),
                CardVariant::Interactive => (colors.surface, colors.ring),
                // ROADMAP 193: Muted fills with the muted token, as the SDK
                // painter's does; it was the plain surface.
                CardVariant::Muted => (colors.muted, colors.border),
                _ => (colors.surface, colors.border),
            }
        };
        // ROADMAP 214: the SDK painter's default, `radii.md` (it was `sm`).
        let radius = c.border_radius.unwrap_or(theme.radii.md);
        if c.variant == CardVariant::Elevated {
            paint_card_shadow_painter(
                painter,
                [rect.x, y, rect.width, rect.height],
                radius,
                theme.shadows.sm,
            );
        }
        painter.rect(
            Rect::new(rect.x, y, rect.width, rect.height),
            RectStyle::solid(theme_color(bg)).radius(radius).border(
                c.style
                    .border_width
                    .unwrap_or(card_default_border_width(c.variant)),
                theme_color(border),
            ),
        );
    }
}

/// An open inline dialog's panel (ROADMAP 193): the overlay surface, the
/// large radius and a 1 px border, as the SDK painter draws it.
fn paint_dialog_panel(painter: &mut Painter<'_>, cx: &mut ContentPaint<'_>, layout: &LayoutNode) {
    let (snapshot, theme, scroll_y) = (cx.snapshot, cx.theme, cx.scroll_y);
    if let Some(rect) = snapshot.get(layout.id)
        && rect.width > 0.0
        && rect.height > 0.0
    {
        painter.rect(
            Rect::new(rect.x, rect.y - scroll_y, rect.width, rect.height),
            RectStyle::solid(theme_color(theme.colors.surface_overlay))
                .radius(theme.radii.lg)
                .border(1.0, theme_color(theme.colors.border)),
        );
    }
}

fn paint_canvas(
    painter: &mut Painter<'_>,
    cx: &mut ContentPaint<'_>,
    c: &acmeui_widgets::Canvas<GalleryMessage>,
    layout: &LayoutNode,
) {
    let (snapshot, theme, scroll_y, clip) = (cx.snapshot, cx.theme, cx.scroll_y, cx.clip);
    let btn_idx = &mut *cx.btn_idx;
    if let Some(rect) = snapshot.get(layout.id)
        && rect.width > 0.0
        && rect.height > 0.0
    {
        if c.activate().is_some() {
            *btn_idx += 1;
        }
        let canvas_rect = Rect::new(rect.x, rect.y - scroll_y, rect.width, rect.height);
        let clip_rect = Rect::new(clip[0], clip[1], clip[2], clip[3]);
        // Keep Painter's active clip stack synchronized while preserving outer PushClip retention.
        painter.with_clip(clip_rect, |painter| {
            paint_canvas_with_theme(c, canvas_rect, theme, painter);
        });
    }
}

fn paint_text_input(
    painter: &mut Painter<'_>,
    cx: &mut ContentPaint<'_>,
    ti: &acmeui_widgets::TextInput<GalleryMessage>,
    layout: &LayoutNode,
) {
    let (snapshot, theme, scale, scroll_y, clip) =
        (cx.snapshot, cx.theme, cx.scale, cx.scroll_y, cx.clip);
    let (fonts, atlas) = (&mut *cx.fonts, &mut *cx.atlas);
    let colors = theme.colors;
    if ti.key.as_str() == "gallery_search__input" {
        return;
    }
    if let Some(rect) = snapshot.get(layout.id) {
        let y = rect.y - scroll_y;
        painter.rect(
            Rect::new(rect.x, y, rect.width, rect.height),
            RectStyle::solid(theme_color(colors.surface))
                .radius(theme.radii.md)
                .border(1.0, theme_color(colors.input)),
        );
        let (text, color) = if ti.value.is_empty() {
            (
                ti.placeholder.as_deref().unwrap_or(""),
                colors.muted_foreground,
            )
        } else {
            (ti.value.as_str(), colors.foreground)
        };
        if !text.is_empty() {
            let fs = theme.typography.body;
            let shaped = fonts.shape(
                text,
                &TextStyle {
                    font_size: fs,
                    line_height: fs * theme.typography.line_height,
                    ..TextStyle::default()
                },
                TextConstraints::default(),
                scale,
            );
            let prepared = fonts.prepare(&shaped, atlas);
            let text_clip = intersect_clip([rect.x, y, rect.width, rect.height], clip);
            let origin = [
                rect.x + theme.spacing.px2,
                y + (rect.height - shaped.height).max(0.0) / 2.0 + shaped.baseline,
            ];
            painter.with_clip(
                Rect::new(text_clip[0], text_clip[1], text_clip[2], text_clip[3]),
                |painter| {
                    painter.text_primitive(text_primitive_from_prepared(
                        origin,
                        theme_color(color),
                        prepared,
                    ));
                },
            );
        }
    }
}
