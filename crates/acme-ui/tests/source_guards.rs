//! Source-scan guards that do not depend on cargo features: files are read
//! with `include_str!`, so they compile and run under any feature set.

/// Production portion of a source file: everything before the trailing test
/// module. Cutting at the module (not at the first `#[cfg(test)]`) keeps code
/// that follows a test-only helper in scope.
fn production(source: &str) -> &str {
    let cut = [
        "#[cfg(test)]\nmod ",
        "#[cfg(test)]\r\nmod ",
        "#[cfg(test)]\n#[path",
        "#[cfg(test)]\r\n#[path",
    ]
    .iter()
    .filter_map(|marker| source.find(marker))
    .min()
    .unwrap_or(source.len());
    &source[..cut]
}

/// First contiguous block of `//!` lines, joined with newlines.
fn module_doc(source: &str) -> String {
    source
        .lines()
        .take_while(|l| l.trim_start().starts_with("//!"))
        .map(|l| l.trim_start().trim_start_matches("//!").trim())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn muted_labels_use_theme_tokens_not_color_literals() {
    let files = [
        (
            "browser/image_gallery.rs",
            include_str!("../src/browser/image_gallery.rs"),
        ),
        (
            "foundations/hero.rs",
            include_str!("../src/foundations/hero.rs"),
        ),
        (
            "foundations/watermark.rs",
            include_str!("../src/foundations/watermark.rs"),
        ),
        (
            "layout/section.rs",
            include_str!("../src/layout/section.rs"),
        ),
        (
            "mobile/action_sheet.rs",
            include_str!("../src/mobile/action_sheet.rs"),
        ),
    ];
    for (name, source) in files {
        let prod = production(source);
        for forbidden in [
            "rgb(",
            "rgba(",
            "rgb8(",
            "rgba8(",
            "Color::new(",
            "ThemeColor {",
            "from_hex",
        ] {
            assert!(
                !prod.contains(forbidden),
                "{name}: production code contains `{forbidden}`; use a ColorToken"
            );
        }
    }
}

/// Every placeholder component must say so in its module doc. Adding a new
/// stub without the marker is a visible decision: add it to this list too.
#[test]
fn placeholder_components_declare_placeholder_in_module_doc() {
    let files = [
        (
            "inputs/textarea.rs",
            include_str!("../src/inputs/textarea.rs"),
        ),
        (
            "browser/audio_player.rs",
            include_str!("../src/browser/audio_player.rs"),
        ),
        (
            "browser/code_viewer.rs",
            include_str!("../src/browser/code_viewer.rs"),
        ),
        (
            "browser/document_viewer.rs",
            include_str!("../src/browser/document_viewer.rs"),
        ),
        ("browser/embed.rs", include_str!("../src/browser/embed.rs")),
        (
            "browser/map_view.rs",
            include_str!("../src/browser/map_view.rs"),
        ),
        (
            "browser/media_grid.rs",
            include_str!("../src/browser/media_grid.rs"),
        ),
        (
            "browser/pdf_viewer.rs",
            include_str!("../src/browser/pdf_viewer.rs"),
        ),
        (
            "browser/rich_text.rs",
            include_str!("../src/browser/rich_text.rs"),
        ),
        (
            "browser/url_preview.rs",
            include_str!("../src/browser/url_preview.rs"),
        ),
        (
            "browser/video_player.rs",
            include_str!("../src/browser/video_player.rs"),
        ),
        (
            "browser/web_frame.rs",
            include_str!("../src/browser/web_frame.rs"),
        ),
        (
            "browser/web_preview.rs",
            include_str!("../src/browser/web_preview.rs"),
        ),
        (
            "charts/box_plot.rs",
            include_str!("../src/charts/box_plot.rs"),
        ),
        (
            "charts/bubble_chart.rs",
            include_str!("../src/charts/bubble_chart.rs"),
        ),
        (
            "charts/candlestick_chart.rs",
            include_str!("../src/charts/candlestick_chart.rs"),
        ),
        (
            "charts/funnel_chart.rs",
            include_str!("../src/charts/funnel_chart.rs"),
        ),
        (
            "charts/heatmap.rs",
            include_str!("../src/charts/heatmap.rs"),
        ),
        (
            "charts/histogram.rs",
            include_str!("../src/charts/histogram.rs"),
        ),
        (
            "charts/parallel_coordinates.rs",
            include_str!("../src/charts/parallel_coordinates.rs"),
        ),
        (
            "charts/radar_chart.rs",
            include_str!("../src/charts/radar_chart.rs"),
        ),
        (
            "charts/radial_bar.rs",
            include_str!("../src/charts/radial_bar.rs"),
        ),
        (
            "charts/timeline_chart.rs",
            include_str!("../src/charts/timeline_chart.rs"),
        ),
        (
            "charts/treemap.rs",
            include_str!("../src/charts/treemap.rs"),
        ),
        (
            "charts/waterfall.rs",
            include_str!("../src/charts/waterfall.rs"),
        ),
    ];
    for (name, source) in files {
        let doc = module_doc(source);
        assert!(
            doc.starts_with("Placeholder:"),
            "{name}: module doc must start with `Placeholder:`, got {doc:?}"
        );
    }
}

#[cfg(feature = "foundations")]
#[test]
fn hero_subtitle_uses_muted_foreground_token() {
    use acmeui_ui::style::ColorToken;
    use acmeui_ui::{WidgetNode, foundations::hero};

    let node: WidgetNode<()> = hero("h", "Title").subtitle("Sub").build();
    let WidgetNode::Card(card) = &node else {
        panic!("expected Card")
    };
    let WidgetNode::Column(col) = &card.children[0] else {
        panic!("expected Column")
    };
    assert_eq!(col.children.len(), 2);
    let WidgetNode::Label(sub) = &col.children[1] else {
        panic!("expected subtitle Label")
    };
    assert_eq!(sub.style.text_color, Some(ColorToken::MutedForeground));
    assert_eq!(sub.color, None, "no literal colour override");
}

#[cfg(feature = "layout")]
#[test]
fn section_description_uses_muted_foreground_token() {
    use acmeui_ui::style::ColorToken;
    use acmeui_ui::{WidgetNode, layout::section};

    fn walk(node: &WidgetNode<()>, found: &mut bool) {
        match node {
            WidgetNode::Label(l) if l.text == "Desc" => {
                assert_eq!(l.style.text_color, Some(ColorToken::MutedForeground));
                assert_eq!(l.color, None);
                *found = true;
            }
            WidgetNode::Card(c) => c.children.iter().for_each(|n| walk(n, found)),
            WidgetNode::Column(c) => c.children.iter().for_each(|n| walk(n, found)),
            WidgetNode::Row(c) => c.children.iter().for_each(|n| walk(n, found)),
            _ => {}
        }
    }
    let node: WidgetNode<()> = section("s", "Title").description("Desc").build();
    let mut found = false;
    walk(&node, &mut found);
    assert!(found, "description label not found");
}

/// ROADMAP 106: these components colour their text with theme tokens, so the
/// active theme (dark, high contrast, any pack) applies. A hard-coded
/// `Theme::light()` would paint light-theme colours in every theme.
#[test]
fn token_coloured_components_do_not_read_the_light_theme() {
    let files = [
        (
            "foundations/drag_region.rs",
            include_str!("../src/foundations/drag_region.rs"),
        ),
        (
            "foundations/diff_viewer.rs",
            include_str!("../src/foundations/diff_viewer.rs"),
        ),
        (
            "foundations/link.rs",
            include_str!("../src/foundations/link.rs"),
        ),
        (
            "mobile/search_bar.rs",
            include_str!("../src/mobile/search_bar.rs"),
        ),
        (
            "foundations/focus_ring.rs",
            include_str!("../src/foundations/focus_ring.rs"),
        ),
        (
            "layout/page_header.rs",
            include_str!("../src/layout/page_header.rs"),
        ),
    ];
    for (name, source) in files {
        let prod = production(source);
        assert!(
            !prod.contains("Theme::light()") || only_shape_and_size(prod),
            "{name}: production code reads Theme::light(); use a ColorToken"
        );
        assert!(
            !prod.contains(".color(") && !prod.contains(".background_color("),
            "{name}: production code sets a fixed colour; use text_color or bg with a ColorToken"
        );
    }
}

/// The light theme may still supply corner radii and type sizes, which are
/// shape and size values rather than colours; nothing else may come from it.
fn only_shape_and_size(prod: &str) -> bool {
    prod.matches("theme.").count()
        == prod.matches("theme.radii.").count() + prod.matches("theme.typography.").count()
}
