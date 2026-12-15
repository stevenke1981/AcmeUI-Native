//! ROADMAP 060 evidence: the Gallery shell's selected, hovered and unselected
//! category labels are readable (>= 4.5:1) in every theme pack and mode, and
//! the selected category carries a non-colour marker without moving hit rects.
//!
//! Colours are read back from the painted `Scene`: the quad that fills the
//! category button and the text run drawn on top of it. Nothing here restates
//! the theme tokens the shell is supposed to use.
use super::*;
use acmeui_core::Color as SceneColor;
use acmeui_core::DrawCommand;
use acmeui_theme::contrast_ratio;

const AA: f32 = 4.5;

fn packs() -> Vec<String> {
    let mut all = vec!["default".to_string()];
    all.extend(available_themes().iter().map(|s| s.to_string()));
    all
}

fn tc(c: SceneColor) -> ThemeColor {
    ThemeColor::rgba(c.r, c.g, c.b, c.a)
}

fn shell(pack: &str, dark: bool, selected: usize, hovered: Option<usize>) -> Gallery {
    let mut gallery = Gallery::new();
    gallery.theme_pack = pack.to_string();
    gallery.dark = dark;
    gallery.selected_category = selected;
    gallery.hovered = hovered;
    gallery
}

fn render(gallery: &mut Gallery) -> acmeui_core::Scene {
    gallery.frame(FrameContext {
        window: WindowId(0),
        logical_width: 1100.0,
        logical_height: 760.0,
        scale_factor: 1.0,
    })
}

fn category_rect(gallery: &Gallery, category: usize) -> [f32; 4] {
    gallery
        .button_info
        .iter()
        .find(|h| h.message == GalleryMessage::SelectCategory(category))
        .unwrap_or_else(|| panic!("category {category} has a hit region"))
        .rect
}

fn category_rects(gallery: &Gallery) -> Vec<[f32; 4]> {
    (0..CATEGORIES.len())
        .map(|i| category_rect(gallery, i))
        .collect()
}

struct Painted {
    bg: ThemeColor,
    fg: ThemeColor,
    label: acmeui_core::TextPrimitive,
    marker: Option<acmeui_core::TextPrimitive>,
}

/// Horizontal ink extent (min, max) of a painted text run, in window space.
fn ink_x(t: &acmeui_core::TextPrimitive) -> (f32, f32) {
    let ox = t.origin.x.get();
    let lo = t.glyphs.iter().map(|g| ox + g.x).fold(f32::MAX, f32::min);
    let hi = t
        .glyphs
        .iter()
        .map(|g| ox + g.x + g.width)
        .fold(f32::MIN, f32::max);
    (lo, hi)
}

/// The quad that fills the category button and the text runs painted after it
/// (before the next quad): the label is the last run, a marker (if any) the first.
fn painted(scene: &acmeui_core::Scene, rect: [f32; 4], context: &str) -> Painted {
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    let commands = scene.commands();
    let quad_at = commands
        .iter()
        .position(|c| match c {
            DrawCommand::Quad(q) => {
                near(q.rect.origin.x.get(), rect[0])
                    && near(q.rect.origin.y.get(), rect[1])
                    && near(q.rect.size.width.get(), rect[2])
                    && near(q.rect.size.height.get(), rect[3])
            }
            _ => false,
        })
        .unwrap_or_else(|| panic!("{context}: no painted quad at the category rect"));
    let DrawCommand::Quad(quad) = &commands[quad_at] else {
        unreachable!()
    };
    let mut texts: Vec<_> = commands[quad_at + 1..]
        .iter()
        .take_while(|c| !matches!(c, DrawCommand::Quad(_)))
        .filter_map(|c| match c {
            DrawCommand::Text(t) => Some(t.clone()),
            _ => None,
        })
        .collect();
    let label = texts
        .pop()
        .unwrap_or_else(|| panic!("{context}: no text painted after the category quad"));
    assert!(texts.len() <= 1, "{context}: at most a marker plus a label");
    Painted {
        bg: tc(quad.color),
        fg: tc(label.color),
        label,
        marker: texts.pop(),
    }
}

#[test]
fn gallery_selected_category_text_contrast_meets_aa_all_packs() {
    let mut failures = Vec::new();
    let mut worst = (f32::MAX, String::new());
    for pack in packs() {
        for dark in [false, true] {
            let selected = 2;
            let mut gallery = shell(&pack, dark, selected, None);
            let scene = render(&mut gallery);
            let rect = category_rect(&gallery, selected);
            let ctx = format!("{pack}/{}", if dark { "dark" } else { "light" });
            let Painted { bg, fg, .. } = painted(&scene, rect, &ctx);
            let ratio = contrast_ratio(fg, bg);
            println!("selected {ctx}: {ratio:.2}");
            if ratio < worst.0 {
                worst = (ratio, ctx.clone());
            }
            if ratio < AA {
                failures.push(format!("{ctx} {ratio:.2}:1"));
            }
        }
    }
    println!("worst selected contrast: {:.2} ({})", worst.0, worst.1);
    assert!(
        failures.is_empty(),
        "selected category text below {AA}:1: {failures:?}"
    );
}

#[test]
fn design_system_full_sizing_box_paints_primary_foreground_in_every_theme() {
    let mut gallery = Gallery::new();
    gallery.selected_category = 0;
    for pack in packs() {
        gallery.theme_pack.clone_from(&pack);
        for dark in [false, true] {
            gallery.dark = dark;
            render(&mut gallery);
            let desc = gallery.description();
            let (layout, snapshot) = gallery.last_frame_layout.as_ref().unwrap();
            let (_, child) = overlay_preview::find_preview_node(&desc, layout, "full_sizing_child")
                .expect("Design System full sizing box");
            let r = *snapshot.get(child.id).unwrap();
            gallery.scroll = (r.y - 180.).clamp(0., gallery.max_scroll);
            let scene = render(&mut gallery);
            let (bg, fg) = box_and_label(&scene, r, gallery.scroll);
            let colors = gallery.current_theme().colors;
            assert_eq!(bg, colors.primary, "{pack} dark={dark} fill");
            assert_eq!(fg, colors.primary_foreground, "{pack} dark={dark} ink");
            assert!(contrast_ratio(bg, fg) >= AA);
        }
    }
}

// A demo box or badge paints its own label immediately after its fill.
// Other labels in the same section may follow before the next quad.
fn box_and_label(
    scene: &acmeui_core::Scene,
    r: acmeui_layout::LayoutRect,
    scroll: f32,
) -> (ThemeColor, ThemeColor) {
    let rect = Rect::new(r.x, r.y - scroll, r.width, r.height);
    scene
        .commands()
        .windows(2)
        .find_map(|pair| match pair {
            [DrawCommand::Quad(q), DrawCommand::Text(t)]
                if q.rect == rect
                    && (r.x..r.x + r.width).contains(&t.origin.x.get())
                    && (r.y - scroll..r.y - scroll + r.height).contains(&t.origin.y.get())
                    && !t.glyphs.is_empty() =>
            {
                Some((tc(q.color), tc(t.color)))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing fill and glyphs at {rect:?}"))
}

#[test]
fn overlay_status_preview_paints_the_selected_theme() {
    use acmeui_ui::{Tone, resolve_tone};

    let mut gallery = Gallery::new();
    gallery.selected_category = 4;
    for pack in packs() {
        gallery.theme_pack.clone_from(&pack);
        for dark in [false, true] {
            gallery.dark = dark;
            render(&mut gallery);
            let desc = gallery.description();
            let (layout, snapshot) = gallery.last_frame_layout.as_ref().unwrap();
            let (_, preview) =
                overlay_preview::find_preview_node(&desc, layout, "overlay_status_colors")
                    .expect("Overlay status badges and swatches");
            let rects = |row: &LayoutNode| {
                row.children
                    .iter()
                    .map(|child| *snapshot.get(child.id).unwrap())
                    .collect::<Vec<_>>()
            };
            let badges = rects(&preview.children[0]);
            let swatches = rects(&preview.children[1]);
            assert_eq!((badges.len(), swatches.len()), (4, 2));
            gallery.scroll = (badges[0].y - 180.).clamp(0., gallery.max_scroll);
            let scene = render(&mut gallery);
            let theme = gallery.current_theme();
            for (rect, tone) in
                badges
                    .into_iter()
                    .zip([Tone::Success, Tone::Warning, Tone::Danger, Tone::Info])
            {
                let (bg, fg) = box_and_label(&scene, rect, gallery.scroll);
                let colors = resolve_tone(&theme, tone, false);
                assert_eq!((Some(bg), Some(fg)), (colors.soft_bg, colors.soft_fg));
                assert!(contrast_ratio(bg, fg) >= AA, "{pack}/{dark}/{tone:?}");
            }
            for (r, ink) in swatches
                .into_iter()
                .zip([theme.colors.primary, theme.colors.info])
            {
                assert!(scene.commands().windows(2).any(|pair| matches!(pair,
                    [DrawCommand::Quad(q), DrawCommand::Text(t)] if q.color == theme_color(ink)
                        && (r.x..r.x+r.width).contains(&q.rect.origin.x.get())
                        && (r.y-gallery.scroll..r.y-gallery.scroll+r.height).contains(&q.rect.origin.y.get())
                        && !t.glyphs.is_empty()
                )), "{pack}/{dark} swatch {ink:?}");
            }
        }
    }
}

#[test]
fn gallery_unselected_and_hovered_category_text_meets_aa_all_packs() {
    let mut failures = Vec::new();
    for pack in packs() {
        for dark in [false, true] {
            let ctx = format!("{pack}/{}", if dark { "dark" } else { "light" });
            let (selected, hovered) = (0, 1);
            let mut gallery = shell(&pack, dark, selected, Some(hovered));
            let scene = render(&mut gallery);
            for (category, state) in [(hovered, "hovered"), (2, "unselected")] {
                let rect = category_rect(&gallery, category);
                let Painted { bg, fg, .. } = painted(&scene, rect, &ctx);
                let ratio = contrast_ratio(fg, bg);
                println!("{state} {ctx}: {ratio:.2}");
                if ratio < AA {
                    failures.push(format!("{ctx} {state} {ratio:.2}:1 < {AA}"));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "category text below AA {AA}:1 in some pack: {failures:?}"
    );
}

#[test]
fn gallery_selected_category_has_marker_and_stable_hit_rects() {
    let mut base = shell("default", false, 0, None);
    let base_scene = render(&mut base);
    let base_rects = category_rects(&base);
    let unselected = painted(&base_scene, base_rects[3], "base");
    assert!(unselected.marker.is_none(), "unselected paints no marker");

    let mut moved = shell("default", false, 3, None);
    let moved_scene = render(&mut moved);
    assert_eq!(
        category_rects(&moved),
        base_rects,
        "changing the selection must not move any category hit rect"
    );
    let selected = painted(&moved_scene, base_rects[3], "moved");
    let marker = selected.marker.as_ref().expect("selected paints a marker");
    assert!(!marker.glyphs.is_empty(), "marker has glyphs");

    // The label text must not jump when selection changes.
    assert_eq!(
        selected.label.origin.x.get(),
        unselected.label.origin.x.get(),
        "label x origin is identical selected vs unselected"
    );
    assert_eq!(
        ink_x(&selected.label),
        ink_x(&unselected.label),
        "label ink extent is identical selected vs unselected"
    );
    // The marker sits in its own gutter, left of the label and inside the rect.
    let rect = base_rects[3];
    let (m_lo, m_hi) = ink_x(marker);
    let (l_lo, _) = ink_x(&selected.label);
    assert!(
        m_lo >= rect[0] && m_hi <= l_lo,
        "marker {m_lo}..{m_hi} must precede label ink {l_lo} inside rect"
    );
}

#[test]
fn gallery_longest_selected_category_label_fits_inside_button() {
    let (longest, _) = CATEGORIES
        .iter()
        .enumerate()
        .max_by_key(|(_, c)| c.name.chars().count())
        .unwrap();
    assert_eq!(CATEGORIES[longest].name, "Design System");
    for dark in [false, true] {
        let mut gallery = shell("default", dark, longest, None);
        let scene = render(&mut gallery);
        let rect = category_rect(&gallery, longest);
        let p = painted(&scene, rect, "longest");
        let (lo, hi) = ink_x(&p.label);
        let (right, bottom_ok) = (
            rect[0] + rect[2],
            p.label.origin.y.get() <= rect[1] + rect[3],
        );
        assert!(bottom_ok);
        assert!(
            lo >= rect[0] && hi <= right,
            "label ink {lo}..{hi} must lie inside button {}..{right}",
            rect[0]
        );
        let (m_lo, m_hi) = ink_x(p.marker.as_ref().expect("marker"));
        assert!(
            m_lo >= rect[0] && m_hi <= lo,
            "marker {m_lo}..{m_hi} before label {lo}"
        );
    }
}
