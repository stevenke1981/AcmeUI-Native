use super::*;

fn frame(g: &mut Gallery) {
    g.frame(FrameContext {
        window: WindowId(1),
        logical_width: 1100.0,
        logical_height: 900.0,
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
fn notification_pointer_action_close_restore_and_stale_action_guard() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    click(&mut g, GalleryMessage::NotificationAction);
    assert_eq!(g.notification_actions, 1);
    click(&mut g, GalleryMessage::NotificationClose);
    assert!(!g.notification_visible);
    assert_eq!(g.notification_closes, 1);
    click(&mut g, GalleryMessage::NotificationShow);
    let action = g
        .button_info
        .iter()
        .position(|h| h.message == GalleryMessage::NotificationAction)
        .unwrap();
    let close = g
        .button_info
        .iter()
        .position(|h| h.message == GalleryMessage::NotificationClose)
        .unwrap();
    assert!(g.activate(close));
    assert!(
        !g.activate(action),
        "closed notification rejects stale action"
    );
    assert!(!g.activate(close));
    assert_eq!(g.notification_actions, 1);
    assert_eq!(g.notification_closes, 2);
    frame(&mut g);
    assert!(!g.button_info.iter().any(|h| matches!(
        h.message,
        GalleryMessage::NotificationAction | GalleryMessage::NotificationClose
    )));
}

#[test]
fn notification_demo_hit_and_paint_slots_match_theme_scale_and_visibility() {
    let mut g = Gallery::new();
    for dark in [false, true] {
        g.dark = dark;
        let theme = g.current_theme();
        for scale in [1.0, 1.25, 2.0] {
            for visible in [false, true] {
                g.notification_visible = visible;
                let widget = g.desktop_notification_examples();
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
                assert_eq!(hits.len(), if visible { 2 } else { 1 });
                let mut bottom = 0.0;
                for hit in &hits {
                    let r = hit.rect;
                    assert!(r.iter().all(|v| v.is_finite()));
                    assert!(r[2] > 0.0 && r[3] > 0.0 && r[1] >= bottom);
                    bottom = r[1] + r[3];
                }
                let rect = hits[0].rect;
                assert!(rect[0] >= 0.0 && rect[0] + rect[2] <= 600.01);
                assert!(rect[2] > 0.0 && rect[3] > 0.0);
                assert_eq!(
                    hits[0].message,
                    if visible {
                        GalleryMessage::NotificationAction
                    } else {
                        GalleryMessage::NotificationShow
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
                assert!(
                    paint
                        .text
                        .iter()
                        .any(|t| t.color == rgba(theme.colors.foreground))
                );
            }
        }
    }
}

fn label_texts(node: &WidgetNode<GalleryMessage>, out: &mut Vec<String>) {
    if let WidgetNode::Label(label) = node {
        out.push(label.text.clone());
    }
    for child in node.children() {
        label_texts(child, out);
    }
}

fn status(g: &Gallery) -> String {
    let mut out = Vec::new();
    label_texts(&g.desktop_notification_examples(), &mut out);
    out.into_iter()
        .find(|text| text.starts_with("Actions:"))
        .expect("status line")
}

/// ROADMAP 105: a notification shown again dismisses itself after the
/// component's `duration_secs`; the Gallery owns the deadline.
#[test]
fn a_shown_notification_dismisses_itself_after_its_duration() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    click(&mut g, GalleryMessage::NotificationClose);
    let before = std::time::Instant::now();
    click(&mut g, GalleryMessage::NotificationShow);
    let deadline = g.notification_deadline.expect("timed");
    let lasts = deadline.duration_since(before);
    assert!(
        lasts >= std::time::Duration::from_secs(5) && lasts < std::time::Duration::from_secs(6),
        "the component's default 5 s, got {lasts:?}"
    );
    assert_eq!(
        g.background_poll_interval(),
        Some(std::time::Duration::from_millis(100)),
        "the host polls while a deadline is pending"
    );

    assert!(!g.expire_desktop_notification(deadline - std::time::Duration::from_millis(1)));
    assert!(g.notification_visible);
    assert!(g.expire_desktop_notification(deadline));
    assert!(!g.notification_visible);
    assert_eq!(g.notification_deadline, None);
    assert_eq!(status(&g), "Actions: 0 · Closes: 1 · Expired: 1");
    assert!(!g.expire_desktop_notification(deadline), "expires once");
    assert_eq!(g.background_poll_interval(), None);
}

#[test]
fn closing_cancels_the_deadline_and_the_first_notification_stays() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    assert_eq!(g.notification_deadline, None, "shown until dismissed");
    let later = std::time::Instant::now() + std::time::Duration::from_secs(60);
    assert!(!g.expire_desktop_notification(later));
    assert!(g.notification_visible);

    click(&mut g, GalleryMessage::NotificationClose);
    click(&mut g, GalleryMessage::NotificationShow);
    click(&mut g, GalleryMessage::NotificationClose);
    assert_eq!(g.notification_deadline, None);
    assert!(!g.expire_desktop_notification(later));
    assert_eq!(g.notification_expired, 0);
}

#[test]
fn the_background_tick_dismisses_an_overdue_notification() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    click(&mut g, GalleryMessage::NotificationClose);
    click(&mut g, GalleryMessage::NotificationShow);
    g.notification_deadline =
        std::time::Instant::now().checked_sub(std::time::Duration::from_millis(1));
    assert!(g.background_tick(), "redraw after the notification goes");
    assert!(!g.notification_visible);
    assert_eq!(g.notification_expired, 1);
}
