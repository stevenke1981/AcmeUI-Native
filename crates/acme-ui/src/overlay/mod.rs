//! Overlay components built from acmeui-widgets primitives.

/// The padding between a dialog's panel and its content, for the overlays
/// built on `dialog` (ROADMAP 194).
pub(crate) const DIALOG_INSET: f32 = 16.0;

pub mod about_dialog;
pub mod backdrop;
pub mod command_palette;
pub mod confirm_dialog;
pub mod context_menu;
pub mod drawer;
pub mod dropdown_menu;
pub mod float_button;
pub mod fullscreen;
pub mod hover_card;
mod menu_keyboard;
mod menu_panel;
pub use menu_keyboard::{MenuFocus, MenuIntent};
#[cfg(test)]
mod menu_keyboard_tests;
pub mod modal;
pub mod notification;
pub mod speed_dial;
pub mod toast;
pub mod tour;

pub use about_dialog::*;
pub use backdrop::*;
pub use command_palette::*;
pub use confirm_dialog::*;
pub use context_menu::*;
pub use drawer::*;
pub use dropdown_menu::*;
pub use float_button::*;
pub use fullscreen::*;
pub use hover_card::*;
pub use modal::*;
pub use notification::*;
pub use speed_dial::*;
pub use toast::*;
pub use tour::*;

/// ROADMAP 194: the overlays built on `dialog` inset their content 16 px
/// from the panel.
#[cfg(test)]
mod dialog_inset_tests {
    use acmeui_widgets::WidgetNode;

    fn inset(node: &WidgetNode<u8>) -> acmeui_layout::Edges {
        let WidgetNode::Dialog(d) = node else {
            panic!("expected a dialog");
        };
        let WidgetNode::Column(c) = &*d.content else {
            panic!("expected the content column");
        };
        c.padding
    }

    #[test]
    fn dialog_overlays_inset_their_content() {
        let expected = acmeui_layout::Edges::all(16.0);
        let palette: WidgetNode<u8> = super::command_palette::command_palette("p")
            .open(true)
            .command("Open")
            .build();
        let confirm: WidgetNode<u8> = super::confirm_dialog::confirm_dialog("c").open(true).into();
        let modal: WidgetNode<u8> = super::modal::modal("m", "Title").open(true).build();
        assert_eq!(inset(&palette), expected, "command_palette");
        assert_eq!(inset(&confirm), expected, "confirm_dialog");
        assert_eq!(inset(&modal), expected, "modal");
    }
}
