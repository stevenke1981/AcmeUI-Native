//! ROADMAP 113: layout components from `acmeui_ui::layout` that had no Gallery
//! evidence, shown through [`super::foundations_catalog::catalog`].
use super::*;
use acmeui_ui::layout::{
    BreadcrumbItem, ImageItem, SettingsGroup, SettingsRow, affix, app_bar, breadcrumb, form,
    form_field, grid, image_list, inset, masonry, pagination, scroll_area, settings_page,
    split_panel, status_bar, stepper, tabs,
};

fn tile(text: &str) -> WidgetNode<GalleryMessage> {
    card().padding(8.0).child(label(text)).build()
}

/// The layout catalog entries in display order: (name, node).
pub(super) fn layout_catalog_entries() -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    vec![
        (
            "app_bar",
            app_bar("Inbox · 收件匣").action(label("3 new")).into(),
        ),
        (
            "breadcrumb",
            breadcrumb("catalog_breadcrumb_view")
                .item(BreadcrumbItem::link(
                    "Gallery",
                    "catalog_breadcrumb_home",
                    GalleryMessage::SelectCategory(0),
                ))
                .item(BreadcrumbItem::current("Layout · 版面"))
                .into(),
        ),
        (
            "form",
            form("catalog_form_view")
                .field(
                    form_field("catalog_form_email", "Email · 電子郵件")
                        .help("We never share it.")
                        .content(label("name@example.com")),
                )
                .build(),
        ),
        (
            "grid",
            grid()
                .cols(3)
                .gap(8.0)
                .child(tile("A"))
                .child(tile("B"))
                .child(tile("C"))
                .child(tile("D"))
                .build(),
        ),
        ("inset", inset().child(label("Inset content · 內縮")).into()),
        (
            "masonry",
            masonry(3)
                .gap(8.0)
                .child(tile("Short"))
                .child(tile("A taller tile with more text"))
                .child(tile("Mid"))
                .build(),
        ),
        (
            "pagination",
            pagination("catalog_pagination_view")
                .current(3)
                .total(8)
                .build(),
        ),
        (
            "scroll_area",
            scroll_area("catalog_scroll_view")
                .viewport_height(60.0)
                .child(label("Line 1 · 第一行"))
                .child(label("Line 2 · 第二行"))
                .child(label("Line 3 · 第三行"))
                .child(label("Line 4 · 第四行"))
                .build(),
        ),
        (
            "split_panel",
            split_panel("catalog_split_view")
                .ratio(0.3)
                .first(tile("Folders"))
                .second(tile("Messages"))
                .build(),
        ),
        (
            "status_bar",
            status_bar()
                .left("Ready · 就緒")
                .right("Ln 12, Col 4")
                .build(),
        ),
        (
            "stepper",
            stepper()
                .step("Cart")
                .step("Pay")
                .step("Done")
                .active(1)
                .build(),
        ),
        (
            "tabs",
            tabs().tab("Overview").tab("Activity").selected(0).build(),
        ),
        (
            "settings_page",
            settings_page()
                .group(SettingsGroup {
                    title: "Privacy · 隱私".into(),
                    rows: vec![SettingsRow {
                        label: "Share usage data".into(),
                        widget: label("Off"),
                    }],
                })
                .build(),
        ),
        (
            "image_list",
            image_list()
                .cols(3)
                .item(ImageItem::new("harbour.png", "Harbour"))
                .item(ImageItem::new("market.png", "Night market"))
                .item(ImageItem::new("hills.png", "Hills"))
                .into(),
        ),
        (
            "affix",
            affix().offset(8.0).child(label("Pinned · 置頂")).into(),
        ),
    ]
}

pub(super) fn layout_catalog() -> WidgetNode<GalleryMessage> {
    let mut entries = layout_catalog_entries();
    entries.extend(super::overlay_mobile_catalog::layout_extra_catalog_entries());
    super::foundations_catalog::catalog("layout_catalog", entries)
}
