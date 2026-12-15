//! ROADMAP 112: every Foundations catalog entry is laid out and paints
//! something inside its own rectangle, in light and dark.
use super::*;
use acmeui_core::DrawCommand;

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
                // ROADMAP 147: drawn vector marks (rating stars) count too.
                DrawCommand::Mesh {
                    triangles, color, ..
                } => {
                    color.a > 0.0
                        && triangles
                            .iter()
                            .flatten()
                            .all(|p| inside(p.x.get(), p.y.get()))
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
    // ROADMAP 179 added `link`.
    assert_eq!(names.len(), 23);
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

/// ROADMAP 117: the two dialog previews are modeless, named by their title
/// for assistive technology, and show the title as a label.
#[test]
fn the_dialog_previews_are_modeless_titled_and_named() {
    for (name, title) in [
        ("command_palette", "Command Palette"),
        ("confirm_dialog", "Delete draft? · 刪除草稿？"),
    ] {
        let (_, node) = overlay_mobile_catalog::overlay_catalog_entries()
            .into_iter()
            .find(|(entry, _)| *entry == name)
            .unwrap();
        let WidgetNode::Dialog(dialog) = &node else {
            panic!("{name} is a Dialog");
        };
        assert!(dialog.open && !dialog.modal, "{name}: open and modeless");
        let tree = acmeui_accessibility::build_tree_update(&node, &Default::default(), None, None);
        let labels = |role: accesskit::Role| -> Vec<String> {
            tree.nodes
                .iter()
                .filter(|(_, n)| n.role() == role)
                .filter_map(|(_, n)| n.label().map(str::to_string))
                .collect()
        };
        assert_eq!(labels(accesskit::Role::Dialog), [title], "{name} is named");
        assert!(
            labels(accesskit::Role::Label).iter().any(|l| l == title),
            "{name} shows its title"
        );
    }
}

/// ROADMAP 118.
#[test]
fn every_desktop_catalog_entry_is_laid_out_and_painted() {
    let names = names(desktop_catalog::desktop_catalog_entries(None));
    assert_eq!(names.len(), 12);
    check_catalog(3, &names);
}

/// ROADMAP 119.
#[test]
fn every_second_inputs_catalog_entry_is_laid_out_and_painted() {
    let names = names(Gallery::new().inputs_catalog_more_entries());
    assert_eq!(names.len(), 7);
    check_catalog(2, &names);
}

/// ROADMAP 119: the button group selection is Gallery state.
#[test]
fn the_button_group_selects_and_reports_its_item() {
    let mut g = Gallery::new();
    g.selected_category = 2;
    assert!(g.dispatch_message(GalleryMessage::ButtonGroupSelect(2)));
    assert_eq!(g.button_group_selected, 2);
    let entries = g.inputs_catalog_more_entries();
    let (_, node) = entries.iter().find(|(n, _)| *n == "button_group").unwrap();
    fn texts(n: &WidgetNode<GalleryMessage>, out: &mut Vec<String>) {
        if let WidgetNode::Label(l) = n {
            out.push(l.text.clone());
        }
        for c in n.children() {
            texts(c, out);
        }
    }
    let mut out = Vec::new();
    texts(node, &mut out);
    assert!(
        out.iter().any(|t| t == "Button group selected: 2"),
        "{out:?}"
    );
}

/// ROADMAP 120.
#[test]
fn every_browser_catalog_entry_is_laid_out_and_painted() {
    let names = names(browser_catalog::browser_catalog_entries(0, 1.25));
    assert_eq!(names.len(), 3);
    check_catalog(4, &names);
}

/// ROADMAP 121.
#[test]
fn every_native_catalog_entry_is_laid_out_and_painted() {
    let names = names(native_catalog::native_catalog_entries());
    assert_eq!(names.len(), 5);
    check_catalog(0, &names);
}

/// ROADMAP 121: each platform's button lays out at that platform's control
/// height, so the profiles really differ on screen.
#[test]
fn native_buttons_lay_out_at_their_platform_control_height() {
    let mut g = Gallery::new();
    g.selected_category = 0;
    g.frame(context());
    let desc = g.description();
    let (layout, snapshot) = g.last_frame_layout.as_ref().unwrap();
    let mut heights = Vec::new();
    for (platform, name) in native_catalog::PLATFORMS {
        let key = native_catalog::platform_button_key(name);
        let (_, node) = overlay_preview::find_preview_node(&desc, layout, &key)
            .unwrap_or_else(|| panic!("{key} is on the page"));
        let height = snapshot.get(node.id).unwrap().height;
        let expected = acmeui_ui::native::NativeProfile::for_platform(platform)
            .metrics
            .control_height;
        assert_eq!(height, expected, "{name}");
        heights.push(height);
    }
    heights.dedup();
    assert!(heights.len() > 1, "the profiles differ: {heights:?}");
}

/// ROADMAP 122: a command bar action reaches Gallery state and the status
/// label reports it.
#[test]
fn the_command_bar_action_is_reported() {
    let mut g = Gallery::new();
    assert!(g.dispatch_message(GalleryMessage::CommandBarAction(1)));
    assert_eq!(g.command_bar_last, Some(1));
    let entries = desktop_catalog::desktop_catalog_entries(g.command_bar_last);
    let (_, node) = entries.iter().find(|(n, _)| *n == "command_bar").unwrap();
    fn texts(n: &WidgetNode<GalleryMessage>, out: &mut Vec<String>) {
        if let WidgetNode::Label(l) = n {
            out.push(l.text.clone());
        }
        for c in n.children() {
            texts(c, out);
        }
    }
    let mut out = Vec::new();
    texts(node, &mut out);
    assert!(
        out.iter()
            .any(|t| t == "Command bar last action: Filter · 篩選"),
        "{out:?}"
    );
}

/// ROADMAP 128: the catalog backdrop paints the current theme's translucent
/// scrim over its whole rectangle, in light, dark and high contrast.
#[test]
fn the_catalog_backdrop_paints_the_current_themes_scrim() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    let mut alphas = vec![];
    for (pack, dark) in [
        ("windows11", false),
        ("windows11", true),
        ("high-contrast", true),
    ] {
        g.theme_pack = pack.to_string();
        g.dark = dark;
        g.scroll = 0.0;
        g.frame(context());
        let desc = g.description();
        let (layout, snapshot) = g.last_frame_layout.as_ref().unwrap();
        let (_, node) =
            overlay_preview::find_preview_node(&desc, layout, "catalog_backdrop_scrim_scrim")
                .expect("the backdrop's scrim is on the Overlay page");
        let r = *snapshot.get(node.id).unwrap();
        assert!(
            r.width > 100.0 && r.height > 50.0,
            "fills the preview: {r:?}"
        );
        g.scroll = (r.y - 200.0).clamp(0.0, g.max_scroll);
        let scene = g.frame(context());
        let scrim = acmeui_widgets::painter_bridge::theme_color(g.current_theme().colors.scrim);
        let top = r.y - g.scroll;
        let painted = scene.commands().iter().any(|command| {
            matches!(command, DrawCommand::Quad(q)
                if q.color == scrim
                    && (q.rect.origin.x.get() - r.x).abs() < 0.5
                    && (q.rect.origin.y.get() - top).abs() < 0.5
                    && (q.rect.size.width.get() - r.width).abs() < 0.5)
        });
        assert!(painted, "{pack} dark={dark}: no {scrim:?} quad over {r:?}");
        alphas.push(scrim.a);
    }
    assert!(alphas[0] < alphas[1] && alphas[1] < alphas[2], "{alphas:?}");
}

/// ROADMAP 130: the catalog's deleted and underlined text paint a line in
/// the text colour across the text, in light and dark.
#[test]
fn the_catalog_text_paints_strikethrough_and_underline() {
    let mut g = Gallery::new();
    g.selected_category = 1;
    for dark in [false, true] {
        g.dark = dark;
        g.scroll = 0.0;
        g.frame(context());
        let desc = g.description();
        let (layout, snapshot) = g.last_frame_layout.as_ref().unwrap();
        let (_, node) = overlay_preview::find_preview_node(&desc, layout, "catalog_text")
            .expect("the text entry is on the Foundations page");
        let r = *snapshot.get(node.id).unwrap();
        g.scroll = (r.y - 200.0).clamp(0.0, g.max_scroll);
        let scene = g.frame(context());
        let ink = acmeui_widgets::painter_bridge::theme_color(g.current_theme().colors.foreground);
        let top = r.y - g.scroll;
        let lines = scene
            .commands()
            .iter()
            .filter(|command| {
                matches!(command, DrawCommand::Quad(q)
                    if q.color == ink
                        && q.rect.size.height.get() <= 2.0
                        && q.rect.size.width.get() > 20.0
                        && (r.x..r.x + r.width).contains(&q.rect.origin.x.get())
                        && (top..top + r.height).contains(&q.rect.origin.y.get()))
            })
            .count();
        assert_eq!(lines, 2, "dark={dark}: one strikethrough and one underline");
    }
}

/// ROADMAP 131: the catalog's icon entry draws every Lucide icon as vector
/// strokes in the theme's foreground, inside the entry, in light and dark.
#[test]
fn the_catalog_icons_are_vector_strokes_in_the_foreground() {
    let mut g = Gallery::new();
    g.selected_category = 1;
    for dark in [false, true] {
        g.dark = dark;
        g.scroll = 0.0;
        g.frame(context());
        let desc = g.description();
        let (layout, snapshot) = g.last_frame_layout.as_ref().unwrap();
        let (_, node) = overlay_preview::find_preview_node(&desc, layout, "catalog_icon")
            .expect("the icon entry is on the Foundations page");
        let r = *snapshot.get(node.id).unwrap();
        g.scroll = (r.y - 200.0).clamp(0.0, g.max_scroll);
        let scene = g.frame(context());
        let ink = acmeui_widgets::painter_bridge::theme_color(g.current_theme().colors.foreground);
        let top = r.y - g.scroll;
        let inside = |x: f32, y: f32| {
            (r.x - 0.5..=r.x + r.width + 0.5).contains(&x)
                && (top - 0.5..=top + r.height + 0.5).contains(&y)
        };
        let meshes: Vec<_> = scene
            .commands()
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Mesh { triangles, color }
                    if triangles
                        .iter()
                        .flatten()
                        .any(|p| inside(p.x.get(), p.y.get())) =>
                {
                    Some((triangles, *color))
                }
                _ => None,
            })
            .collect();
        // Every icon but the ring-and-line ones draws at least one stroke mesh.
        assert!(meshes.len() >= 25, "dark={dark}: {} meshes", meshes.len());
        assert!(meshes.iter().all(|(_, color)| *color == ink), "dark={dark}");
        assert!(
            meshes
                .iter()
                .all(|(t, _)| t.iter().flatten().all(|p| inside(p.x.get(), p.y.get()))),
            "dark={dark}: strokes stay inside the entry"
        );
    }
}

/// ROADMAP 131: the command bar's buttons draw their Lucide icon in the
/// button's text colour before the label, through the real paint path.
#[test]
fn the_command_bar_buttons_draw_their_icons_before_the_label() {
    let mut g = Gallery::new();
    g.selected_category = 3;
    for dark in [false, true] {
        g.dark = dark;
        // The separator is item 2, so the third action is item 3.
        for index in [0, 1, 3] {
            g.scroll = 0.0;
            g.frame(context());
            let desc = g.description();
            let key = format!("catalog_command_bar_action_{index}");
            let (layout, snapshot) = g.last_frame_layout.as_ref().unwrap();
            let (widget, node) = overlay_preview::find_preview_node(&desc, layout, &key)
                .expect("the command bar is on the Layout page");
            let WidgetNode::Button(button) = widget else {
                panic!("{key} is a button");
            };
            assert!(button.leading_icon.is_some(), "{key}");
            let r = *snapshot.get(node.id).unwrap();
            let theme = g.current_theme();
            let ink = acmeui_widgets::painter_bridge::theme_color(
                button.resolve_style(&theme, Default::default()).foreground,
            );
            g.scroll = (r.y - 200.0).clamp(0.0, g.max_scroll);
            let scene = g.frame(context());
            let top = r.y - g.scroll;
            let inside = |x: f32, y: f32| {
                (r.x..=r.x + r.width).contains(&x) && (top..=top + r.height).contains(&y)
            };
            let icon_right = scene
                .commands()
                .iter()
                .filter_map(|command| match command {
                    DrawCommand::Mesh { triangles, color }
                        if *color == ink
                            && triangles
                                .iter()
                                .flatten()
                                .all(|p| inside(p.x.get(), p.y.get())) =>
                    {
                        triangles
                            .iter()
                            .flatten()
                            .map(|p| p.x.get())
                            .reduce(f32::max)
                    }
                    _ => None,
                })
                .reduce(f32::max)
                .unwrap_or_else(|| panic!("dark={dark}: {key} draws no icon"));
            let label_x = scene
                .commands()
                .iter()
                .find_map(|command| match command {
                    DrawCommand::Text(t) if inside(t.origin.x.get(), t.origin.y.get()) => {
                        Some(t.origin.x.get())
                    }
                    _ => None,
                })
                .expect("the label is painted");
            assert!(
                icon_right <= label_x,
                "dark={dark}: {key} icon ends at {icon_right}, label at {label_x}"
            );
        }
    }
}

/// ROADMAP 158: the catalog's markdown shows its inline text without the
/// markers.
#[test]
fn the_catalog_markdown_shows_inline_text_without_markers() {
    let entries = desktop_catalog::desktop_catalog_entries(None);
    let (_, node) = entries.iter().find(|(n, _)| *n == "markdown_view").unwrap();
    fn texts(n: &WidgetNode<GalleryMessage>, out: &mut Vec<String>) {
        if let WidgetNode::Label(l) = n
            && !l.decorative
        {
            out.push(l.text.clone());
        }
        for c in n.children() {
            texts(c, out);
        }
    }
    let mut out = Vec::new();
    texts(node, &mut out);
    assert_eq!(
        out,
        [
            "Notes · 筆記",
            "Ships today, see the guide.",
            "One cmd",
            "Two",
            "Quoted · 引言"
        ]
    );
}
