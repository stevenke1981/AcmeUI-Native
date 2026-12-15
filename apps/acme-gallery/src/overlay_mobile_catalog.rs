//! ROADMAP 116: the overlay, mobile and layout components that had no
//! Gallery evidence, shown inline as static previews through
//! [`super::foundations_catalog::catalog`].
use super::*;
use acmeui_ui::layout::{resizable, section};
use acmeui_ui::mobile::{bottom_nav, bottom_nav_item, bottom_sheet, pull_to_refresh, search_bar};
use acmeui_ui::overlay::{backdrop, command_palette, confirm_dialog, hover_card};

/// A dialog shown open as a modeless inline preview: a modal one would put
/// a scrim over the whole page and block it.
fn inline_preview(node: WidgetNode<GalleryMessage>) -> WidgetNode<GalleryMessage> {
    match node {
        WidgetNode::Dialog(mut dialog) => {
            dialog.modal = false;
            WidgetNode::Dialog(dialog)
        }
        other => other,
    }
}

/// Overlay entries, shown open: (name, node). `backdrop` is left out: it
/// paints no scrim, and the theme has no scrim token for one.
pub(super) fn overlay_catalog_entries() -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    vec![
        (
            // ROADMAP 128: the scrim is the theme's translucent `scrim` token.
            "backdrop",
            acmeui_ui::stack()
                .w(acmeui_layout::Length::px(240.0))
                .h(acmeui_layout::Length::px(96.0))
                .child(label("Page behind · 背後頁面"))
                .child(WidgetNode::from(
                    backdrop()
                        .key("catalog_backdrop_scrim")
                        .child(label("Loading · 載入中")),
                ))
                .build(),
        ),
        (
            "command_palette",
            inline_preview(
                command_palette("catalog_palette_view")
                    .open(true)
                    .command("Open file · 開啟檔案")
                    .command("Toggle theme · 切換主題")
                    .build(),
            ),
        ),
        (
            "confirm_dialog",
            inline_preview(
                confirm_dialog("catalog_confirm_view")
                    .title("Delete draft? · 刪除草稿？")
                    .message("This cannot be undone.")
                    .confirm_label("Delete")
                    .cancel_label("Keep")
                    .open(true)
                    .build(),
            ),
        ),
        (
            "hover_card",
            hover_card("catalog_hover_view")
                .trigger(label("@meilin"))
                .content(label("Mei Lin · Design lead"))
                .open(true)
                .build(),
        ),
    ]
}

/// Mobile entries: (name, node).
pub(super) fn mobile_catalog_entries() -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    vec![
        (
            "bottom_nav",
            bottom_nav("catalog_bottom_nav_view")
                .item(
                    bottom_nav_item("catalog_nav_home", "Home · 首頁")
                        .icon(acmeui_ui::IconName::User),
                )
                .item(
                    bottom_nav_item("catalog_nav_search", "Search · 搜尋")
                        .icon(acmeui_ui::IconName::Search),
                )
                .selected_index(0)
                .into(),
        ),
        (
            "bottom_sheet",
            bottom_sheet("catalog_sheet_view")
                .title("Share · 分享")
                .child(label("Copy link"))
                .open(true)
                .into(),
        ),
        (
            "pull_to_refresh",
            pull_to_refresh("catalog_refresh_view")
                .progress(0.6)
                .child(label("Feed · 動態"))
                .into(),
        ),
        (
            "search_bar",
            search_bar("catalog_search_bar_view")
                .placeholder("Search places · 搜尋地點")
                .show_cancel(true)
                .into(),
        ),
    ]
}

/// Layout entries that ROADMAP 113 left out: (name, node).
pub(super) fn layout_extra_catalog_entries() -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    vec![
        (
            "section",
            section("catalog_section_view", "Account · 帳號")
                .description("Profile and sign-in settings.")
                .child(label("Email: name@example.com"))
                .build(),
        ),
        (
            "resizable",
            resizable()
                .key("catalog_resizable_view")
                .panel(card().padding(8.0).child(label("Panel A")).build())
                .panel(card().padding(8.0).child(label("Panel B")).build())
                .into(),
        ),
    ]
}
