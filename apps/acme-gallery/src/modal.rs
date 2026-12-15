//! Modal demo for the Gallery overlay page.
use super::*;
use acmeui_ui::overlay::modal;

impl Gallery {
    pub(super) fn modal_examples(&self) -> WidgetNode<GalleryMessage> {
        let content: WidgetNode<GalleryMessage> = if self.modal_visible {
            let mut dialog = modal("gallery_modal", "Modal Demo")
                .open(self.modal_visible)
                .width(480.0)
                .closable(true)
                .on_close(GalleryMessage::ModalClose)
                .child(label(
                    "Close with the Close button or click the enabled backdrop.",
                ));
            if self.modal_dismissible {
                dialog = dialog.on_backdrop_click(GalleryMessage::ModalClose);
            }
            dialog.build()
        } else {
            button("gallery_modal_show", "Show modal · 顯示對話框")
                .on_click(GalleryMessage::ModalShow)
        };
        column()
            .key("gallery_modal_demo")
            .gap(8.0)
            .child(content)
            .child(label(format!("Modal Close count: {}", self.modal_closes)))
            .child(
                button(
                    "gallery_modal_backdrop_toggle",
                    if self.modal_dismissible {
                        "Disable backdrop dismissal · 關閉點擊背景收起"
                    } else {
                        "Enable backdrop dismissal · 點擊背景收起"
                    },
                )
                .on_click(GalleryMessage::ModalToggleBackdrop),
            )
            .build()
    }
}
