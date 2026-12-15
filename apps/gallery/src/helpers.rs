//! Standalone helper functions for the Gallery — no `Gallery` struct dependency.
//!
//! All functions in this file are pure (no `&self` or `&mut self`), taking only
//! the explicit state they need. This makes them testable and reusable.

use acmeui_widgets::{
    ButtonVariant, WidgetNode, button, column, label, label_builder, label_with_size, row,
    separator,
};

use crate::types::*;

/// Default 9-section list for component pages.
pub fn standard_component_sections() -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    vec![
        ("Anatomy", anatomy_diagram()),
        ("Variants", variants_demo()),
        ("Sizes", sizes_demo()),
        ("Light / Dark", light_dark_demo()),
        ("Density", density_demo()),
        ("Keyboard Behavior", keyboard_behavior()),
        ("Accessibility Properties", accessibility_props()),
        ("Long Traditional Chinese Text", long_text_section()),
        ("Screenshot Mode", screenshot_info()),
    ]
}

/// The drawn diagram is decorative; screen readers hear one sentence instead
/// of box-drawing characters. The sentence has font size 0, so it is not
/// painted and takes no layout space.
pub(crate) fn anatomy_diagram() -> WidgetNode<GalleryMessage> {
    let drawn = |text: &str| label_builder(text).decorative().build();
    column()
        .gap(8.0)
        .child(
            label_builder(
                "Component anatomy: a container or root holds a label or content and its children.",
            )
            .font_size(0.0)
            .build(),
        )
        .child(drawn("── Component Anatomy ──"))
        .child(drawn("┌─────────────────────┐"))
        .child(drawn("│  Container / Root   │"))
        .child(drawn("│  ├─ Label / Content  │"))
        .child(drawn("│  └─ (children...)    │"))
        .child(drawn("└─────────────────────┘"))
        .build()
}

fn variants_demo() -> WidgetNode<GalleryMessage> {
    row()
        .gap(8.0)
        .child(
            button("v_primary", "Primary")
                .primary()
                .on_click(GalleryMessage::DpiInfo),
        )
        .child(button("v_secondary", "Secondary").on_click(GalleryMessage::DpiInfo))
        .child(
            button("v_ghost", "Ghost")
                .variant(ButtonVariant::Ghost)
                .on_click(GalleryMessage::DpiInfo),
        )
        .child(
            button("v_danger", "Danger")
                .variant(ButtonVariant::Danger)
                .on_click(GalleryMessage::DpiInfo),
        )
        .build()
}

fn sizes_demo() -> WidgetNode<GalleryMessage> {
    column()
        .gap(10.0)
        .child(label("XS  ·  S  ·  M  ·  L  ·  XL"))
        .child(
            row()
                .gap(8.0)
                .child(label("[XS btn]"))
                .child(label("[S btn]"))
                .child(label("[M btn — default]"))
                .child(label("[L btn]"))
                .child(label("[XL btn]"))
                .build(),
        )
        .build()
}

fn light_dark_demo() -> WidgetNode<GalleryMessage> {
    row()
        .gap(16.0)
        .child(
            column()
                .gap(8.0)
                .child(label_with_size("☀ Light", 16.0))
                .child(label("Component in light theme"))
                .build(),
        )
        .child(
            column()
                .gap(8.0)
                .child(label_with_size("🌙 Dark", 16.0))
                .child(label("Component in dark theme"))
                .build(),
        )
        .build()
}

pub fn density_demo() -> WidgetNode<GalleryMessage> {
    column()
        .gap(8.0)
        .child(label("Compact (0.75×) vs Comfortable (1.0×)"))
        .child(label("Toggle via toolbar button above."))
        .build()
}

fn keyboard_behavior() -> WidgetNode<GalleryMessage> {
    column()
        .gap(8.0)
        .child(label("Space  ·  Activate focused widget"))
        .child(label("Enter  ·  Submit / Confirm"))
        .child(label("Tab    ·  Move focus forward"))
        .child(label("⇧+Tab ·  Move focus backward"))
        .child(label("Esc    ·  Dismiss overlay / cancel"))
        .build()
}

fn accessibility_props() -> WidgetNode<GalleryMessage> {
    column()
        .gap(8.0)
        .child(label(
            "role=\"button\"  ·  aria-label=\"...\"  ·  tabindex=\"0\"",
        ))
        .child(label("aria-disabled  ·  aria-expanded  ·  aria-controls"))
        .child(label(
            "Focus ring visible  ·  Screen‑reader labels via AccessKit",
        ))
        .build()
}

pub fn long_text_section() -> WidgetNode<GalleryMessage> {
    column()
        .gap(8.0)
        .child(label_with_size("Long Traditional Chinese string:", 14.0))
        .child(label_with_size(LONG_CHINESE_TEXT, 14.0))
        .build()
}

fn screenshot_info() -> WidgetNode<GalleryMessage> {
    column()
        .gap(8.0)
        .child(label("Screenshot sizes: 1280×800 · 1024×700 · 800×600"))
        .child(label("Toggle theme & density via toolbar before capture."))
        .build()
}

// ── Small Template Helpers ─────────────────────────────────────────────────

/// Key–value info row.
pub fn sf(label: &str, value: &str) -> WidgetNode<GalleryMessage> {
    row()
        .gap(8.0)
        .child(label_with_size(label, 14.0))
        .child(label_with_size(value, 14.0))
        .build()
}

/// KPI metric card with value and title.
pub fn kpi_card(value: &str, title: &str) -> WidgetNode<GalleryMessage> {
    column()
        .gap(6.0)
        .padding(16.0)
        .child(label_with_size(value, 22.0))
        .child(label(title))
        .build()
}

/// Reusable widget that renders a text block for long‑string handling.
#[allow(dead_code)]
pub fn long_text_widget(text: &str) -> WidgetNode<GalleryMessage> {
    label_with_size(text, 14.0)
}

// ── Widget Tree Builders ────────────────────────────────────────────────────

/// Build the sidebar widget: title + category buttons.
pub fn build_sidebar(selected_category: usize) -> WidgetNode<GalleryMessage> {
    let mut col = column::<GalleryMessage>()
        .key("sidebar")
        .gap(4.0)
        .padding(12.0);
    col = col.child(label_with_size("AcmeUI", 18.0));
    col = col.child(separator());
    for (i, cat) in CATEGORIES.iter().enumerate() {
        let mut btn = button::<GalleryMessage>(format!("category:{i}"), cat.name);
        if i == selected_category {
            btn = btn.primary();
        }
        col = col.child(btn.on_click(GalleryMessage::SelectCategory(i)));
    }
    col.build()
}

/// Build the toolbar widget: theme / density / focus toggle buttons.
pub fn build_toolbar(
    dark: bool,
    density_label: &'static str,
    show_focus_rings: bool,
) -> WidgetNode<GalleryMessage> {
    row()
        .key("toolbar")
        .gap(8.0)
        .padding(8.0)
        .child(
            button("theme_btn", if dark { "☀ Light" } else { "🌙 Dark" })
                .on_click(GalleryMessage::ToggleTheme),
        )
        .child(button("density_btn", density_label).on_click(GalleryMessage::ToggleDensity))
        .child(
            button(
                "focus_btn",
                if show_focus_rings {
                    "Focus ✓"
                } else {
                    "Focus ✗"
                },
            )
            .on_click(GalleryMessage::ToggleFocusRings),
        )
        .build()
}

// ── Tree State Helpers ──────────────────────────────────────────────────────

/// Check whether a tree node `key` is expanded in the `bitmask`.
pub fn tree_is_expanded(bitmask: u32, key: &str) -> bool {
    TREE_EXPAND_KEYS
        .iter()
        .position(|&k| k == key)
        .is_some_and(|i| bitmask & (1u32 << i) != 0)
}

/// Set expansion state for a tree node — returns updated bitmask.
pub fn tree_set_expanded(bitmask: u32, key: &str, expanded: bool) -> u32 {
    let Some(i) = TREE_EXPAND_KEYS.iter().position(|&k| k == key) else {
        return bitmask;
    };
    if expanded {
        bitmask | (1u32 << i)
    } else {
        bitmask & !(1u32 << i)
    }
}

/// Toggle expansion of a tree node — returns updated bitmask.
pub fn tree_toggle_expanded(bitmask: u32, key: &str) -> u32 {
    TREE_EXPAND_KEYS
        .iter()
        .position(|&k| k == key)
        .map(|i| bitmask ^ (1u32 << i))
        .unwrap_or(bitmask)
}

/// Compute the maximum scroll offset for the virtual list page.
pub fn vlist_max_scroll() -> f32 {
    (VLIST_ITEM_COUNT as f32 * VLIST_ITEM_HEIGHT - VLIST_VIEWPORT_H).max(0.0)
}

// ── Existing helpers below ──────────────────────────────────────────────────

/// Apply density scale factor to a base spacing value.
pub fn spacing(density: Density, base: f32) -> f32 {
    base * density.spacing_scale()
}

/// Static-ish table cell text for original row `i`, column `col`.
pub fn table_cell_text(row: usize, col: usize) -> String {
    const OWNERS: &[&str] = &["Ada", "Lin", "Sam", "Mei", "Kai", "Zoe"];
    const STATUSES: &[&str] = &["Active", "Draft", "Review", "Done", "Blocked"];
    match col {
        0 => format!("Project {row:02}"),
        1 => STATUSES[row % STATUSES.len()].to_string(),
        2 => OWNERS[row % OWNERS.len()].to_string(),
        _ => format!("2026-0{}-{:02}", (row % 9) + 1, (row % 28) + 1),
    }
}

pub fn table_row_cells(row: usize) -> [String; 4] {
    [
        table_cell_text(row, 0),
        table_cell_text(row, 1),
        table_cell_text(row, 2),
        table_cell_text(row, 3),
    ]
}

/// Display order of original row indices under the current sort.
pub fn table_display_order(sort_col: Option<usize>, sort_asc: bool) -> Vec<usize> {
    let mut order: Vec<usize> = (0..TABLE_ROW_COUNT).collect();
    if let Some(col) = sort_col {
        order.sort_by(|&a, &b| {
            let cmp = table_cell_text(a, col).cmp(&table_cell_text(b, col));
            if sort_asc { cmp } else { cmp.reverse() }
        });
    }
    order
}

#[cfg(test)]
mod anatomy_tests {
    use super::*;
    use acmeui_core::NodeId;
    use acmeui_layout::LayoutEngine;

    #[test]
    fn the_anatomy_diagram_reads_as_one_sentence() {
        let diagram = anatomy_diagram();
        let layout = diagram.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new()
            .compute(&layout, (600.0, 400.0))
            .expect("layout");
        let nodes = acmeui_accessibility::build_tree_update(&diagram, &snapshot, None, None).nodes;
        let texts: Vec<String> = nodes
            .iter()
            .filter(|(_, node)| node.role() == accesskit::Role::Label)
            .filter_map(|(_, node)| node.value().map(str::to_owned))
            .collect();
        assert_eq!(texts.len(), 1, "{texts:?}");
        assert!(texts[0].starts_with("Component anatomy:"));
        assert!(!texts[0].contains(['┌', '│', '─']));
        // The hidden sentence takes no space: the first drawn line starts at 0.
        let first_drawn = snapshot.get(layout.children[1].id).expect("rect");
        assert_eq!(first_drawn.y, 0.0);
    }
}
