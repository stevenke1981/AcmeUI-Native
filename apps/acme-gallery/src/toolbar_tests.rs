use super::*;
use acmeui_core::DrawCommand;

// Ignore upload transport: a later frame may reuse the same atlas glyphs.
fn header_paint(scene: &acmeui_core::Scene) -> Vec<DrawCommand> {
    let mut depth = 0;
    let mut paint = Vec::new();
    for command in scene.commands() {
        match command {
            DrawCommand::PushClip(_) => depth += 1,
            DrawCommand::PopClip => depth -= 1,
            DrawCommand::Text(text) if depth == 0 && text.origin.x.get() >= SIDEBAR_WIDTH => {
                let mut text = text.clone();
                text.uploads.clear();
                paint.push(DrawCommand::Text(text));
            }
            DrawCommand::Quad(quad) if depth == 0 && quad.rect.origin.x.get() >= SIDEBAR_WIDTH => {
                paint.push(command.clone());
            }
            _ => {}
        }
        assert!(depth >= 0);
    }
    assert_eq!(depth, 0);
    paint
}

#[test]
fn gallery_toolbar_paint_is_invariant_through_page_scroll_and_tour_transitions() {
    let mut g = Gallery::new();
    g.theme_pack = "default".into();
    for dark in [false, true] {
        g.dark = dark;
        for scale in [1.0, 1.25, 2.0] {
            for height in [760.0, 900.0] {
                let context = FrameContext {
                    window: WindowId(1),
                    logical_width: 1100.0,
                    logical_height: height,
                    scale_factor: scale,
                };
                // Start on the real initial page before switching to Overlay.
                g.selected_category = CATEGORIES.len() - 1;
                g.scroll = 0.0;
                let reference = header_paint(&g.frame(context.clone()));
                g.selected_category = 4;
                for stage in [0, 1, 2, 3, 0] {
                    g.tour.current = stage.min(2);
                    g.tour.finished = stage == 3;
                    for scroll in [0.0, 64.0, 128.0, f32::MAX] {
                        g.scroll = scroll;
                        let scene = g.frame(context.clone());
                        let paint = header_paint(&scene);
                        assert_eq!(
                            paint, reference,
                            "dark={dark}, scale={scale}, stage={stage}"
                        );
                        let (root, snapshot) = g.last_frame_layout.as_ref().unwrap();
                        let ids = extract_gallery_ids(root);
                        assert_eq!(snapshot.get(ids.toolbar).unwrap().height, TOOLBAR_HEIGHT);
                        for id in ids.toolbar_buttons {
                            let rect = snapshot.get(id).unwrap();
                            assert_eq!((rect.y, rect.height), (6.0, 28.0));
                        }
                        let text: Vec<_> = paint
                            .iter()
                            .filter_map(|command| match command {
                                DrawCommand::Text(text) => Some(text),
                                _ => None,
                            })
                            .collect();
                        assert_eq!(text.len(), 3);
                        for text in text {
                            assert!(!text.glyphs.is_empty());
                            for glyph in &text.glyphs {
                                let top = text.origin.y.get() * scale + glyph.y;
                                assert!(top >= 0.0 && top + glyph.height <= TOOLBAR_HEIGHT * scale);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn scrolled_gallery_toolbar_pointer_slots_remain_above_page_actions() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    g.scroll = f32::MAX;
    g.frame(FrameContext {
        window: WindowId(1),
        logical_width: 1100.0,
        logical_height: 900.0,
        scale_factor: 1.0,
    });
    assert!(g.scroll > 0.0);
    for (x, message) in [
        (267.0, GalleryMessage::ToggleTheme),
        (385.0, GalleryMessage::CycleTheme),
        (503.0, GalleryMessage::DpiInfo),
    ] {
        g.event(PlatformEvent::PointerMoved {
            window: WindowId(1),
            x,
            y: 20.0,
        });
        let index = g.hit().expect("toolbar button must remain hittable");
        assert_eq!(g.hovered, Some(index));
        assert!(!g.button_info[index].scrolled);
        assert_eq!(g.button_info[index].message, message);
    }
}

/// Tests must not share theme state through `acme-gallery-theme.conf`: a
/// persisted pack (e.g. from a theme-cycling test running in parallel) made
/// unrelated tests run against another pack (CI flake on PR #77).
#[test]
fn gallery_tests_ignore_persisted_theme_preference() {
    let path = std::path::Path::new(super::THEME_PREF_FILE);
    let existed = path.exists();
    if !existed {
        std::fs::write(path, "pack=dracula\ndark=true\n").expect("write pref");
    }
    let g = super::Gallery::new();
    if !existed {
        let _ = std::fs::remove_file(path);
    }
    assert_eq!(g.theme_pack, "default");
    assert!(!g.dark);
}

/// ROADMAP 062: the toolbar AA badge reads the passing form for every pack and
/// mode. The label is read back from the built toolbar widget tree.
#[test]
fn gallery_toolbar_aa_badge_reads_pass_for_every_pack_and_mode() {
    let mut packs = vec!["default".to_string()];
    packs.extend(available_themes().iter().map(|s| s.to_string()));
    let mut failures = Vec::new();
    for pack in &packs {
        for dark in [false, true] {
            let mut g = Gallery::new();
            g.theme_pack = pack.clone();
            g.dark = dark;
            let WidgetNode::Row(row) = g.toolbar() else {
                panic!("toolbar is a row");
            };
            let label = row
                .children
                .iter()
                .find_map(|c| match c {
                    WidgetNode::Button(b) if b.key.as_str() == "pack_btn" => Some(b.label.clone()),
                    _ => None,
                })
                .expect("pack_btn in toolbar");
            // ROADMAP 170: plain text, " · AA" when passing.
            if !label.ends_with(" · AA") {
                failures.push(format!(
                    "{pack}/{}: {label:?}",
                    if dark { "dark" } else { "light" }
                ));
            }
        }
    }
    assert!(failures.is_empty(), "AA badge not passing: {failures:?}");
}

/// ROADMAP 170: every toolbar label is plain text the Gallery font covers
/// (ASCII and "·"), in both modes; "☀", "🌙", "🎨", "✓", "⚠" and "ℹ" drew
/// as boxes.
#[test]
fn gallery_toolbar_labels_use_only_glyphs_the_font_covers() {
    for dark in [false, true] {
        let mut g = Gallery::new();
        g.dark = dark;
        let labels = g.toolbar_labels();
        assert_eq!(labels[0], if dark { "Light" } else { "Dark" });
        assert_eq!(labels[2], "Info");
        for label in &labels {
            assert!(
                label.chars().all(|c| c.is_ascii() || c == '\u{b7}'),
                "{label:?} has a character outside the Gallery font"
            );
        }
    }
}
