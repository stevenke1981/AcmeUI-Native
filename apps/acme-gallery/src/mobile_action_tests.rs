use super::*;
fn frame(g: &mut Gallery) {
    g.frame(FrameContext {
        window: WindowId(1),
        logical_width: 1100.0,
        logical_height: 1100.0,
        scale_factor: 1.0,
    });
}
#[test]
fn pointer_actions_dispatch_and_disabled_rows_have_no_hit() {
    let mut g = Gallery::new();
    frame(&mut g);
    assert_eq!(
        g.button_info
            .iter()
            .filter(|h| matches!(h.message, GalleryMessage::MobileActionPress(_)))
            .count(),
        2
    );
    for destructive in [false, true] {
        let message = GalleryMessage::MobileActionPress(destructive);
        let r = g
            .button_info
            .iter()
            .find(|h| h.message == message)
            .unwrap()
            .rect;
        g.scroll = (r[1] - 100.0).clamp(0.0, g.max_scroll);
        frame(&mut g);
        let r = g
            .button_info
            .iter()
            .find(|h| h.message == message)
            .unwrap()
            .rect;
        let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0 - g.scroll);
        g.event(PlatformEvent::PointerMoved {
            window: WindowId(1),
            x,
            y,
        });
        for pressed in [true, false] {
            g.event(PlatformEvent::PointerButton {
                window: WindowId(1),
                pressed,
                x,
                y,
                button: 0,
                pointer: 0,
                shift: false,
                ctrl: false,
                alt: false,
            });
        }
        assert_eq!(
            g.action_status,
            if destructive {
                "delete requested"
            } else {
                "share requested"
            }
        );
    }
    let widget = g.action_examples();
    let layout = widget.to_layout_with_context(
        NodeId::new(1),
        &WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 20.0,
            label_font_size: 13.0,
            control_height: 36.0,
            scale_factor: 1.0,
        },
    );
    let snapshot = g.layout.compute(&layout, (600.0, 1000.0)).unwrap();
    let r = snapshot.get(layout.children[2].id).unwrap();
    let mut hits = Vec::new();
    collect_hit_regions(&widget, &layout, &snapshot, true, &mut hits);
    assert!(hits.iter().all(|h| h.rect[1] != r.y));
    let WidgetNode::Row(disabled) = &widget.children()[2] else {
        panic!("Row")
    };
    assert!(disabled.message.is_none());
}
#[test]
fn action_paint_indices_semantic_label_colours_and_clips_follow_live_theme() {
    use acmeui_widgets::style::ColorToken;
    let mut g = Gallery::new();
    for pack in ["default", "apple"] {
        g.theme_pack = pack.into();
        for dark in [false, true] {
            g.dark = dark;
            let theme = g.current_theme();
            for scale in [1.0, 1.25, 2.0] {
                let widget = column()
                    .width(320.0)
                    .child(g.action_examples())
                    .child(button("after", "After").on_click(GalleryMessage::DpiInfo))
                    .build();
                let context = WidgetLayoutContext {
                    body_font_size: theme.typography.body,
                    body_line_height: theme.typography.body * theme.typography.line_height,
                    label_font_size: theme.typography.label,
                    control_height: 36.0,
                    scale_factor: scale,
                };
                let layout = widget.to_layout_with_context(NodeId::new(1), &context);
                let snapshot = g
                    .layout
                    .compute_with_text(&layout, (320.0, 2000.0), &mut g.fonts, scale)
                    .unwrap();
                let mut hits = Vec::new();
                collect_hit_regions(&widget, &layout, &snapshot, true, &mut hits);
                assert_eq!(hits.len(), 3);
                let mut f = Frame::default();
                let mut index = 0;
                let clip = [0.0, 40.0, 320.0, 900.0];
                render_content(
                    &mut f,
                    &widget,
                    &layout,
                    &snapshot,
                    &theme,
                    scale,
                    5.0,
                    clip,
                    &mut index,
                    Some(2),
                    Some(1),
                    &mut g.fonts,
                    &mut g.atlas,
                );
                assert_eq!(index, 3);
                assert!(f.clipped_quads.iter().all(|q| q.clip == clip));
                assert_eq!(
                    f.clipped_quads[2].quad.color,
                    rgba(ColorToken::DisabledBg.resolve(&theme))
                );
                // Text order: share, delete, disabled labels. ROADMAP 131:
                // icons are vector canvases, not text runs.
                assert_eq!(f.text[0].color, rgba(theme.colors.foreground));
                assert_eq!(f.text[1].color, rgba(theme.colors.danger));
                assert_eq!(f.text[2].color, rgba(theme.colors.disabled_foreground));
                assert!(f.text.iter().all(|t| fab_tests::clip_within(t.clip, clip)));

                let mut painter = Painter::new();
                let mut painter_index = 0;
                render_content_painter(
                    &mut painter,
                    &widget,
                    &layout,
                    &snapshot,
                    &theme,
                    scale,
                    5.0,
                    clip,
                    &mut painter_index,
                    Some(2),
                    Some(1),
                    &mut g.fonts,
                    &mut g.atlas,
                );
                assert_eq!(painter_index, 3);
                let scene = painter.finish_checked().unwrap();
                let disabled_text = scene
                    .commands()
                    .iter()
                    .filter_map(|command| match command {
                        acmeui_core::DrawCommand::Text(text) => Some(text),
                        _ => None,
                    })
                    .nth(2)
                    .expect("disabled action label must be painted");
                // The destructive action's vector icon is drawn in danger.
                let danger = acmeui_widgets::painter_bridge::theme_color(theme.colors.danger);
                assert!(
                    scene.commands().iter().any(|command| matches!(command,
                        acmeui_core::DrawCommand::Mesh { color, .. } if *color == danger)),
                    "the delete icon is drawn"
                );
                assert_eq!(
                    disabled_text.color,
                    theme_color(theme.colors.disabled_foreground)
                );
            }
        }
    }
}

/// Click the centre of the control sending `message`, after scrolling to it.
fn click_control(g: &mut Gallery, message: GalleryMessage) {
    let rect = |g: &Gallery| {
        g.button_info
            .iter()
            .find(|h| h.message == message)
            .expect("the control has a hit region")
            .rect
    };
    g.scroll = (rect(g)[1] - 200.0).clamp(0.0, g.max_scroll);
    frame(g);
    let r = rect(g);
    let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0 - g.scroll);
    g.event(PlatformEvent::PointerMoved {
        window: WindowId(1),
        x,
        y,
    });
    for pressed in [true, false] {
        g.event(PlatformEvent::PointerButton {
            window: WindowId(1),
            pressed,
            x,
            y,
            button: 0,
            pointer: 0,
            shift: false,
            ctrl: false,
            alt: false,
        });
    }
}

fn texts(widget: &WidgetNode<GalleryMessage>, out: &mut Vec<String>) {
    if let WidgetNode::Label(label) = widget {
        out.push(label.text.clone());
    }
    widget.children().iter().for_each(|child| texts(child, out));
}

#[test]
fn action_sheet_picks_reach_the_gallery_and_the_disabled_action_has_no_hit() {
    let mut g = Gallery::new();
    frame(&mut g);
    let picks: Vec<_> = g
        .button_info
        .iter()
        .filter_map(|h| match h.message {
            GalleryMessage::ActionSheetPick(index) => Some(index),
            _ => None,
        })
        .collect();
    assert_eq!(picks, vec![0, 2], "Archive is disabled");

    for (index, name) in [(2, "Delete · 刪除"), (0, "Share · 分享")] {
        click_control(&mut g, GalleryMessage::ActionSheetPick(index));
        assert_eq!(g.action_sheet_pick, Some(index));
        let mut shown = Vec::new();
        texts(&g.action_sheet_examples(), &mut shown);
        assert!(shown.contains(&format!("Sheet: {name}")), "{shown:?}");
    }
}

#[test]
fn action_sheet_cancel_reaches_the_gallery() {
    let mut g = Gallery::new();
    frame(&mut g);
    click_control(&mut g, GalleryMessage::ActionSheetPick(0));
    click_control(&mut g, GalleryMessage::ActionSheetCancel);
    assert_eq!(g.action_sheet_pick, None);
    let mut shown = Vec::new();
    texts(&g.action_sheet_examples(), &mut shown);
    assert!(shown.contains(&"Sheet: cancelled".to_string()), "{shown:?}");
}

#[test]
fn the_catalog_carousel_and_zoom_view_buttons_change_their_state() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    click_control(&mut g, GalleryMessage::CarouselNext);
    assert_eq!(g.carousel_slide, 1);
    click_control(&mut g, GalleryMessage::CarouselNext);
    assert_eq!(g.carousel_slide, 0, "wraps to the first slide");
    click_control(&mut g, GalleryMessage::CarouselPrev);
    assert_eq!(g.carousel_slide, 1, "wraps back to the last slide");
    click_control(&mut g, GalleryMessage::ZoomIn);
    assert_eq!(g.zoom_level, 1.5);
    click_control(&mut g, GalleryMessage::ZoomOut);
    click_control(&mut g, GalleryMessage::ZoomOut);
    assert_eq!(g.zoom_level, 1.0);
}

#[test]
fn the_image_gallery_demo_wraps_five_thumbnails_into_rows_of_two() {
    let WidgetNode::Column(gallery) = action_examples::image_gallery_example() else {
        panic!("expected the gallery column");
    };
    let WidgetNode::Column(grid) = &gallery.children[1] else {
        panic!("expected the grid column");
    };
    let rows: Vec<usize> = grid
        .children
        .iter()
        .map(|row| row.children().len())
        .collect();
    assert_eq!(rows, vec![2, 2, 1]);
}
