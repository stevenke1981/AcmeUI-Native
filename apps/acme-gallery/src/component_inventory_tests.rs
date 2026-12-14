//! ROADMAP 112: an inventory of `acme-ui` public constructors that the Gallery
//! does not call yet. Adding a component without Gallery evidence, or
//! removing one the Gallery shows, fails until this list is updated, so the
//! gap only shrinks deliberately.
use std::path::{Path, PathBuf};

/// `acme-ui` constructors with no call in `apps/acme-gallery/src`. Matching
/// is by name, so `inputs::form_field` counts as shown through the
/// same-named `layout::form_field`; `.name(` method calls do not count.
const NOT_YET_IN_GALLERY: &[&str] = &[
    "browser/audio_player::audio_player",
    "browser/carousel::carousel",
    "browser/carousel::carousel_slide",
    "browser/code_viewer::code_viewer",
    "browser/document_viewer::document_viewer",
    "browser/embed::embed",
    "browser/lightbox::lightbox",
    "browser/map_view::map_view",
    "browser/media_grid::media_grid",
    "browser/pdf_viewer::pdf_viewer",
    "browser/rich_text::rich_text",
    "browser/url_preview::url_preview",
    "browser/video_player::video_player",
    "browser/web_frame::web_frame",
    "browser/web_preview::web_preview",
    "browser/zoom_view::zoom_view",
    "desktop/command_bar::command_bar",
    "desktop/dock::dock",
    "desktop/dock::dock_panel",
    "desktop/image_view::image_view",
    "desktop/markdown_view::markdown_view",
    "desktop/menubar::menubar",
    "desktop/navigation_view::navigation_view",
    "desktop/property_grid::property_grid",
    "desktop/resize_handle::resize_handle",
    "desktop/status_tray::status_tray",
    "desktop/taskbar::taskbar",
    "desktop/title_bar::title_bar",
    "desktop/window_controls::window_controls",
    "foundations/watermark::watermark",
    "inputs/autocomplete::autocomplete",
    "inputs/autocomplete::autocomplete_option",
    "inputs/button_group::button_group",
    "inputs/cascader::cascader",
    "inputs/cascader::cascader_option",
    "inputs/mentions::mentions",
    "inputs/multi_select::multi_select",
    "inputs/multi_select::multi_select_option",
    "inputs/transfer::transfer",
    "inputs/transfer::transfer_item",
    "inputs/tree_select::tree_select",
    "inputs/tree_select::tree_select_node",
    "layout/resizable::resizable",
    "layout/section::section",
    "lib::default_theme",
    "lib::resolve_tone",
    "lib::tone_color",
    "mobile/bottom_nav::bottom_nav",
    "mobile/bottom_nav::bottom_nav_item",
    "mobile/bottom_sheet::bottom_sheet",
    "mobile/pull_to_refresh::pull_to_refresh",
    "mobile/search_bar::search_bar",
    "native::native_button",
    "native::native_button_for",
    "native::native_layout_context",
    "native::native_theme",
    "overlay/backdrop::backdrop",
    "overlay/command_palette::command_palette",
    "overlay/confirm_dialog::confirm_dialog",
    "overlay/hover_card::hover_card",
    "template::default_template",
    "template::native_template",
    "template::native_template_for",
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("readable source dir") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Names of top-level `pub fn` items in a source file.
fn public_constructors(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| line.strip_prefix("pub fn "))
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect()
        })
        .collect()
}

/// Whether `source` calls `name(` or `name::<` as a whole identifier, as a
/// free function: a `.name(` method call (such as `form_message().text(..)`)
/// does not count as showing the `name` constructor.
fn calls(source: &str, name: &str) -> bool {
    source.match_indices(name).any(|(at, _)| {
        let before = source[..at].chars().next_back();
        let after = &source[at + name.len()..];
        !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
            && (after.starts_with('(') || after.starts_with("::<"))
    })
}

/// ROADMAP 115: placeholder constructors (module doc starts `Placeholder:`)
/// that the Gallery does not show. They are kept apart from
/// `NOT_YET_IN_GALLERY` because they draw no real component yet.
const PLACEHOLDERS_NOT_SHOWN: &[&str] = &[
    "charts/box_plot::box_plot",
    "charts/bubble_chart::bubble_chart",
    "charts/candlestick_chart::candlestick_chart",
    "charts/funnel_chart::funnel_chart",
    "charts/heatmap::heatmap",
    "charts/histogram::histogram",
    "charts/parallel_coordinates::parallel_coordinates",
    "charts/radar_chart::radar_chart",
    "charts/radial_bar::radial_bar",
    "charts/timeline_chart::timeline_chart",
    "charts/treemap::treemap",
    "charts/waterfall::waterfall",
];

/// The first line of a source file's `//!` module doc.
fn module_doc(source: &str) -> &str {
    source
        .lines()
        .find_map(|line| line.strip_prefix("//!"))
        .unwrap_or("")
        .trim()
}

/// ROADMAP 115: every placeholder constructor is either listed as not shown
/// or shown under a "placeholder" caption, and every listed placeholder is
/// still a placeholder.
#[test]
fn placeholders_are_listed_or_captioned_as_placeholders() {
    let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/acme-ui/src");
    let mut files = Vec::new();
    rust_files(&ui, &mut files);
    let captioned: Vec<&str> = super::foundations_catalog::PLACEHOLDER_ENTRIES
        .iter()
        .map(|(name, _)| *name)
        .collect();
    let mut unmarked = Vec::new();
    let mut seen = Vec::new();
    for file in &files {
        let source = std::fs::read_to_string(file).expect("acme-ui source");
        if !module_doc(&source).starts_with("Placeholder:") {
            continue;
        }
        let module = file
            .strip_prefix(&ui)
            .unwrap()
            .with_extension("")
            .to_string_lossy()
            .replace('\\', "/");
        for name in public_constructors(&source) {
            let entry = format!("{module}::{name}");
            if !PLACEHOLDERS_NOT_SHOWN.contains(&entry.as_str())
                && !captioned.contains(&name.as_str())
            {
                unmarked.push(entry.clone());
            }
            seen.push(entry);
        }
    }
    assert!(
        unmarked.is_empty(),
        "placeholders shown without a placeholder caption: {unmarked:?}"
    );
    for listed in PLACEHOLDERS_NOT_SHOWN {
        assert!(
            seen.iter().any(|s| s == listed),
            "{listed} is no longer a placeholder"
        );
    }
}

#[test]
fn the_gallery_inventory_matches_the_known_gaps() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut gallery = Vec::new();
    rust_files(&root.join("src"), &mut gallery);
    let gallery: String = gallery
        .iter()
        .filter(|p| !p.to_string_lossy().ends_with("_tests.rs"))
        .map(|p| std::fs::read_to_string(p).expect("gallery source"))
        .collect();

    let ui = root.join("../../crates/acme-ui/src");
    let mut files = Vec::new();
    rust_files(&ui, &mut files);
    let mut missing = Vec::new();
    for file in &files {
        let source = std::fs::read_to_string(file).expect("acme-ui source");
        let module = file
            .strip_prefix(&ui)
            .unwrap()
            .with_extension("")
            .to_string_lossy()
            .replace('\\', "/");
        for name in public_constructors(&source) {
            if !calls(&gallery, &name) {
                missing.push(format!("{module}::{name}"));
            }
        }
    }
    missing.sort();
    let mut known: Vec<String> = NOT_YET_IN_GALLERY
        .iter()
        .chain(PLACEHOLDERS_NOT_SHOWN)
        .map(|s| s.to_string())
        .collect();
    known.sort();
    let newly_shown: Vec<_> = known.iter().filter(|k| !missing.contains(k)).collect();
    let newly_missing: Vec<_> = missing.iter().filter(|m| !known.contains(m)).collect();
    assert!(
        newly_shown.is_empty() && newly_missing.is_empty(),
        "now in the Gallery (remove from NOT_YET_IN_GALLERY): {newly_shown:?}\n\
         not in the Gallery (show it, or list it): {newly_missing:?}\n\
         total missing: {}",
        missing.len()
    );
}
