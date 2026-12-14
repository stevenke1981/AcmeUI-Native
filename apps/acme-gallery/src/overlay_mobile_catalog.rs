//! ROADMAP 116: the overlay, mobile and layout components that had no
//! Gallery evidence, shown inline as static previews through
//! [`super::foundations_catalog::catalog`].
use super::*;
use acme_ui::layout::{resizable, section};
use acme_ui::mobile::{bottom_nav, bottom_nav_item, bottom_sheet, pull_to_refresh, search_bar};
use acme_ui::overlay::hover_card;

/// Overlay entries, shown open: (name, node). Left out:
/// - `backdrop` paints no scrim, and the theme has no scrim token for one.
/// - `command_palette` and `confirm_dialog` are modal dialogs: open, each
///   would put a scrim over the whole page and block it, and `Dialog` paints
///   and exposes no title yet.
pub(super) fn overlay_catalog_entries() -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    vec![(
        "hover_card",
        hover_card("catalog_hover_view")
            .trigger(label("@meilin"))
            .content(label("Mei Lin · Design lead"))
            .open(true)
            .build(),
    )]
}

/// Mobile entries: (name, node).
pub(super) fn mobile_catalog_entries() -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    vec![
        (
            "bottom_nav",
            bottom_nav("catalog_bottom_nav_view")
                .item(
                    bottom_nav_item("catalog_nav_home", "Home · 首頁")
                        .icon(acme_ui::IconName::User),
                )
                .item(
                    bottom_nav_item("catalog_nav_search", "Search · 搜尋")
                        .icon(acme_ui::IconName::Search),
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
