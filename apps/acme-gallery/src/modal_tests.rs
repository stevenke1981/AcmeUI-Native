use super::*;

fn frame(g: &mut Gallery) {
    g.frame(FrameContext {
        window: WindowId(1),
        logical_width: 1100.0,
        logical_height: 1000.0,
        scale_factor: 1.0,
    });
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
fn modal_toggle_routes_outside_click_to_close_only_when_enabled() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    let rect = g
        .button_info
        .iter()
        .find(|h| h.message == GalleryMessage::ModalClose)
        .unwrap()
        .rect;
    g.scroll = (rect[1] - 180.).clamp(0., g.max_scroll);
    frame(&mut g);
    click(&mut g, GalleryMessage::ModalToggleBackdrop);
    assert!(g.modal_visible);
    let press = |g: &mut Gallery, x, y| {
        for pressed in [true, false] {
            g.event(PlatformEvent::PointerButton {
                window: WindowId(1),
                button: 0,
                pressed,
                x,
                y,
                pointer: 0,
                shift: false,
                ctrl: false,
                alt: false,
            });
        }
    };
    let y = rect[1] - g.scroll + 3.;
    press(&mut g, rect[0] - 3., y);
    assert!(g.modal_visible);
    press(&mut g, 8., 8.);
    assert!(!g.modal_visible);
    assert_eq!(g.modal_closes, 1);
    assert_eq!(g.selected_category, 4);
}

#[test]
fn modal_close_dispatches_once_and_host_can_restore_it() {
    let mut g = Gallery::new();
    g.selected_category = 4; // Overlay category
    frame(&mut g);
    assert!(g.modal_visible);
    assert_eq!(g.modal_closes, 0);
    click(&mut g, GalleryMessage::ModalClose);
    assert!(!g.modal_visible);
    assert_eq!(g.modal_closes, 1);
    assert!(
        !g.button_info
            .iter()
            .any(|h| h.message == GalleryMessage::ModalClose)
    );
    click(&mut g, GalleryMessage::ModalShow);
    assert!(g.modal_visible);
    assert_eq!(g.modal_closes, 1);
    // Stale click after close should be rejected
    let stale = g
        .button_info
        .iter()
        .position(|h| h.message == GalleryMessage::ModalClose)
        .unwrap();
    assert!(g.activate(stale));
    assert!(!g.activate(stale));
    assert_eq!(g.modal_closes, 2);
}

#[test]
fn modal_demo_hit_and_paint_slots_match_theme_scale_and_visibility() {
    let mut g = Gallery::new();
    for dark in [false, true] {
        g.dark = dark;
        let theme = g.current_theme();
        for scale in [1.0, 1.25, 2.0] {
            for visible in [false, true] {
                g.modal_visible = visible;
                let widget = g.modal_examples();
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
                assert_eq!(hits.len(), 2);
                assert_eq!(hits[1].message, GalleryMessage::ModalToggleBackdrop);
                assert_eq!(
                    hits[0].message,
                    if visible {
                        GalleryMessage::ModalClose
                    } else {
                        GalleryMessage::ModalShow
                    }
                );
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
