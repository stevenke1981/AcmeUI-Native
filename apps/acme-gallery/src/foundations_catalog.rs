//! ROADMAP 112: display components from `acmeui_ui::foundations` that had no
//! Gallery evidence, each keyed `catalog_<name>` under a caption.
use super::*;
use acmeui_ui::foundations::{
    ResultStatus, TimelineItemKind, alert, avatar, banner, callout, chip, code, description_item,
    descriptions, divider, empty_state, indicator, kbd, kbd_combo, key_value, labeled_divider,
    metric_card, notice, progress, quote, result, skeleton, statistic, status_dot, timeline,
    timeline_item,
};

/// The catalog entries in display order: (name, node).
pub(super) fn foundations_catalog_entries(
    theme: &Theme,
) -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    vec![
        (
            "alert",
            alert("Backup finished · 備份完成")
                .description("All 42 files were copied.")
                .success()
                .build(theme),
        ),
        (
            "banner",
            banner("Maintenance tonight · 今晚維護")
                .description("Sync pauses from 22:00 to 23:00.")
                .build(theme),
        ),
        (
            "callout",
            callout("Tip · 提示", "Press Ctrl+K to search everywhere."),
        ),
        ("notice", notice("Changes are saved automatically.")),
        // ROADMAP 173: inline chrome sits in a row so the column does not
        // stretch it across the page.
        ("chip", row().child(chip("Design · 設計")).build()),
        ("kbd", row().child(kbd("Ctrl").build()).build()),
        ("kbd_combo", kbd_combo(vec!["Ctrl", "Shift", "P"]).into()),
        ("avatar", avatar("Mei Lin").size(40.0).build()),
        ("divider", divider()),
        ("labeled_divider", labeled_divider("or · 或")),
        ("progress", progress(64.0).show_label(true).build()),
        ("skeleton", skeleton(160.0, 12.0).build()),
        ("status_dot", status_dot("Online · 線上")),
        (
            "statistic",
            statistic(
                "catalog_statistic_view",
                "Active users · 活躍使用者",
                "1,284",
            )
            .suffix("today")
            .into(),
        ),
        ("metric_card", metric_card("Revenue · 營收", "NT$ 86,400")),
        (
            "quote",
            quote("Simple things should be simple.", Some("Alan Kay")),
        ),
        ("code", code("cargo test -p acmeui-ui").into()),
        (
            "empty_state",
            empty_state("No messages · 沒有訊息")
                .description("New messages will appear here.")
                .build(),
        ),
        (
            "result",
            result(
                "catalog_result_view",
                ResultStatus::Success,
                "Payment received · 已收款",
            )
            .subtitle("Order #2048 is on its way.")
            .into(),
        ),
        (
            "timeline",
            timeline("catalog_timeline_view")
                .item(timeline_item("Ordered · 已下單", TimelineItemKind::Success))
                .item(timeline_item("Shipped · 已出貨", TimelineItemKind::Info))
                .item(timeline_item(
                    "Delivered · 已送達",
                    TimelineItemKind::Default,
                ))
                .into(),
        ),
        ("key_value", key_value("Region · 地區", "Taipei")),
        (
            "descriptions",
            descriptions("catalog_descriptions_view")
                .title("Account · 帳號")
                .item(description_item("Plan", "Pro"))
                .item(description_item("Seats", "12"))
                // ROADMAP 181: two pairs to a row.
                .column(2)
                .into(),
        ),
        ("indicator", indicator().label("Syncing · 同步中").into()),
    ]
}

/// Catalog entries whose component is still a placeholder (its module doc
/// starts `Placeholder:`), with what it lacks; their caption says so.
pub(super) const PLACEHOLDER_ENTRIES: &[(&str, &str)] =
    &[("textarea", "read-only display, not an editor")];

/// The caption for a catalog entry: its name, plus a placeholder note.
pub(super) fn caption(name: &str) -> String {
    match PLACEHOLDER_ENTRIES.iter().find(|(entry, _)| *entry == name) {
        Some((_, note)) => format!("{name} · placeholder: {note}"),
        None => name.to_string(),
    }
}

/// A keyed column of catalog entries, each under a muted caption and keyed
/// `catalog_<name>`.
pub(super) fn catalog(
    key: &str,
    entries: Vec<(&'static str, WidgetNode<GalleryMessage>)>,
) -> WidgetNode<GalleryMessage> {
    let mut list = column().key(key).gap(16.0);
    for (name, node) in entries {
        list = list.child(
            column()
                .key(format!("catalog_{name}").as_str())
                .gap(6.0)
                .child(
                    acmeui_widgets::label_builder(caption(name))
                        .text_color(acmeui_widgets::style::ColorToken::MutedForeground)
                        .build(),
                )
                .child(node)
                .build(),
        );
    }
    list.build()
}

pub(super) fn foundations_catalog(theme: &Theme) -> WidgetNode<GalleryMessage> {
    catalog("foundations_catalog", foundations_catalog_entries(theme))
}
