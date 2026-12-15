//! Context menu demo for the Gallery overlay page.
use super::*;
use acmeui_ui::overlay::{
    ContextMenuOverlayBuilder, DropdownSubmenuBuilder, MenuFocus, MenuIntent, context_menu,
    dropdown_menu,
};
use acmeui_widgets::menu_item;

impl Gallery {
    fn context_builder(&self) -> ContextMenuOverlayBuilder<GalleryMessage> {
        context_menu("gallery_context_menu")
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
            .item(
                menu_item("more", "More · 更多")
                    .on_click(GalleryMessage::ContextMenuMore)
                    .submenu(
                        menu_item("path", "Copy path · 複製路徑")
                            .on_click(GalleryMessage::ContextMenuCopyPath),
                    )
                    .submenu(menu_item("link", "Copy link · 複製連結").disabled(true)),
            )
            .separator()
            .item(
                menu_item("lock", "Locked · 鎖定")
                    .disabled(true)
                    .on_click(GalleryMessage::ContextMenuCut),
            )
            .position(self.context_menu_position.0, self.context_menu_position.1)
            .on_dismiss(GalleryMessage::ContextMenuDismiss)
            .open(self.context_menu_open)
            .keyboard_focus(self.menu_focus.clone())
    }

    pub(super) fn dropdown_builder(&self) -> DropdownSubmenuBuilder<GalleryMessage> {
        dropdown_menu("overlay_dropdown")
            .trigger_label(if self.dropdown_open {
                "Actions ▴"
            } else {
                "Actions ▾"
            })
            .open(self.dropdown_open)
            .on_toggle(GalleryMessage::DropdownToggle)
            .item(menu_item("new", "New Item").on_click(GalleryMessage::DropdownSelect(0)))
            .item(menu_item("export", "Export Scene").on_click(GalleryMessage::DropdownSelect(1)))
            .separator()
            .item(menu_item("archive", "Archive").on_click(GalleryMessage::DropdownSelect(2)))
            .item(
                menu_item("more", "More · 更多")
                    .on_click(GalleryMessage::DropdownMore)
                    .submenu(
                        menu_item("duplicate", "Duplicate · 複製")
                            .on_click(GalleryMessage::DropdownSelect(3)),
                    ),
            )
            .keyboard_focus(self.menu_focus.clone())
    }

    pub(super) fn context_menu_examples(&self) -> WidgetNode<GalleryMessage> {
        column()
            .key("gallery_context_menu_demo")
            .gap(8.0)
            .child(column().height(204.).child(self.context_builder()))
            .child(label(format!(
                "Context menu Cut: {}, Copy: {}",
                self.context_menu_cuts, self.context_menu_copies
            )))
            .build()
    }

    pub(super) fn dropdown_example(&self) -> WidgetNode<GalleryMessage> {
        // Detached previews use the bridge's font-independent layout. Give the
        // two demo panels room for their bilingual labels in paint and hit tests.
        fn size_panels(node: &mut WidgetNode<GalleryMessage>) {
            match node {
                WidgetNode::Popover(p) => {
                    if let Some(WidgetNode::Card(panel)) = p.children.get_mut(1) {
                        panel.style.min_width = Some(Length::px(160.));
                        for child in &mut panel.children {
                            size_panels(child);
                        }
                    }
                }
                WidgetNode::Column(column) => {
                    for child in &mut column.children {
                        size_panels(child);
                    }
                }
                _ => {}
            }
        }
        let mut node = self.dropdown_builder().build();
        size_panels(&mut node);
        node
    }

    pub(super) fn close_menus(&mut self) {
        self.menu_focus = MenuFocus::default();
        self.context_menu_open = false;
        self.dropdown_open = false;
        self.preview_hits = None;
        self.reset_hover_press();
    }

    fn navigate_menu(
        &self,
        current: Option<&acmeui_core::WidgetKey>,
        intent: MenuIntent,
    ) -> MenuFocus {
        if self.context_menu_open {
            self.context_builder().navigate(current, intent)
        } else {
            self.dropdown_builder().navigate(current, intent)
        }
    }

    pub(super) fn toggle_more(&mut self) -> bool {
        let keyboard_active = self.menu_focus.item.is_some();
        self.menu_focus = if self.menu_focus.submenu.is_some() {
            self.navigate_menu(None, MenuIntent::CloseSubmenu)
        } else {
            self.navigate_menu(Some(&"more".into()), MenuIntent::OpenSubmenu)
        };
        if !keyboard_active {
            self.menu_focus.item = None;
        }
        self.reset_hover_press();
        true
    }

    pub(super) fn menu_key_event(&mut self, event: &PlatformEvent) -> Option<bool> {
        use acmeui_platform::PlatformKey::*;
        match event {
            PlatformEvent::ImePreedit { text, .. } => self.menu_preedit = !text.is_empty(),
            PlatformEvent::ImeCommit { .. }
            | PlatformEvent::ImeDisabled(_)
            | PlatformEvent::FocusChanged { gained: false, .. } => self.menu_preedit = false,
            _ => {}
        }
        let PlatformEvent::Key {
            key,
            pressed: true,
            ctrl,
            alt,
            meta,
            repeat,
            ..
        } = event
        else {
            return None;
        };
        if self.menu_preedit || !self.search.input.preedit.is_empty() {
            return Some(false);
        }
        if *ctrl || *alt || *meta || (self.modal_visible && self.modal_dismissible) {
            return None;
        }
        if matches!(key, Function(6 | 7)) {
            if *repeat {
                return Some(false);
            }
            self.close_menus();
            let trigger = if *key == Function(6) {
                GalleryMessage::ContextMenuShow
            } else {
                GalleryMessage::DropdownToggle
            };
            self.dispatch_message(trigger);
            if self.context_menu_open
                && let Some(anchor) = self.button_info.iter().find(|h| h.message == trigger)
            {
                self.context_menu_position = (0., anchor.rect[3] + 4.);
            }
            self.menu_focus = self.navigate_menu(None, MenuIntent::First);
            self.reveal_at(trigger, 80.);
            return Some(true);
        }
        if !self.context_menu_open && !self.dropdown_open {
            return None;
        }
        let current = self.menu_focus.item.as_ref();
        let intent = match key {
            ArrowDown => MenuIntent::Next,
            ArrowUp => MenuIntent::Previous,
            Home => MenuIntent::First,
            End => MenuIntent::Last,
            ArrowRight => MenuIntent::OpenSubmenu,
            ArrowLeft | Escape if self.menu_focus.submenu.is_some() => MenuIntent::CloseSubmenu,
            ArrowLeft | Escape => {
                self.close_menus();
                return Some(true);
            }
            Enter | Space => {
                if *repeat {
                    return Some(false);
                }
                let message = if self.context_menu_open {
                    self.context_builder().activate(current)
                } else {
                    self.dropdown_builder().activate(current)
                };
                return Some(message.is_some_and(|m| self.dispatch_message(m)));
            }
            _ => return None,
        };
        let next = self.navigate_menu(current, intent);
        let changed = next != self.menu_focus;
        self.menu_focus = next;
        Some(changed)
    }
}
