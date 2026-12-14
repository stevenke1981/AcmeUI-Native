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

/// Each named entry on `category`'s page is laid out and, scrolled into
/// view, paints more than its caption inside its own rectangle.
fn check_catalog(category: usize, names: &[&str]) {
    let mut g = Gallery::new();
    g.selected_category = category;
    for dark in [false, true] {
        g.dark = dark;
        g.scroll = 0.0;
        g.frame(context());
        for name in names {
            let desc = g.description();
            let (layout, snapshot) = g.last_frame_layout.as_ref().unwrap();
            let key = format!("catalog_{name}");
            let (_, node) = overlay_preview::find_preview_node(&desc, layout, &key)
                .unwrap_or_else(|| panic!("{key} is on page {category}"));
            let r = *snapshot.get(node.id).unwrap();
            assert!(r.width > 0.0 && r.height > 0.0, "{key}: {r:?}");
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

fn names(entries: Vec<(&'static str, WidgetNode<GalleryMessage>)>) -> Vec<&'static str> {
    entries.into_iter().map(|(name, _)| name).collect()
}

#[test]
fn every_foundations_catalog_entry_is_laid_out_and_painted() {
    let theme = Gallery::new().current_theme();
    let names = names(foundations_catalog::foundations_catalog_entries(&theme));
    assert!(names.len() >= 20);
    check_catalog(1, &names);
}

/// ROADMAP 113.
#[test]
fn every_layout_catalog_entry_is_laid_out_and_painted() {
    let names = names(layout_catalog::layout_catalog_entries());
    assert_eq!(names.len(), 15);
    check_catalog(3, &names);
}

/// ROADMAP 114.
#[test]
fn every_inputs_catalog_entry_is_laid_out_and_painted() {
    let names = names(inputs_catalog::inputs_catalog_entries());
    assert_eq!(names.len(), 22);
    check_catalog(2, &names);
}

/// ROADMAP 115.
#[test]
fn every_primitives_catalog_entry_is_laid_out_and_painted() {
    let names = names(primitives_catalog::primitives_catalog_entries());
    assert_eq!(names.len(), 22);
    check_catalog(1, &names);
}

/// ROADMAP 116.
#[test]
fn every_overlay_mobile_and_extra_layout_entry_is_laid_out_and_painted() {
    check_catalog(4, &names(overlay_mobile_catalog::overlay_catalog_entries()));
    check_catalog(7, &names(overlay_mobile_catalog::mobile_catalog_entries()));
    check_catalog(
        3,
        &names(overlay_mobile_catalog::layout_extra_catalog_entries()),
    );
}
