//! The Inputs page editing demo (a `text_field` and an `input_group`) and the
//! routing shared by every [`EditHost`]: Tab walks the page's hosts in order.
use super::*;
use acmeui_ui::inputs::input_group::input_group;
use acmeui_ui::inputs::text_field::text_field;

impl Gallery {
    pub(super) fn text_field_examples(&self) -> WidgetNode<GalleryMessage> {
        column()
            .key("gallery_edit_fields")
            .gap(12.0)
            .child(
                text_field()
                    .key("gallery_name")
                    .label("Name · 名稱")
                    .placeholder("Your name · 你的名字")
                    .helper_text("Tab to focus; type and press Enter to save.")
                    .value(&self.name_field.input.text)
                    .on_change(GalleryMessage::EditFieldChanged),
            )
            .child(label(format!("Saved name: {}", self.name_field.submitted)))
            .child(
                input_group("example.com")
                    .key("gallery_url")
                    .prefix("https://")
                    .trailing(
                        button("gallery_url__go", "Open").on_click(GalleryMessage::UrlFieldOpen),
                    )
                    .value(&self.url_field.input.text)
                    .on_input(GalleryMessage::EditFieldChanged),
            )
            .child(label(format!("Opened: {}", self.url_field.submitted)))
            .build()
    }

    /// The edit hosts painted on the current page, in Tab order.
    pub(super) fn edit_hosts(&mut self) -> Vec<&mut EditHost> {
        match self.selected_category {
            2 => vec![&mut self.name_field, &mut self.url_field],
            7 => vec![&mut self.search],
            _ => Vec::new(),
        }
    }

    /// Whether an Inputs card or segment host owns the keyboard (F6-F8);
    /// its keys, Tab and Escape included, reach it before the edit hosts.
    pub(super) fn keyboard_cards_active(&self) -> bool {
        self.segments.active || self.radio_cards.active || self.checkbox_cards.active
    }

    /// Blur every edit host, on any page.
    pub(super) fn blur_edit_hosts(&mut self) {
        self.search.blur();
        self.name_field.blur();
        self.url_field.blur();
    }

    /// The IME caret of whichever host is composing.
    pub(super) fn edit_caret(&self) -> Option<[f32; 4]> {
        self.search
            .caret
            .or(self.name_field.caret)
            .or(self.url_field.caret)
    }

    /// Route an event to the page's edit hosts. Tab moves through the
    /// painted hosts in order (Shift+Tab backwards) and scrolls the new
    /// focus into view; other events go to every host, so a press or a lost
    /// window focus blurs the hosts it does not land on.
    pub(super) fn edit_hosts_event(&mut self, event: &PlatformEvent) -> Option<bool> {
        if let PlatformEvent::Key {
            key: acmeui_platform::PlatformKey::Tab,
            pressed: true,
            shift,
            ..
        } = event
        {
            let mut hosts: Vec<_> = self
                .edit_hosts()
                .into_iter()
                .filter(|host| host.rect.is_some())
                .collect();
            if hosts.is_empty() {
                return None;
            }
            if *shift {
                hosts.reverse();
            }
            let from = hosts.iter().position(|host| host.is_focused()).unwrap_or(0);
            for host in &mut hosts[from..] {
                if host.tab(*shift) {
                    break;
                }
            }
            let scroll = self.scroll;
            let max = self.max_scroll;
            if let Some(next) = self
                .edit_hosts()
                .into_iter()
                .find(|host| host.is_focused())
                .map(|host| host.reveal_scroll(scroll))
            {
                self.scroll = next.clamp(0.0, max);
            }
            return Some(true);
        }
        let scroll = self.scroll;
        let mut result: Option<bool> = None;
        for host in self.edit_hosts() {
            if let Some(changed) = host.event(event, scroll) {
                result = Some(result.unwrap_or(false) | changed);
            }
        }
        result
    }
}
