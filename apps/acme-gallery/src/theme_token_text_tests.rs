//! ROADMAP 106: the link and diff text on the Foundations page is painted in
//! the active theme's colours, read back from the painted Scene, in every
//! theme pack and mode.
use super::*;
use acmeui_core::DrawCommand;

fn render(gallery: &mut Gallery) -> acmeui_core::Scene {
    gallery.frame(FrameContext {
        window: WindowId(0),
        logical_width: 1100.0,
        logical_height: 760.0,
        scale_factor: 1.0,
    })
}

/// Colours of the text runs whose baseline lies inside `rect` (page coordinates).
fn text_colors(
    scene: &acmeui_core::Scene,
    rect: acmeui_layout::LayoutRect,
    scroll: f32,
) -> Vec<acmeui_core::Color> {
    scene
        .commands()
        .iter()
        .filter_map(|command| match command {
            DrawCommand::Text(t) if !t.glyphs.is_empty() => {
                let (x, y) = (t.origin.x.get(), t.origin.y.get() + scroll);
                ((rect.x..rect.x + rect.width).contains(&x)
                    && (rect.y..=rect.y + rect.height).contains(&y))
                .then_some(t.color)
            }
            _ => None,
        })
        .collect()
}

#[test]
fn token_text_is_painted_in_the_active_theme() {
    let mut gallery = Gallery::new();
    gallery.selected_category = 1;
    let mut packs = vec!["default".to_string()];
    packs.extend(available_themes().iter().map(|s| s.to_string()));
    for pack in packs {
        gallery.theme_pack.clone_from(&pack);
        for dark in [false, true] {
            gallery.dark = dark;
            render(&mut gallery);
            let desc = gallery.description();
            let (layout, snapshot) = gallery.last_frame_layout.as_ref().unwrap();
            let rect = |key: &str| {
                let (_, node) = overlay_preview::find_preview_node(&desc, layout, key)
                    .unwrap_or_else(|| panic!("{key}"));
                *snapshot.get(node.id).unwrap()
            };
            let (link, disabled, diff) = (
                rect("token_link"),
                rect("token_link_disabled"),
                rect("token_diff"),
            );
            let (ring, header) = (rect("token_ring"), rect("token_header"));
            gallery.scroll = (link.y - 200.0).clamp(0.0, gallery.max_scroll);
            let scene = render(&mut gallery);
            let theme = gallery.current_theme();
            let c = &theme.colors;
            let context = format!("{pack}/dark={dark}");
            assert_eq!(
                text_colors(&scene, link, gallery.scroll),
                [theme_color(c.primary)],
                "{context} link"
            );
            assert_eq!(
                text_colors(&scene, disabled, gallery.scroll),
                [theme_color(c.disabled_foreground)],
                "{context} disabled link"
            );
            let ring_fills: Vec<_> = scene
                .commands()
                .iter()
                .filter_map(|command| match command {
                    DrawCommand::Quad(q)
                        if (ring.x..ring.x + ring.width).contains(&q.rect.origin.x.get())
                            && (ring.y..ring.y + ring.height)
                                .contains(&(q.rect.origin.y.get() + gallery.scroll)) =>
                    {
                        Some(q.color)
                    }
                    _ => None,
                })
                .collect();
            assert!(
                ring_fills.contains(&theme_color(c.ring)),
                "{context} focus ring fill {ring_fills:?}"
            );
            let header_colors = text_colors(&scene, header, gallery.scroll);
            assert!(
                header_colors.contains(&theme_color(c.muted_foreground)),
                "{context} page header description {header_colors:?}"
            );
            let diff_colors = text_colors(&scene, diff, gallery.scroll);
            assert!(
                diff_colors.contains(&theme_color(c.success)),
                "{context} added {diff_colors:?}"
            );
            assert!(
                diff_colors.contains(&theme_color(c.danger)),
                "{context} removed {diff_colors:?}"
            );
        }
    }
}
