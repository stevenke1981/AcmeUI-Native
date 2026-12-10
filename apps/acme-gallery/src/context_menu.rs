//! Context menu demo for the Gallery overlay page.
use super::*;
use acme_ui::overlay::context_menu;
use acme_widgets::menu_item;

impl Gallery {
    pub(super) fn context_menu_examples(&self) -> WidgetNode<GalleryMessage> {
        let content: WidgetNode<GalleryMessage> = context_menu("gallery_context_menu")
            .anchor(
                button(
                    "gallery_context_menu_show",
                    "Right-click or select · 右鍵或點選開啟",
                )
                .w(Length::px(244.))
                .on_click(GalleryMessage::ContextMenuShow),
            )
            .item(menu_item("cut", "Cut · 剪下").on_click(GalleryMessage::ContextMenuCut))
            .item(menu_item("copy", "Copy · 複製").on_click(GalleryMessage::ContextMenuCopy))
            .separator()
            .item(
                menu_item("lock", "Locked · 鎖定")
                    .disabled(true)
                    .on_click(GalleryMessage::ContextMenuCut),
            )
            .position(self.context_menu_position.0, self.context_menu_position.1)
            .on_dismiss(GalleryMessage::ContextMenuDismiss)
            .open(self.context_menu_open)
            .into();
        column()
            .key("gallery_context_menu_demo")
            .gap(8.0)
            .child(column().height(170.).child(content))
            .child(label(format!(
                "Context menu Cut: {}, Copy: {}",
                self.context_menu_cuts, self.context_menu_copies
            )))
            .build()
    }
}
