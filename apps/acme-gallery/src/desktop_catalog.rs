//! ROADMAP 118: desktop components from `acme_ui::desktop` that had no
//! Gallery evidence, shown on the Layout page as static previews through
//! [`super::foundations_catalog::catalog`]. Left out: `status_tray` (its
//! foreground is an open owner decision) and `command_bar` (every action
//! needs a message).
use super::*;
use acme_ui::desktop::{
    Orientation, TaskbarItem, dock, dock_panel, image_view, markdown_view, menubar,
    navigation_view, property_grid, resize_handle, taskbar, title_bar, window_controls,
};

/// The desktop catalog entries in display order: (name, node).
pub(super) fn desktop_catalog_entries() -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    vec![
        (
            "title_bar",
            title_bar("catalog_title_bar_view", "Untitled — Notes · 筆記").into(),
        ),
        (
            "window_controls",
            window_controls("catalog_window_controls_view").into(),
        ),
        (
            "menubar",
            menubar("catalog_menubar_view")
                .menu("File")
                .menu("Edit")
                .menu("View")
                .into(),
        ),
        (
            "dock",
            dock("catalog_dock_view")
                .panel(dock_panel("catalog_dock_files", "Files · 檔案").child(label("src/main.rs")))
                .panel(dock_panel("catalog_dock_outline", "Outline").child(label("fn main")))
                .active_index(0)
                .into(),
        ),
        (
            "navigation_view",
            navigation_view("catalog_nav_view")
                .sidebar(label("Library · 媒體庫"))
                .content(label("Recently played"))
                .sidebar_width(140.0)
                .into(),
        ),
        (
            "property_grid",
            property_grid("catalog_property_view")
                .item("Width", "1280")
                .item("Height", "720")
                .alternating_rows(true)
                .into(),
        ),
        (
            "markdown_view",
            markdown_view(
                "catalog_markdown_view",
                "# Notes · 筆記\n\nShips today.\n\n- One\n- Two\n\n> Quoted · 引言",
            )
            .into(),
        ),
        (
            "image_view",
            image_view("catalog_image_view", "Harbour photo")
                .width(160.0)
                .height(90.0)
                .description("Keelung harbour at dusk")
                .into(),
        ),
        (
            "resize_handle",
            row()
                .gap(4.0)
                .child(label("Left pane"))
                .child(resize_handle::<GalleryMessage>(
                    "catalog_resize_view",
                    Orientation::Horizontal,
                ))
                .child(label("Right pane"))
                .build(),
        ),
        (
            "taskbar",
            taskbar("catalog_taskbar_view")
                .item(TaskbarItem::new("Notes").active(true))
                .item(TaskbarItem::new("Mail"))
                .build(),
        ),
    ]
}

pub(super) fn desktop_catalog() -> WidgetNode<GalleryMessage> {
    super::foundations_catalog::catalog("desktop_catalog", desktop_catalog_entries())
}
