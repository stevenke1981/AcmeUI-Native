//! ROADMAP 115: the rest of `acmeui_ui::foundations` (layout primitives,
//! typography and lists) that had no Gallery evidence, shown through
//! [`super::foundations_catalog::catalog`].
use super::*;
use acmeui_ui::foundations as f;

/// The primitives catalog entries in display order: (name, node).
pub(super) fn primitives_catalog_entries() -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    vec![
        ("title", f::title("Release notes · 版本說明").into()),
        (
            "paragraph",
            f::paragraph("Version 0.9 adds QR codes and a guided tour.").into(),
        ),
        (
            // ROADMAP 130: delete and underline draw lines; mark is a chip.
            "text",
            row()
                .gap(12.0)
                .child(WidgetNode::from(f::text("Strong · 粗體").strong()))
                .child(WidgetNode::from(
                    f::text("Deleted · 刪除").text_type(f::TextType::Delete),
                ))
                .child(WidgetNode::from(
                    f::text("Underlined · 底線").text_type(f::TextType::Underline),
                ))
                .child(WidgetNode::from(
                    f::text("Marked · 標記")
                        .key("catalog_text_mark")
                        .text_type(f::TextType::Mark),
                ))
                .build(),
        ),
        (
            "text_block",
            f::text_block("A plain block of text · 一段文字"),
        ),
        // ROADMAP 179: a plain and an underlined static link.
        (
            "link",
            row()
                .gap(12.0)
                .child(f::link("catalog_link_docs", "Docs · 文件").build())
                .child(
                    f::link("catalog_link_changelog", "Changelog")
                        .underline(true)
                        .build(),
                )
                .build(),
        ),
        (
            "hero",
            f::hero("catalog_hero_view", "Build native UI · 原生介面")
                .subtitle("One Rust codebase for desktop and mobile.")
                .compact(true)
                .build(),
        ),
        (
            "accordion",
            f::accordion()
                .id("catalog_accordion")
                .section(
                    f::AccordionSection::new("Shipping · 運送", label("Ships in 2 days.")).open(),
                )
                .section(f::AccordionSection::new(
                    "Returns · 退貨",
                    label("30 days."),
                ))
                .build(),
        ),
        (
            "list",
            f::list("catalog_list_view")
                .item(f::list_item("catalog_list_inbox", "Inbox · 收件匣").description("12 unread"))
                .item(f::list_item("catalog_list_sent", "Sent · 寄件備份"))
                // ROADMAP 177: a disabled item draws in the disabled token.
                .item(f::list_item("catalog_list_spam", "Spam · 垃圾郵件").disabled(true))
                .into(),
        ),
        // ROADMAP 175: the tag sits in a row so the column does not stretch
        // its box across the page.
        (
            "tag",
            row()
                .child(f::tag("Stable · 穩定").success().build())
                .child(f::tag("Beta").warning().removable().build())
                .gap(8.0)
                .build(),
        ),
        (
            // ROADMAP 131: every Lucide icon, ten to a row.
            "icon",
            acmeui_ui::IconName::ALL
                .chunks(10)
                .fold(column().gap(8.0), |col, names| {
                    col.child(
                        names
                            .iter()
                            .fold(row().gap(12.0), |row, name| {
                                row.child(f::icon(*name).size(20.0).build())
                            })
                            .build(),
                    )
                })
                .build(),
        ),
        ("spinner", f::spinner().build()),
        ("button_hint", f::button_hint("Save · 儲存", "Ctrl+S")),
        (
            "h_flex",
            f::h_flex()
                .gap(8.0)
                .child(label("Left · 左"))
                .child(label("Right · 右"))
                .build(),
        ),
        (
            "v_flex",
            f::v_flex()
                .gap(4.0)
                .child(label("Top · 上"))
                .child(label("Bottom · 下"))
                .build(),
        ),
        (
            "flex",
            f::flex(f::FlexDirection::Row)
                .gap(8.0)
                .child(label("flex · A"))
                .child(label("flex · B"))
                .build(),
        ),
        (
            "spacer",
            column()
                .child(label("Above the spacer"))
                .child(f::spacer(16.0))
                .child(label("Below the spacer"))
                .build(),
        ),
        (
            "aspect_ratio",
            f::aspect_ratio(16.0 / 9.0)
                .width(160.0)
                .child(card().child(label("16:9")).build())
                .build(),
        ),
        (
            "skeleton_shape",
            f::skeleton_shape().width(160.0).height(16.0).into(),
        ),
        (
            "line_numbers",
            f::line_numbers("catalog_lines_view")
                .line_count(4)
                .highlighted_line(2)
                .into(),
        ),
        (
            "drag_region",
            f::drag_region("catalog_drag_view")
                .height(40.0)
                .child(label("Drag here · 拖曳區"))
                .into(),
        ),
        (
            "drop_zone",
            f::drop_zone("catalog_drop_view", "Drop a file · 放置檔案")
                .height(60.0)
                .into(),
        ),
        (
            "media_card",
            f::media_card("Harbour at dusk", "Keelung, 2026"),
        ),
        ("thumbnail", f::thumbnail("photo.png")),
    ]
}

pub(super) fn primitives_catalog() -> WidgetNode<GalleryMessage> {
    super::foundations_catalog::catalog("primitives_catalog", primitives_catalog_entries())
}
