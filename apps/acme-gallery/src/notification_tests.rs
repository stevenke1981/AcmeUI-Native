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
                // ROADMAP 188: the action and close buttons share a row, so
                // each hit only has to clear the one before it, beside or
                // below.
                let mut previous: Option<[f32; 4]> = None;
                for hit in &hits {
                    let r = hit.rect;
                    assert!(r.iter().all(|v| v.is_finite()));
                    assert!(r[2] > 0.0 && r[3] > 0.0);
                    if let Some(p) = previous {
                        assert!(
                            p[0] + p[2] <= r[0] || p[1] + p[3] <= r[1],
                            "{p:?} overlaps {r:?}"
                        );
                    }
                    previous = Some(r);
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

fn move_to(g: &mut Gallery, x: f32, y: f32) -> bool {
    g.event(PlatformEvent::PointerMoved {
        window: WindowId(1),
        x,
        y,
    })
}

/// Centre of the shown notification, in window coordinates.
fn over_notification(g: &Gallery) -> (f32, f32) {
    let [x, y, w, h] = g.notification_rect.expect("shown notification");
    (x + w / 2.0, y + h / 2.0 - g.scroll)
}

/// ROADMAP 110: the pointer over the notification pauses its countdown, and
/// leaving resumes it with the time that was left.
#[test]
fn hovering_pauses_the_countdown_and_leaving_resumes_it() {
    use std::time::Duration;
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    click(&mut g, GalleryMessage::NotificationClose);
    click(&mut g, GalleryMessage::NotificationShow);
    // Move off the card the Show button turned into, then let the countdown start.
    let (cx, cy, _, _) = (g.viewport_clip[0] + 4.0, g.viewport_clip[1] + 4.0, 0, 0);
    move_to(&mut g, cx, cy);
    g.notification_deadline = Some(std::time::Instant::now() + Duration::from_secs(5));
    frame(&mut g);

    let (x, y) = over_notification(&g);
    assert!(move_to(&mut g, x, y), "pausing repaints the status line");
    assert_eq!(g.notification_deadline, None, "no deadline while paused");
    let left = g.notification_paused.expect("paused");
    assert!(
        left > Duration::from_secs(4) && left <= Duration::from_secs(5),
        "{left:?}"
    );
    assert_eq!(
        g.background_poll_interval(),
        None,
        "no polling while paused"
    );
    frame(&mut g);
    assert!(
        status(&g).ends_with(" · Countdown paused"),
        "{}",
        status(&g)
    );
    let far = std::time::Instant::now() + Duration::from_secs(60);
    assert!(
        !g.expire_desktop_notification(far),
        "a paused notification stays"
    );
    assert!(g.notification_visible);
    assert!(
        !move_to(&mut g, x + 1.0, y),
        "moving within the card changes nothing"
    );

    let before = std::time::Instant::now();
    assert!(move_to(&mut g, cx, cy), "leaving resumes");
    let deadline = g.notification_deadline.expect("resumed");
    assert!(deadline >= before + left && deadline <= std::time::Instant::now() + left);
    assert_eq!(g.notification_paused, None);
    assert!(!g.expire_desktop_notification(deadline - Duration::from_millis(1)));
    assert!(g.expire_desktop_notification(deadline));
    assert_eq!(status(&g), "Actions: 0 · Closes: 1 · Expired: 1");
}

#[test]
fn leaving_the_window_resumes_and_closing_while_paused_cancels() {
    use std::time::Duration;
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    click(&mut g, GalleryMessage::NotificationClose);
    click(&mut g, GalleryMessage::NotificationShow);
    g.notification_deadline = Some(std::time::Instant::now() + Duration::from_secs(5));
    frame(&mut g);
    let (x, y) = over_notification(&g);
    move_to(&mut g, x, y);
    assert!(g.notification_paused.is_some());
    assert!(g.event(PlatformEvent::PointerLeft {
        window: WindowId(1)
    }));
    assert!(
        g.notification_deadline.is_some(),
        "leaving the window resumes"
    );

    move_to(&mut g, x, y);
    assert!(g.notification_paused.is_some());
    click(&mut g, GalleryMessage::NotificationClose);
    assert_eq!(
        (g.notification_deadline, g.notification_paused),
        (None, None)
    );
    let far = std::time::Instant::now() + Duration::from_secs(60);
    assert!(!g.expire_desktop_notification(far));
    assert_eq!(status(&g), "Actions: 0 · Closes: 2 · Expired: 0");
}

#[test]
fn the_pause_follows_the_scrolled_card_and_only_the_overlay_page() {
    use std::time::Duration;
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    click(&mut g, GalleryMessage::NotificationClose);
    click(&mut g, GalleryMessage::NotificationShow);
    g.notification_deadline = Some(std::time::Instant::now() + Duration::from_secs(5));
    // The card sits near the top; scrolling 120 px keeps it in view while
    // moving it more than half its height.
    g.scroll = 120.0_f32.min(g.max_scroll);
    frame(&mut g);
    let (x, wy) = over_notification(&g);
    assert!(g.scroll > 100.0, "the card is scrolled into view");
    move_to(&mut g, x, wy);
    assert!(g.notification_paused.is_some(), "the scrolled position is");
    move_to(&mut g, 2.0, 2.0);

    g.selected_category = 3;
    frame(&mut g);
    assert_eq!(
        g.notification_rect, None,
        "other pages have no notification"
    );
    move_to(&mut g, x, wy);
    assert_eq!(g.notification_paused, None);
}

/// ROADMAP 124: assistive-technology focus on the notification's Undo button
/// pauses the countdown; moving focus out, or a key press that releases it,
/// resumes it with the time that was left.
#[test]
fn focus_inside_pauses_the_countdown_and_leaving_resumes_it() {
    use std::time::Duration;
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    let _ = g.accessibility_tree_update();
    frame(&mut g);
    assert!(g.accessibility_tree_update().is_some(), "the tree is built");
    click(&mut g, GalleryMessage::NotificationClose);
    click(&mut g, GalleryMessage::NotificationShow);
    let (cx, cy) = (g.viewport_clip[0] + 4.0, g.viewport_clip[1] + 4.0);
    move_to(&mut g, cx, cy);
    g.notification_deadline = Some(std::time::Instant::now() + Duration::from_secs(5));
    frame(&mut g);
    let _ = g.accessibility_tree_update();

    let node_of = |g: &Gallery, message: GalleryMessage| {
        let index = g
            .button_info
            .iter()
            .position(|region| region.message == message)
            .expect("the control is on screen");
        g.hit_nodes[index]
    };
    let focus = |g: &mut Gallery, node: NodeId| {
        g.accessibility_action(
            WindowId(1),
            accesskit::ActionRequest {
                action: accesskit::Action::Focus,
                target: acmeui_accessibility::to_access_id(node),
                data: None,
            },
        )
    };

    let undo = node_of(&g, GalleryMessage::NotificationAction);
    assert!(focus(&mut g, undo));
    assert_eq!(g.notification_deadline, None, "focus inside pauses");
    let left = g.notification_paused.expect("paused");
    let far = std::time::Instant::now() + Duration::from_secs(60);
    assert!(!g.notification_hold(far) && !g.expire_desktop_notification(far));
    assert!(g.notification_visible, "a focused notification stays");

    let elsewhere = node_of(&g, GalleryMessage::SelectCategory(1));
    let before = std::time::Instant::now();
    assert!(focus(&mut g, elsewhere));
    let deadline = g.notification_deadline.expect("focus outside resumes");
    assert!(deadline >= before + left && deadline <= std::time::Instant::now() + left);

    assert!(focus(&mut g, undo));
    assert!(g.notification_paused.is_some());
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
    assert!(
        g.notification_deadline.is_some(),
        "a key releases focus and resumes"
    );
}
