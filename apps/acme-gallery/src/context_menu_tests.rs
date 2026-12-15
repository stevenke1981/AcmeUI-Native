use super::*;

fn menu_key(
    g: &mut Gallery,
    key: acmeui_platform::PlatformKey,
    repeat: bool,
    modifiers: [bool; 3],
) -> bool {
    let [ctrl, alt, meta] = modifiers;
    g.event(PlatformEvent::Key {
        window: WindowId(1),
        key,
        pressed: true,
        shift: false,
        ctrl,
        alt,
        meta,
        repeat,
        text: None,
        character: None,
    })
}

#[test]
fn menu_keyboard_host_routes_nested_keys_and_guards_activation() {
    use acmeui_platform::PlatformKey::*;
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    click(&mut g, GalleryMessage::ContextMenuShow);
    let plain = [false; 3];
    for key in [End, ArrowRight, Escape] {
        menu_key(&mut g, key, false, plain);
    }
    assert!(
        g.context_menu_open,
        "first Escape must leave the child panel only"
    );
    menu_key(&mut g, ArrowRight, false, plain);
    for modifiers in [
        [true, false, false],
        [false, true, false],
        [false, false, true],
    ] {
        menu_key(&mut g, Enter, false, modifiers);
    }
    menu_key(&mut g, Space, true, plain);
    g.event(PlatformEvent::ImePreedit {
        window: WindowId(1),
        text: "注音".into(),
        cursor: acmeui_core::PreeditCursor::Hidden,
    });
    menu_key(&mut g, Escape, false, plain);
    menu_key(&mut g, Enter, false, plain);
    g.event(PlatformEvent::ImeDisabled(WindowId(1)));
    assert!(g.context_menu_open);
    assert_eq!(g.context_menu_copies, 0);
    menu_key(&mut g, Space, false, plain);
    assert_eq!(g.context_menu_copies, 1);
    assert!(!g.context_menu_open);
    frame(&mut g);
    assert!(menu_key(&mut g, Function(7), false, plain));
    for key in [End, Home, ArrowDown, Enter] {
        menu_key(&mut g, key, false, plain);
    }
    assert_eq!(g.dropdown_status, "Export Scene");
    assert!(!g.dropdown_open);
    assert!(menu_key(&mut g, Function(7), false, plain));
    for key in [End, ArrowRight, ArrowLeft, ArrowRight, Space] {
        menu_key(&mut g, key, false, plain);
    }
    assert_eq!(g.dropdown_status, "Duplicate");
    assert!(menu_key(&mut g, Function(6), false, plain));
    menu_key(&mut g, ArrowLeft, false, plain);
    assert!(!g.context_menu_open);
}

fn frame(g: &mut Gallery) {
    g.frame(FrameContext {
        window: WindowId(1),
        logical_width: 1100.0,
        logical_height: 1400.0,
        scale_factor: 1.0,
    });
}

#[test]
fn menu_keyboard_child_ring_matches_visible_click_target_in_both_skins() {
    use acmeui_platform::PlatformKey::*;
    for (shortcut, message) in [
        (6, GalleryMessage::ContextMenuCopyPath),
        (7, GalleryMessage::DropdownSelect(3)),
    ] {
        for dark in [false, true] {
            let mut g = Gallery::new();
            g.dark = dark;
            g.selected_category = 4;
            let context = || FrameContext {
                window: WindowId(1),
                logical_width: 920.,
                logical_height: 540.,
                scale_factor: 1.,
            };
            g.frame(context());
            for key in [Function(shortcut), End, ArrowRight] {
                assert!(menu_key(&mut g, key, false, [false; 3]));
            }
            let scene = g.frame(context());
            let [x, y, w, h] = g
                .button_info
                .iter()
                .find(|h| h.message == message)
                .unwrap()
                .rect;
            let y = y - g.scroll;
            assert!(
                w >= 120. && y >= TOOLBAR_HEIGHT && y + h <= 540.,
                "clipped child {x} {y} {w} {h}"
            );
            let ring = theme_color(g.current_theme().colors.ring);
            let rect = Rect::new(x, y, w, h);
            assert!(
                scene
                    .commands()
                    .iter()
                    .any(|c| matches!(c, DrawCommand::Quad(q)
                if q.rect == rect && q.border_width == 2. && q.border_color == ring))
            );
            click(&mut g, message);
            assert!(!g.context_menu_open && !g.dropdown_open);
            if shortcut == 6 {
                assert_eq!(g.context_menu_copies, 1);
            } else {
                assert_eq!(g.dropdown_status, "Duplicate");
            }
        }
    }
}

fn click(g: &mut Gallery, message: GalleryMessage) {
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
        assert!(g.event(PlatformEvent::PointerButton {
            window: WindowId(1),
            pressed,
            x,
            y,
            button: 0,
            pointer: 0,
            shift: false,
            ctrl: false,
            alt: false
        }));
    }
    frame(g);
}

#[test]
fn context_menu_item_dispatches_once_and_host_can_restore_it() {
    let mut g = Gallery::new();
    g.selected_category = 4; // Overlay category
    frame(&mut g);
    click(&mut g, GalleryMessage::ContextMenuShow);
    assert!(g.context_menu_open);
    assert_eq!(g.context_menu_cuts, 0);
    assert_eq!(g.context_menu_copies, 0);
    click(&mut g, GalleryMessage::ContextMenuCut);
    assert!(!g.context_menu_open);
    assert_eq!(g.context_menu_cuts, 1);
    assert_eq!(g.context_menu_copies, 0);
    assert!(
        !g.button_info
            .iter()
            .any(|h| h.message == GalleryMessage::ContextMenuCut
                || h.message == GalleryMessage::ContextMenuCopy)
    );
    click(&mut g, GalleryMessage::ContextMenuShow);
    assert!(g.context_menu_open);
    assert_eq!(g.context_menu_cuts, 1);
    click(&mut g, GalleryMessage::ContextMenuCopy);
    assert!(!g.context_menu_open);
    assert_eq!(g.context_menu_cuts, 1);
    assert_eq!(g.context_menu_copies, 1);

    // Stale click after close should be rejected
    click(&mut g, GalleryMessage::ContextMenuShow);
    let stale = g
        .button_info
        .iter()
        .position(|h| h.message == GalleryMessage::ContextMenuCut)
        .unwrap();
    assert!(g.activate(stale));
    assert!(!g.activate(stale));
    assert_eq!(g.context_menu_cuts, 2);
    assert!(!g.context_menu_open);
}

#[test]
fn right_click_opens_at_pointer_and_outside_or_escape_closes() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    let r = g
        .button_info
        .iter()
        .find(|r| r.message == GalleryMessage::ContextMenuShow)
        .unwrap()
        .rect;
    g.scroll = (r[1] - 180.0).clamp(0.0, g.max_scroll);
    frame(&mut g);
    let x = r[0] + 23.;
    let y = r[1] - g.scroll + 12.;
    let send = |g: &mut Gallery, button, x, y| {
        for pressed in [true, false] {
            g.event(PlatformEvent::PointerButton {
                window: WindowId(1),
                button,
                pressed,
                x,
                y,
                pointer: 0,
                shift: false,
                ctrl: false,
                alt: false,
            });
        }
        frame(g);
    };
    for escape in [false, true] {
        send(&mut g, 1, x, y);
        assert!(g.context_menu_open);
        let (layout, snapshot) = g.last_frame_layout.as_ref().unwrap();
        let description = g.description();
        let (_, panel) = crate::overlay_preview::find_preview_node(
            &description,
            layout,
            "gallery_context_menu_dropdown",
        )
        .unwrap();
        let rect = snapshot.get(panel.id).unwrap();
        assert_eq!((rect.x, rect.y - g.scroll), (x, y));
        if escape {
            g.event(PlatformEvent::Key {
                window: WindowId(1),
                key: acmeui_platform::PlatformKey::Escape,
                pressed: true,
                shift: false,
                ctrl: false,
                alt: false,
                meta: false,
                repeat: false,
                text: None,
                character: None,
            });
            frame(&mut g);
        } else {
            send(&mut g, 0, 5., 5.);
        }
        assert!(!g.context_menu_open);
        assert_eq!((g.context_menu_cuts, g.context_menu_copies), (0, 0));
    }
}

#[test]
fn context_menu_demo_hit_and_paint_slots_match_theme_scale_and_visibility() {
    let mut g = Gallery::new();
    for dark in [false, true] {
        g.dark = dark;
        let theme = g.current_theme();
        for scale in [1.0, 1.25, 2.0] {
            for open in [false, true] {
                g.context_menu_open = open;
                let widget = g.context_menu_examples();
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
                    .compute_with_text(&layout, (600.0, 600.0), &mut g.fonts, scale)
                    .unwrap();
                let mut hits = Vec::new();
                collect_hit_regions(&widget, &layout, &snapshot, true, &mut hits);
                if open {
                    assert_eq!(hits.len(), 4);
                    let hits = &hits[1..]; // anchor is covered while the menu is open
                    let messages: Vec<_> = hits.iter().map(|h| h.message).collect();
                    assert!(messages.contains(&GalleryMessage::ContextMenuCut));
                    assert!(messages.contains(&GalleryMessage::ContextMenuCopy));
                    assert!(messages.contains(&GalleryMessage::ContextMenuMore));
                    for hit in hits {
                        assert!(
                            hit.rect[2] > 0.0 && hit.rect[3] > 0.0,
                            "hit rect must be positive: {:?}",
                            hit.rect
                        );
                    }
                    assert!(
                        !(hits[0].rect[0] < hits[1].rect[0] + hits[1].rect[2]
                            && hits[1].rect[0] < hits[0].rect[0] + hits[0].rect[2]
                            && hits[0].rect[1] < hits[1].rect[1] + hits[1].rect[3]
                            && hits[1].rect[1] < hits[0].rect[1] + hits[0].rect[3]),
                        "Cut and Copy hit rects must not overlap"
                    );
                } else {
                    assert_eq!(hits.len(), 1);
                    assert_eq!(hits[0].message, GalleryMessage::ContextMenuShow);
                }
                let clip = [5.0, 6.0, 580.0, 560.0];
                let mut paint = Frame::default();
                let mut index = 0;
                render_content(
                    &mut paint,
                    &widget,
                    &layout,
                    &snapshot,
                    &theme,
                    scale,
                    4.0,
                    clip,
                    &mut index,
                    None,
                    None,
                    &mut g.fonts,
                    &mut g.atlas,
                );
                assert_eq!(index, hits.len());
                assert!(!paint.clipped_quads.is_empty());
                assert!(paint.clipped_quads.iter().all(|q| q.clip == clip));
                assert!(paint.text.iter().all(|t| t.clip.is_some()));
            }
        }
    }
}

#[test]
fn cascade_gallery_opens_child_activates_once_and_reopens_collapsed() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    click(&mut g, GalleryMessage::ContextMenuShow);
    click(&mut g, GalleryMessage::ContextMenuMore);
    click(&mut g, GalleryMessage::ContextMenuCopyPath);
    assert!(!g.context_menu_open);
    assert_eq!(g.context_menu_copies, 1);
    click(&mut g, GalleryMessage::ContextMenuShow);
    assert!(
        !g.button_info
            .iter()
            .any(|r| r.message == GalleryMessage::ContextMenuCopyPath)
    );
}
