use super::*;
use crate::tour::{TOUR_TARGETS, scrim_pieces};

#[test]
fn tour_scroll_does_not_shrink_the_gallery_toolbar() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    for height in [760.0, 900.0] {
        for finished in [false, true] {
            g.tour.finished = finished;
            g.scroll = f32::MAX;
            g.frame(FrameContext {
                window: WindowId(1),
                logical_width: 1100.0,
                logical_height: height,
                scale_factor: 1.0,
            });
            let (root, snapshot) = g.last_frame_layout.as_ref().unwrap();
            let ids = extract_gallery_ids(root);
            let toolbar = snapshot.get(ids.toolbar).unwrap();
            let viewport = snapshot.get(ids.scroll_view).unwrap();
            assert_eq!(toolbar.y, 0.0);
            assert_eq!(
                toolbar.height, TOOLBAR_HEIGHT,
                "long Tour page must retain toolbar controls"
            );
            assert_eq!(viewport.y, TOOLBAR_HEIGHT);
            assert!((viewport.height - (height - TOOLBAR_HEIGHT)).abs() < 0.01);
        }
    }
}

fn frame(g: &mut Gallery) {
    g.frame(FrameContext {
        window: WindowId(1),
        logical_width: 1100.0,
        logical_height: 760.0,
        scale_factor: 1.0,
    });
}

fn click(g: &mut Gallery, message: GalleryMessage) {
    let hit = g.button_info.iter().find(|h| h.message == message).unwrap();
    let center_y = hit.rect[1] + hit.rect[3] / 2.0;
    g.scroll = (center_y - 500.0).clamp(0.0, g.max_scroll);
    frame(g);
    let hit = g.button_info.iter().find(|h| h.message == message).unwrap();
    let (x, y) = (
        hit.rect[0] + hit.rect[2] / 2.0,
        hit.rect[1] + hit.rect[3] / 2.0 - g.scroll,
    );
    assert!((40.0..760.0).contains(&y));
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
fn gallery_tour_pointer_previous_next_finish_restart_and_stale_messages_are_controlled() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    assert!(!g.tour.apply(GalleryMessage::TourPrevious));
    assert!(!g.tour.apply(GalleryMessage::TourFinish));
    click(&mut g, GalleryMessage::TourNext);
    assert_eq!(g.tour.current, 1);
    click(&mut g, GalleryMessage::TourPrevious);
    assert_eq!(g.tour.current, 0);
    click(&mut g, GalleryMessage::TourNext);
    click(&mut g, GalleryMessage::TourNext);
    assert_eq!(g.tour.current, 2);
    assert!(!g.tour.apply(GalleryMessage::TourNext));
    click(&mut g, GalleryMessage::TourFinish);
    assert!(g.tour.finished);
    for stale in [
        GalleryMessage::TourPrevious,
        GalleryMessage::TourNext,
        GalleryMessage::TourFinish,
    ] {
        assert!(!g.tour.apply(stale));
        assert!(!g.button_info.iter().any(|h| h.message == stale));
    }
    click(&mut g, GalleryMessage::TourRestart);
    assert!(!g.tour.finished);
    assert_eq!(g.tour.current, 0);
    assert!(!g.tour.apply(GalleryMessage::TourRestart));
    assert!(g.pressed.is_none());
}

#[test]
fn tour_gallery_keeps_themed_clipped_paint_and_hit_slots_for_every_stage() {
    let mut g = Gallery::new();
    for dark in [false, true] {
        g.dark = dark;
        let theme = g.current_theme();
        for scale in [1.0, 1.25, 2.0] {
            for stage in 0..4 {
                g.tour.current = stage.min(2);
                g.tour.finished = stage == 3;
                let widget = g.tour_examples();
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
                    .compute_with_text(&layout, (500.0, 300.0), &mut g.fonts, scale)
                    .unwrap();
                let mut hits = Vec::new();
                collect_hit_regions(&widget, &layout, &snapshot, true, &mut hits);
                let expected = match stage {
                    0 => vec![GalleryMessage::TourNext],
                    1 => vec![GalleryMessage::TourPrevious, GalleryMessage::TourNext],
                    2 => vec![GalleryMessage::TourPrevious, GalleryMessage::TourFinish],
                    _ => vec![GalleryMessage::TourRestart],
                };
                assert_eq!(hits.iter().map(|h| h.message).collect::<Vec<_>>(), expected);
                let clip = [5.0, 6.0, 480.0, 260.0];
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
                if stage != 3 {
                    assert!(
                        paint
                            .clipped_quads
                            .iter()
                            .any(|q| q.quad.color == rgba(theme.colors.primary))
                    );
                }
                assert!(paint.text.iter().all(|t| t.clip.is_some()));
            }
        }
    }
}

fn target_rect(g: &Gallery, key: &str) -> [f32; 4] {
    let (layout, snapshot) = g.last_frame_layout.as_ref().expect("frame");
    let desc = g.description();
    let (_, node) = overlay_preview::find_preview_node(&desc, layout, key).expect("target painted");
    let r = snapshot.get(node.id).expect("laid out");
    [r.x, r.y, r.width, r.height]
}

/// ROADMAP 108: the Gallery outlines the current step's target, and the
/// outline follows Previous, Next, Finish and Restart.
#[test]
fn the_spotlight_follows_each_step_target() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    for (step, (key, _)) in tour::TOUR_TARGETS.iter().enumerate() {
        assert_eq!(g.tour.current, step);
        assert_eq!(g.tour_spotlight, Some(target_rect(&g, key)), "step {step}");
        if step < 2 {
            assert!(g.tour.apply(GalleryMessage::TourNext));
            frame(&mut g);
        }
    }
    assert!(g.tour.apply(GalleryMessage::TourPrevious));
    frame(&mut g);
    assert_eq!(
        g.tour_spotlight,
        Some(target_rect(&g, tour::TOUR_TARGETS[1].0)),
        "back to step 2"
    );
    assert!(g.tour.apply(GalleryMessage::TourNext));
    assert!(g.tour.apply(GalleryMessage::TourFinish));
    frame(&mut g);
    assert_eq!(g.tour_spotlight, None, "no target once finished");
    assert!(g.tour.apply(GalleryMessage::TourRestart));
    frame(&mut g);
    assert_eq!(
        g.tour_spotlight,
        Some(target_rect(&g, tour::TOUR_TARGETS[0].0))
    );

    g.selected_category = 3;
    frame(&mut g);
    assert_eq!(g.tour_spotlight, None, "other pages have no tour");
}

#[test]
fn the_spotlight_is_painted_around_the_target_in_the_ring_colour() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    for dark in [false, true] {
        g.dark = dark;
        g.scroll = 0.0;
        frame(&mut g);
        let [x, y, w, h] = g.tour_spotlight.expect("target");
        g.scroll = (y - 200.0).clamp(0.0, g.max_scroll);
        let scene = g.frame(FrameContext {
            window: WindowId(1),
            logical_width: 1100.0,
            logical_height: 760.0,
            scale_factor: 1.0,
        });
        let ring = theme_color(g.current_theme().colors.ring);
        let outlines: Vec<_> = scene
            .commands()
            .iter()
            .filter_map(|command| match command {
                acmeui_core::DrawCommand::Quad(q)
                    if q.color == acmeui_core::Color::TRANSPARENT && q.border_color == ring =>
                {
                    Some([
                        q.rect.origin.x.get(),
                        q.rect.origin.y.get(),
                        q.rect.size.width.get(),
                        q.rect.size.height.get(),
                    ])
                }
                _ => None,
            })
            .collect();
        let expected = [x - 3.0, y - 3.0 - g.scroll, w + 6.0, h + 6.0];
        assert!(
            outlines
                .iter()
                .any(|o| o.iter().zip(expected).all(|(a, b)| (a - b).abs() < 0.01)),
            "dark={dark}: expected {expected:?} in {outlines:?}"
        );
    }
}

#[test]
fn the_tour_names_a_target_for_each_running_step_only() {
    let mut demo = tour::TourDemo::default();
    assert_eq!(demo.target(), Some(tour::TOUR_TARGETS[0].0));
    demo.current = 2;
    assert_eq!(demo.target(), Some(tour::TOUR_TARGETS[2].0));
    demo.finished = true;
    assert_eq!(demo.target(), None, "a finished tour points at nothing");
}

#[test]
fn reveal_scroll_moves_only_as_far_as_needed() {
    let clip = [200.0, 40.0, 900.0, 700.0];
    // Visible: unchanged.
    assert_eq!(tour::reveal_scroll(300.0, 500.0, 40.0, clip, 2000.0), 300.0);
    // Above the viewport: its top lands 16 px below the viewport top.
    assert_eq!(tour::reveal_scroll(600.0, 500.0, 40.0, clip, 2000.0), 444.0);
    // Below: its bottom lands 16 px above the viewport bottom.
    assert_eq!(tour::reveal_scroll(0.0, 900.0, 40.0, clip, 2000.0), 216.0);
    // Clamped to the scroll range.
    assert_eq!(tour::reveal_scroll(100.0, 30.0, 40.0, clip, 2000.0), 0.0);
    assert_eq!(tour::reveal_scroll(0.0, 2900.0, 40.0, clip, 2000.0), 2000.0);
}

fn short_frame(g: &mut Gallery) {
    g.frame(FrameContext {
        window: WindowId(1),
        logical_width: 1100.0,
        logical_height: 400.0,
        scale_factor: 1.0,
    });
}

/// ROADMAP 111: in a short window the targets above the tour scroll out of
/// view while Next is visible; a step change scrolls its target back into
/// view once, and the user's own scrolling afterwards is left alone.
#[test]
fn a_step_change_scrolls_an_off_screen_target_into_view_once() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    short_frame(&mut g);
    let next = g
        .button_info
        .iter()
        .find(|h| h.message == GalleryMessage::TourNext)
        .unwrap()
        .rect;
    let [_, target_y, _, _] = g.tour_spotlight.expect("target");
    let top = g.viewport_clip[1];
    g.scroll = (next[1] - top - 20.0).clamp(0.0, g.max_scroll);
    short_frame(&mut g);
    assert!(target_y - g.scroll < top, "the target starts off screen");
    let (x, y) = (next[0] + next[2] / 2.0, next[1] + next[3] / 2.0 - g.scroll);
    assert!(y > top, "Next is visible");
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
    assert_eq!(g.tour.current, 1);
    short_frame(&mut g);
    let [_, y, _, _] = g.tour_spotlight.expect("step 2 target");
    assert!(
        (y - g.scroll - (top + 16.0)).abs() < 0.01,
        "the target's top is 16 px into the view: y={y} scroll={}",
        g.scroll
    );

    g.scroll = (g.scroll + 200.0).min(g.max_scroll);
    let expected = g.scroll;
    short_frame(&mut g);
    assert_eq!(g.scroll, expected, "a later frame does not snap back");
}

/// A step changed from the top of the page (as assistive technology can
/// invoke Next anywhere) scrolls down to its target; Finish does not scroll.
#[test]
fn an_off_screen_step_change_scrolls_down_and_finishing_does_not_scroll() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    g.scroll = 0.0;
    assert!(g.tour.apply(GalleryMessage::TourNext));
    frame(&mut g);
    let [_, y, _, h] = g.tour_spotlight.expect("target");
    let [_, top, _, height] = g.viewport_clip;
    assert!(
        (y + h - g.scroll - (top + height - 16.0)).abs() < 0.01,
        "the target's bottom is 16 px above the view's bottom"
    );

    g.tour.current = 2;
    g.scroll = 0.0;
    assert!(g.tour.apply(GalleryMessage::TourFinish));
    frame(&mut g);
    assert_eq!(g.scroll, 0.0, "finishing does not scroll");
    assert!(g.tour.apply(GalleryMessage::TourRestart));
    frame(&mut g);
    assert!(g.scroll > 0.0, "restart reveals the first target");
}

/// ROADMAP 156: the pieces cover the area minus the hole exactly once.
#[test]
fn scrim_pieces_tile_the_area_around_the_hole() {
    let area = [0.0, 0.0, 100.0, 40.0];
    let area_size = 100.0 * 40.0;
    for hole in [
        [20.0_f32, 10.0, 30.0, 20.0],
        [-5.0, -5.0, 30.0, 60.0],
        [80.0, 10.0, 40.0, 10.0],
    ] {
        let pieces = scrim_pieces(area, hole);
        let span = |start: f32, end: f32| (end - start).max(0.0);
        let cut = span(hole[0].max(0.0), (hole[0] + hole[2]).min(100.0))
            * span(hole[1].max(0.0), (hole[1] + hole[3]).min(40.0));
        let covered: f32 = pieces.iter().map(|[_, _, w, h]| w * h).sum();
        assert!(
            (covered - (area_size - cut)).abs() < 0.01,
            "{hole:?}: {pieces:?}"
        );
        // No piece reaches into the hole or past the area.
        for [x, y, w, h] in &pieces {
            assert!(*x >= 0.0 && *y >= 0.0 && x + w <= 100.0 && y + h <= 40.0);
            let overlap_w = (x + w).min(hole[0] + hole[2]) - x.max(hole[0]);
            let overlap_h = (y + h).min(hole[1] + hole[3]) - y.max(hole[1]);
            assert!(
                overlap_w <= 0.0 || overlap_h <= 0.0,
                "{pieces:?} enters {hole:?}"
            );
        }
    }
    assert_eq!(scrim_pieces(area, [200.0, 0.0, 10.0, 10.0]), vec![area]);
}

/// ROADMAP 156: the other targets lie under scrim quads; the current one
/// does not, in light and dark.
#[test]
fn the_spotlight_dims_the_other_targets_with_the_scrim_token() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    for dark in [false, true] {
        g.dark = dark;
        for step in 0..3 {
            g.tour.current = step;
            g.scroll = 0.0;
            frame(&mut g);
            let [_, y, _, _] = g.tour_spotlight.expect("target");
            g.scroll = (y - 200.0).clamp(0.0, g.max_scroll);
            let scene = g.frame(FrameContext {
                window: WindowId(1),
                logical_width: 1100.0,
                logical_height: 760.0,
                scale_factor: 1.0,
            });
            let scrim = theme_color(g.current_theme().colors.scrim);
            let dims: Vec<[f32; 4]> = scene
                .commands()
                .iter()
                .filter_map(|command| match command {
                    acmeui_core::DrawCommand::Quad(q) if q.color == scrim => Some([
                        q.rect.origin.x.get(),
                        q.rect.origin.y.get() + g.scroll,
                        q.rect.size.width.get(),
                        q.rect.size.height.get(),
                    ]),
                    _ => None,
                })
                .collect();
            assert!(!dims.is_empty(), "dark={dark} step={step}: no scrim");
            let covered = |[x, y, w, h]: [f32; 4]| {
                let (cx, cy) = (x + w / 2.0, y + h / 2.0);
                dims.iter().any(|[dx, dy, dw, dh]| {
                    (*dx..dx + dw).contains(&cx) && (*dy..dy + dh).contains(&cy)
                })
            };
            for (i, (key, _)) in TOUR_TARGETS.iter().enumerate() {
                assert_eq!(
                    covered(target_rect(&g, key)),
                    i != step,
                    "dark={dark} step={step}: {key}"
                );
            }
        }
    }
}
