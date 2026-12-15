//! ROADMAP 118: desktop components from `acmeui_ui::desktop` that had no
//! Gallery evidence, shown on the Layout page as static previews through
//! [`super::foundations_catalog::catalog`]. Left out: `status_tray` (its
//! foreground is an open owner decision). ROADMAP 122 adds `command_bar`,
//! whose actions report to Gallery state.
use super::*;
use acmeui_ui::desktop::{
    Orientation, StatusIndicator, TaskbarItem, command_bar, dock, dock_panel, image_view,
    markdown_view, menubar, navigation_view, property_grid, resize_handle, status_tray, taskbar,
    title_bar, window_controls,
};
use acmeui_ui::{IconName, Tone};

/// The desktop catalog entries in display order: (name, node).
/// The labels of the command bar actions, in order.
pub(super) const COMMAND_BAR_ACTIONS: [&str; 3] = ["Find · 尋找", "Filter · 篩選", "Save · 儲存"];

/// The text that reports the last command bar action.
pub(super) fn command_bar_status(last: Option<usize>) -> String {
    match last {
        Some(index) => format!("Command bar last action: {}", COMMAND_BAR_ACTIONS[index]),
        None => "Command bar last action: none".to_string(),
    }
}

/// The desktop catalog entries in display order: (name, node).
/// `command_bar_last` is the index of the last command bar action.
pub(super) fn desktop_catalog_entries(
    command_bar_last: Option<usize>,
) -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    let bar: WidgetNode<GalleryMessage> = command_bar()
        .id("catalog_command_bar")
        .search_placeholder("Search commands · 搜尋指令")
        .action(
            IconName::Search,
            COMMAND_BAR_ACTIONS[0],
            GalleryMessage::CommandBarAction(0),
        )
        .action(
            IconName::Filter,
            COMMAND_BAR_ACTIONS[1],
            GalleryMessage::CommandBarAction(1),
        )
        .separator()
        .action(
            IconName::Save,
            COMMAND_BAR_ACTIONS[2],
            GalleryMessage::CommandBarAction(2),
        )
        .into();
    vec![
        (
            "command_bar",
            column()
                .gap(4.0)
                .child(bar)
                .child(label(command_bar_status(command_bar_last)))
                .build(),
        ),
        (
            // ROADMAP 128: theme fill and foreground tokens per tone.
            "status_tray",
            status_tray("catalog_status_tray_view")
                .indicator(
                    StatusIndicator::new("", "Online · 在線")
                        .tone(Tone::Success)
                        .vector_icon(acmeui_ui::IconName::Success),
                )
                .indicator(
                    StatusIndicator::new("", "Syncing · 同步")
                        .tone(Tone::Warning)
                        .vector_icon(acmeui_ui::IconName::Refresh),
                )
                .indicator(
                    StatusIndicator::new("", "Offline · 離線")
                        .tone(Tone::Danger)
                        .vector_icon(acmeui_ui::IconName::Error),
                )
                .into(),
        ),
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
                "# Notes · 筆記\n\nShips **today**, see [the guide](guide).\n\n- One `cmd`\n- Two\n\n> Quoted · *引言*",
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

pub(super) fn desktop_catalog(command_bar_last: Option<usize>) -> WidgetNode<GalleryMessage> {
    super::foundations_catalog::catalog(
        "desktop_catalog",
        desktop_catalog_entries(command_bar_last),
    )
}
