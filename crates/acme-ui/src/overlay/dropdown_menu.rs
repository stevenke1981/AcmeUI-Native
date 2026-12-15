//! DropdownMenu component — a trigger button that shows a popup menu.
//!
//! Built on the Popover and Menu primitives from acmeui-widgets.

use super::{MenuFocus, MenuIntent, menu_keyboard::MenuLevel};
use crate::{MenuItem, WidgetNode};
use acmeui_core::WidgetKey;

/// Builder for a dropdown menu.
pub struct DropdownMenuBuilder<M> {
    pub id: WidgetKey,
    pub trigger_label: String,
    pub items: Vec<MenuItem<M>>,
    pub open: bool,
    pub on_toggle: Option<M>,
}

/// Create a dropdown menu builder.
pub fn dropdown_menu<M: Clone + 'static>(id: impl Into<WidgetKey>) -> DropdownMenuBuilder<M> {
    DropdownMenuBuilder {
        id: id.into(),
        trigger_label: String::new(),
        items: vec![],
        open: false,
        on_toggle: None,
    }
}

impl<M: Clone> DropdownMenuBuilder<M> {
    /// Apply host focus and submenu state with an opt-in theme ring.
    pub fn keyboard_focus(self, focus: MenuFocus) -> DropdownSubmenuBuilder<M> {
        DropdownSubmenuBuilder { menu: self, focus }
    }

    /// Navigate the main panel. Next/Previous wrap, starting at the first/last
    /// enabled item for a missing key. Apply the result with [`Self::keyboard_focus`].
    pub fn navigate(&self, current: Option<&WidgetKey>, intent: MenuIntent) -> MenuFocus {
        MenuLevel::new(self.open, &self.items, None).navigate(current, intent)
    }

    /// Return the enabled focused item's message, if any, while this menu is open.
    pub fn activate(&self, current: Option<&WidgetKey>) -> Option<M> {
        MenuLevel::new(self.open, &self.items, None).activate(current)
    }

    /// Set the trigger button label.
    pub fn trigger_label(mut self, value: impl Into<String>) -> Self {
        self.trigger_label = value.into();
        self
    }

    /// Add a menu item.
    pub fn item(mut self, item: MenuItem<M>) -> Self {
        self.items.push(item);
        self
    }

    /// Add a visual separator between items.
    pub fn separator(mut self) -> Self {
        self.items.push(MenuItem {
            key: WidgetKey::from(""),
            label: String::new(),
            disabled: true,
            message: None,
            separator: true,
            children: vec![],
        });
        self
    }

    /// Open or close the dropdown menu.
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }

    /// Set the message dispatched when the trigger button is clicked to toggle the menu.
    pub fn on_toggle(mut self, msg: M) -> Self {
        self.on_toggle = Some(msg);
        self
    }

    /// Open one level of children beside the named enabled parent. Parents
    /// display a trailing indicator and retain their own activation messages.
    pub fn open_submenu(self, key: impl Into<WidgetKey>) -> DropdownSubmenuBuilder<M> {
        DropdownSubmenuBuilder {
            menu: self,
            focus: MenuFocus {
                submenu: Some(key.into()),
                item: None,
            },
        }
    }

    /// Build the widget node tree.
    ///
    /// When open with items: renders a `Popover` with the trigger button as
    /// the anchor and an `Outlined` `Card` containing the menu items as content.
    /// When closed or empty: renders just the trigger button.
    pub fn build(self) -> WidgetNode<M> {
        self.build_with_submenu(&MenuFocus::default())
    }

    fn build_with_submenu(self, focus: &MenuFocus) -> WidgetNode<M> {
        let id = self.id;
        // ROADMAP 189: the trigger shows its state, as combobox's: a trailing
        // chevron, down when closed and up when open, and an expanded state.
        // Callers wrote "▾" into the label, which the font may not cover.
        use crate::style::Styled;
        let trigger_btn = crate::button(
            format!("{}_trigger", id.as_str()).as_str(),
            &self.trigger_label,
        )
        .trailing_icon(if self.open {
            acmeui_widgets::IconName::ChevronUp
        } else {
            acmeui_widgets::IconName::ChevronDown
        })
        .access_expanded(self.open);
        let trigger: WidgetNode<M> = match self.on_toggle {
            Some(msg) => trigger_btn.on_click(msg),
            None => trigger_btn.into(),
        };

        if !self.open || self.items.is_empty() {
            return trigger;
        }

        let content = super::menu_panel::MenuStyle::Dropdown
            .panel(id.as_str(), &self.items, focus)
            .build();

        crate::popover::<M>(id.as_str(), trigger)
            .content(content)
            .open(true)
            .build()
    }
}

impl<M: Clone + 'static> From<DropdownMenuBuilder<M>> for WidgetNode<M> {
    fn from(b: DropdownMenuBuilder<M>) -> Self {
        b.build()
    }
}

/// Dropdown with a host-selected submenu. The plain builder retains its
/// public fields for callers that construct it directly.
pub struct DropdownSubmenuBuilder<M> {
    menu: DropdownMenuBuilder<M>,
    focus: MenuFocus,
}

impl<M: Clone> DropdownSubmenuBuilder<M> {
    /// Navigate the active panel. Opening a parent selects its first enabled
    /// child. Closing a child restores the parent. The host dismisses the root.
    pub fn navigate(&self, current: Option<&WidgetKey>, intent: MenuIntent) -> MenuFocus {
        MenuLevel::new(
            self.menu.open,
            &self.menu.items,
            self.focus.submenu.as_ref(),
        )
        .navigate(current, intent)
    }

    /// Return the enabled focused item's message in the current panel.
    pub fn activate(&self, current: Option<&WidgetKey>) -> Option<M> {
        MenuLevel::new(
            self.menu.open,
            &self.menu.items,
            self.focus.submenu.as_ref(),
        )
        .activate(current)
    }

    /// Apply host focus and submenu state. Only an enabled focused row in the
    /// active panel receives a two-pixel theme ring.
    pub fn keyboard_focus(mut self, focus: MenuFocus) -> Self {
        self.focus = focus;
        self
    }

    /// Set the trigger label.
    pub fn trigger_label(mut self, label: impl Into<String>) -> Self {
        self.menu = self.menu.trigger_label(label);
        self
    }
    /// Append an item to the main panel.
    pub fn item(mut self, item: MenuItem<M>) -> Self {
        self.menu = self.menu.item(item);
        self
    }
    /// Append a separator to the main panel.
    pub fn separator(mut self) -> Self {
        self.menu = self.menu.separator();
        self
    }
    /// Set the host-controlled open state of the main panel.
    pub fn open(mut self, open: bool) -> Self {
        self.menu = self.menu.open(open);
        self
    }
    /// Set the trigger message.
    pub fn on_toggle(mut self, msg: M) -> Self {
        self.menu = self.menu.on_toggle(msg);
        self
    }
    /// Select a different top-level parent.
    pub fn open_submenu(mut self, key: impl Into<WidgetKey>) -> Self {
        self.focus = MenuFocus {
            submenu: Some(key.into()),
            item: None,
        };
        self
    }
    /// Build both panels when the menu is open and the parent is eligible.
    pub fn build(self) -> WidgetNode<M> {
        self.menu.build_with_submenu(&self.focus)
    }
}

impl<M: Clone> From<DropdownSubmenuBuilder<M>> for WidgetNode<M> {
    fn from(b: DropdownSubmenuBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WidgetNode;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn dropdown_menu_defaults() {
        let d = dropdown_menu::<Msg>("menu");
        assert!(d.trigger_label.is_empty());
        assert!(!d.open);
        assert!(d.items.is_empty());
    }

    #[test]
    fn dropdown_menu_closed_returns_button() {
        let node: WidgetNode<Msg> = dropdown_menu::<Msg>("menu")
            .trigger_label("File")
            .item(crate::menu_item("new", "New"))
            .open(false)
            .into();
        assert!(matches!(node, WidgetNode::Button(_)));
    }

    #[test]
    fn dropdown_menu_open_returns_popover() {
        let node: WidgetNode<Msg> = dropdown_menu::<Msg>("menu")
            .trigger_label("File")
            .item(crate::menu_item("new", "New"))
            .open(true)
            .into();
        assert!(matches!(node, WidgetNode::Popover(_)));
    }

    #[test]
    fn dropdown_menu_empty_items_closed() {
        let node: WidgetNode<Msg> = dropdown_menu::<Msg>("menu")
            .trigger_label("File")
            .open(true) // no items -> just trigger
            .into();
        assert!(matches!(node, WidgetNode::Button(_)));
    }

    #[test]
    fn dropdown_menu_items_and_separator() {
        let d = dropdown_menu::<Msg>("menu")
            .trigger_label("Edit")
            .item(crate::menu_item("undo", "Undo"))
            .separator()
            .item(crate::menu_item("redo", "Redo"));
        assert_eq!(d.items.len(), 3);
        assert!(!d.items[0].separator);
        assert!(d.items[1].separator);
        assert!(!d.items[2].separator);
    }

    #[test]
    fn dropdown_menu_open_popover_has_anchor_and_content() {
        let node: WidgetNode<Msg> = dropdown_menu::<Msg>("menu")
            .trigger_label("File")
            .item(crate::menu_item("new", "New"))
            .item(crate::menu_item("exit", "Exit"))
            .open(true)
            .into();
        let WidgetNode::Popover(p) = &node else {
            panic!("expected Popover variant");
        };
        assert_eq!(p.children.len(), 2);
        assert!(matches!(p.children[0], WidgetNode::Button(_)));
        assert!(matches!(p.children[1], WidgetNode::Card(_)));
    }

    #[test]
    fn dropdown_menu_from_conversion() {
        let d = dropdown_menu::<Msg>("m")
            .trigger_label("Edit")
            .item(crate::menu_item("undo", "Undo"))
            .open(true);
        let node: WidgetNode<Msg> = d.into();
        assert!(matches!(node, WidgetNode::Popover(_)));
    }

    #[test]
    fn dropdown_menu_renders_keyed_buttons_and_handles_disabled_and_toggle() {
        #[derive(Clone, Debug, PartialEq)]
        enum ActionMsg {
            Toggle,
            NewFile,
            Secret,
        }

        let node: WidgetNode<ActionMsg> = dropdown_menu("file_menu")
            .trigger_label("File")
            .on_toggle(ActionMsg::Toggle)
            .item(crate::menu_item("new", "New").on_click(ActionMsg::NewFile))
            .item(
                crate::menu_item("secret", "Secret")
                    .on_click(ActionMsg::Secret)
                    .disabled(true),
            )
            .open(true)
            .into();

        let WidgetNode::Popover(popover) = &node else {
            panic!("expected Popover");
        };
        let WidgetNode::Button(trigger) = &popover.children[0] else {
            panic!("expected trigger Button");
        };
        assert_eq!(trigger.activate(), Some(&ActionMsg::Toggle));

        let WidgetNode::Card(card) = &popover.children[1] else {
            panic!("expected Card");
        };
        let WidgetNode::Column(col) = &card.children[0] else {
            panic!("expected Column inside Card");
        };
        assert_eq!(col.children.len(), 2);

        let WidgetNode::Button(new_btn) = &col.children[0] else {
            panic!("expected Button for menu item");
        };
        assert_eq!(new_btn.key.as_str(), "file_menu_new");
        assert!(!new_btn.disabled);
        assert_eq!(new_btn.activate(), Some(&ActionMsg::NewFile));

        let WidgetNode::Button(secret_btn) = &col.children[1] else {
            panic!("expected Button for disabled menu item");
        };
        assert_eq!(secret_btn.key.as_str(), "file_menu_secret");
        assert!(secret_btn.disabled);
        assert_eq!(secret_btn.activate(), None);
    }

    /// ROADMAP 189: the trigger has a trailing chevron, down when closed and
    /// up when open, and reports whether the menu is expanded.
    #[test]
    fn the_trigger_shows_a_chevron_and_its_expanded_state() {
        for (open, chevron) in [
            (false, acmeui_widgets::IconName::ChevronDown),
            (true, acmeui_widgets::IconName::ChevronUp),
        ] {
            let node: WidgetNode<Msg> = dropdown_menu("d")
                .trigger_label("File")
                .item(crate::menu_item("new", "New"))
                .open(open)
                .build();
            let trigger = if open {
                node.children()[0].clone()
            } else {
                node.clone()
            };
            let WidgetNode::Button(b) = &trigger else {
                panic!("expected the trigger button");
            };
            assert_eq!(b.trailing_icon, Some(chevron), "open {open}");
            assert_eq!(
                trigger.access_state().and_then(|s| s.expanded),
                Some(open),
                "open {open}"
            );
        }
    }
}
