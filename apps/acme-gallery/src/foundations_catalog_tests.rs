//! ROADMAP 112: every Foundations catalog entry is laid out and paints
//! something inside its own rectangle, in light and dark.
use super::*;
use acme_core::DrawCommand;

fn context() -> FrameContext {
    FrameContext {
        window: WindowId(0),
        logical_width: 1100.0,
        logical_height: 760.0,
        scale_factor: 1.0,
    }
}

#[test]
fn every_catalog_entry_is_laid_out_and_painted() {
    let mut g = Gallery::new();
    g.selected_category = 1;
    let names: Vec<&str> = foundations_catalog::foundations_catalog_entries(&g.current_theme())
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert!(names.len() >= 20);
    for dark in [false, true] {
        g.dark = dark;
        g.scroll = 0.0;
        g.frame(context());
        for name in &names {
            let desc = g.description();
            let (layout, snapshot) = g.last_frame_layout.as_ref().unwrap();
            let key = format!("catalog_{name}");
            let (_, node) = overlay_preview::find_preview_node(&desc, layout, &key)
                .unwrap_or_else(|| panic!("{key} is on the Foundations page"));
            let r = *snapshot.get(node.id).unwrap();
            assert!(r.width > 0.0 && r.height > 0.0, "{key}: {r:?}");
            // Scroll the entry into view and look for its own paint below
            // the caption.
            g.scroll = (r.y - 200.0).clamp(0.0, g.max_scroll);
            let scene = g.frame(context());
            let (top, bottom) = (r.y - g.scroll, r.y + r.height - g.scroll);
            let inside =
                |x: f32, y: f32| (r.x..r.x + r.width).contains(&x) && (top..=bottom).contains(&y);
            let painted = scene.commands().iter().filter(|command| match command {
                DrawCommand::Text(t) => {
                    !t.glyphs.is_empty() && inside(t.origin.x.get(), t.origin.y.get())
                }
                DrawCommand::Quad(q) => {
                    q.color.a > 0.0
                        && inside(q.rect.origin.x.get() + 0.5, q.rect.origin.y.get() + 0.5)
                }
                _ => false,
            });
            assert!(
                painted.count() >= 2,
                "{key} (dark={dark}) paints more than its caption"
            );
        }
    }
}
