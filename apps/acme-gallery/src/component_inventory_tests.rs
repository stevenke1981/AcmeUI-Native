//! ROADMAP 112: an inventory of `acmeui-ui` public constructors that the Gallery
//! does not call yet. Adding a component without Gallery evidence, or
//! removing one the Gallery shows, fails until this list is updated, so the
//! gap only shrinks deliberately.
use std::path::{Path, PathBuf};

/// `acmeui-ui` constructors with no call in `apps/acme-gallery/src`. Matching
/// is by name, so `inputs::form_field` counts as shown through the
/// same-named `layout::form_field`; `.name(` method calls do not count.
const NOT_YET_IN_GALLERY: &[&str] = &[
    // ROADMAP 129: the Gallery shows the default watermark, which follows the theme.
    "foundations/watermark::watermark_with_theme",
    "lib::default_theme",
    "lib::resolve_tone",
    "lib::tone_color",
    "native::native_layout_context",
    "native::native_theme",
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
    "browser/audio_player::audio_player",
    "browser/code_viewer::code_viewer",
    "browser/document_viewer::document_viewer",
    "browser/embed::embed",
    "browser/map_view::map_view",
    "browser/media_grid::media_grid",
    "browser/pdf_viewer::pdf_viewer",
    "browser/rich_text::rich_text",
    "browser/url_preview::url_preview",
    "browser/video_player::video_player",
    "browser/web_frame::web_frame",
    "browser/web_preview::web_preview",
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

/// ROADMAP 133: the 24 placeholders are experimental (owner decision,
/// 2026-12-15). Each module doc and constructor doc says so, and the SDK
/// guide lists exactly these, by module, as outside the 0.3.0 promise.
#[test]
fn the_placeholders_are_marked_experimental_and_listed_in_the_sdk_guide() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let marker = "**Experimental:** outside the 0.3.0 compatibility promise";
    let mut listed = Vec::new();
    for entry in PLACEHOLDERS_NOT_SHOWN {
        let (module, name) = entry.split_once("::").expect("module::name");
        let path = root.join("crates/acme-ui/src").join(format!("{module}.rs"));
        let source = std::fs::read_to_string(&path).expect("placeholder source");
        let module_doc: String = source
            .lines()
            .take_while(|l| l.starts_with("//!"))
            .map(|l| l.trim_start_matches("//!").trim())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(module_doc.contains(marker), "{entry}: module doc");
        let lines: Vec<&str> = source.lines().collect();
        let at = lines
            .iter()
            .position(|l| l.starts_with(&format!("pub fn {name}<")))
            .unwrap_or_else(|| panic!("{entry}: constructor"));
        let doc: String = lines[..at]
            .iter()
            .rev()
            .take_while(|l| l.starts_with("///") || l.starts_with("#["))
            .map(|l| l.trim_start_matches("///").trim())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(doc.contains(marker), "{entry}: constructor doc");
        let group = module.split('/').next().expect("group");
        listed.push(format!("{group}:{name}"));
    }
    let guide = std::fs::read_to_string(root.join("docs/guides/SDK_GUIDE.md")).expect("guide");
    let start = guide
        .find("<!-- experimental-components:start -->")
        .expect("start marker");
    let end = guide
        .find("<!-- experimental-components:end -->")
        .expect("end marker");
    let mut in_guide = Vec::new();
    for line in guide[start..end].lines().filter(|l| l.starts_with("- `")) {
        let (group, names) = line[3..].split_once("`: ").expect("- `group`: names");
        for name in names.split(", ") {
            in_guide.push(format!("{group}:{}", name.trim_matches('`')));
        }
    }
    listed.sort();
    in_guide.sort();
    assert_eq!(
        in_guide, listed,
        "the SDK guide lists exactly the experimental components"
    );
    assert_eq!(listed.len(), 24);
}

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
        let source = std::fs::read_to_string(file).expect("acmeui-ui source");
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
        let source = std::fs::read_to_string(file).expect("acmeui-ui source");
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

/// ROADMAP 125 (D2): every workspace library crate is named `acmeui-*`, and
/// no dependency key goes back to the old `acme-*` names.
#[test]
fn every_library_crate_is_named_acmeui() {
    let manifest = include_str!("../../../Cargo.toml");
    let deps: Vec<&str> = manifest
        .lines()
        .filter(|line| line.contains("path = \"crates/"))
        .map(|line| line.split('=').next().unwrap().trim())
        .collect();
    assert_eq!(deps.len(), 14, "{deps:?}");
    assert!(
        deps.iter().all(|name| name.starts_with("acmeui-")),
        "{deps:?}"
    );
}
