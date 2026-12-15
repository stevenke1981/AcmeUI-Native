//! Private host routing for the Mobile action examples.
use super::*;
pub(super) fn row_action(widget: &WidgetNode<GalleryMessage>) -> Option<GalleryMessage> {
    list_examples::row_action(widget).or_else(|| {
        if let WidgetNode::Row(row) = widget {
            row.message
                .filter(|m| matches!(m, GalleryMessage::MobileActionPress(_)))
        } else {
            None
        }
    })
}
impl Gallery {
    pub(super) fn action_examples(&self) -> WidgetNode<GalleryMessage> {
        column()
            .key("gallery_actions")
            .gap(8.0)
            .child(
                mobile_action("Share · 分享")
                    .key("gallery_action_share")
                    .icon(acmeui_ui::IconName::Share)
                    .on_press(GalleryMessage::MobileActionPress(false)),
            )
            .child(
                mobile_action("Delete · 刪除")
                    .key("gallery_action_delete")
                    .icon(acmeui_ui::IconName::Delete)
                    .destructive(true)
                    .on_press(GalleryMessage::MobileActionPress(true)),
            )
            .child(
                mobile_action("Disabled delete · 停用刪除")
                    .key("gallery_action_disabled")
                    .destructive(true)
                    .disabled(true)
                    .on_press(GalleryMessage::MobileActionPress(true)),
            )
            .child(mobile_action("No handler · 未設定動作").key("gallery_action_passive"))
            .child(
                column().width(260.0).child(
                    mobile_action("Long action description · 請先閱讀內容，再執行這個操作")
                        .key("gallery_action_long")
                        .icon(acmeui_ui::IconName::Info),
                ),
            )
            .child(label(format!("Action: {}", self.action_status)))
            .build()
    }
}

/// Action labels of the sheet demo, in `on_select` index order.
pub(super) const SHEET_ACTIONS: [&str; 3] = ["Share · 分享", "Archive · 封存", "Delete · 刪除"];

impl Gallery {
    pub(super) fn action_sheet_examples(&self) -> WidgetNode<GalleryMessage> {
        let picked = self
            .action_sheet_pick
            .and_then(|index| SHEET_ACTIONS.get(index))
            .copied()
            .unwrap_or(if self.action_sheet_cancelled {
                "cancelled"
            } else {
                "none"
            });
        column()
            .key("gallery_action_sheet_demo")
            .gap(8.0)
            .child(
                column().width(320.0).child(
                    acmeui_ui::mobile::action_sheet("gallery_action_sheet")
                        .title("Photo · 相片")
                        .action(acmeui_ui::mobile::ActionItem::new(SHEET_ACTIONS[0]))
                        .action(acmeui_ui::mobile::ActionItem::new(SHEET_ACTIONS[1]).disabled(true))
                        .action(
                            acmeui_ui::mobile::ActionItem::new(SHEET_ACTIONS[2]).destructive(true),
                        )
                        .on_select(GalleryMessage::ActionSheetPick)
                        .on_cancel(GalleryMessage::ActionSheetCancel)
                        .build(),
                ),
            )
            .child(label(format!("Sheet: {picked}")))
            .build()
    }
}

/// Five placeholder thumbnails wrapping after two columns.
pub(super) fn image_gallery_example() -> WidgetNode<GalleryMessage> {
    [
        "Harbour · 港口",
        "Forest · 森林",
        "Night · 夜景",
        "Market · 市場",
        "Rain · 雨天",
    ]
    .into_iter()
    .fold(
        acmeui_ui::browser::image_gallery("gallery_images")
            .columns(2)
            .thumbnail_size(140.0),
        |gallery, name| gallery.image(acmeui_ui::browser::GalleryImage::new(name).caption(name)),
    )
    .build()
}
