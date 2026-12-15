//! BottomNavigation — desktop bottom navigation bar.
//! Aligns with MUI Bottom Navigation component.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// A single bottom navigation action.
#[derive(Clone, Debug)]
pub struct BottomNavigationAction {
    pub label: String,
    pub icon: Option<crate::IconName>,
}

impl BottomNavigationAction {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
        }
    }

    pub fn icon(mut self, value: crate::IconName) -> Self {
        self.icon = Some(value);
        self
    }
}

/// Builder for a bottom navigation bar.
pub struct BottomNavigationBuilder<M> {
    pub id: WidgetKey,
    pub actions: Vec<BottomNavigationAction>,
    pub selected_index: usize,
    pub show_labels: bool,
    pub on_select: Option<fn(usize) -> M>,
}

/// Create a bottom navigation builder.
pub fn bottom_navigation<M: Clone + 'static>() -> BottomNavigationBuilder<M> {
    BottomNavigationBuilder {
        id: WidgetKey::from("bottom_navigation"),
        actions: Vec::new(),
        selected_index: 0,
        show_labels: true,
        on_select: None,
    }
}

impl<M: Clone + 'static> BottomNavigationBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn action(mut self, action: BottomNavigationAction) -> Self {
        self.actions.push(action);
        self
    }

    pub fn selected_index(mut self, index: usize) -> Self {
        self.selected_index = index;
        self
    }

    pub fn show_labels(mut self, value: bool) -> Self {
        self.show_labels = value;
        self
    }

    /// Build each action's selection message from its zero-based index.
    /// Without this callback, actions remain passive labels. The host owns
    /// `selected_index`; dispatching a message does not change it here.
    pub fn on_select(mut self, f: fn(usize) -> M) -> Self {
        self.on_select = Some(f);
        self
    }
}

impl<M: Clone + 'static> From<BottomNavigationBuilder<M>> for WidgetNode<M> {
    fn from(b: BottomNavigationBuilder<M>) -> Self {
        let action_prefix = b.id.as_str().to_owned();
        let mut row = crate::row::<M>()
            .key(b.id)
            .gap(8.0)
            .padding(8.0)
            .height(56.0);

        for (i, action) in b.actions.iter().enumerate() {
            let is_selected = i == b.selected_index;
            let child = if let Some(message) = b.on_select {
                // ROADMAP 131: a vector icon and the plain label; the current
                // destination shows in the selected colours and is reported
                // as current, so neither carries a text marker.
                let shown = if b.show_labels {
                    action.label.clone()
                } else {
                    String::new()
                };
                let mut button = crate::button(format!("{action_prefix}:action:{i}"), shown)
                    .with_navigation_item(&action.label, is_selected)
                    .selected(is_selected);
                if let Some(icon) = action.icon {
                    button = button.leading_icon(icon);
                }
                button.on_click(message(i))
            } else {
                // ROADMAP 139: a passive item is named by its label and
                // reports the current page, with a vector icon and a plain
                // label, not "ⓘ ▣ Label" text. The selected one is
                // underlined, a cue that is not colour alone.
                use crate::style::{AccessCurrent, Styled};
                let mut item = crate::row::<M>()
                    .gap(4.0)
                    .items_center()
                    .access_name(action.label.clone());
                if is_selected {
                    item = item.access_current(AccessCurrent::Page);
                }
                if let Some(icon) = action.icon {
                    item = item.child(crate::foundations::icon::icon::<M>(icon).size(16.0).build());
                }
                if b.show_labels {
                    let mut text = crate::label_builder::<M>(action.label.clone()).decorative();
                    if is_selected {
                        text = text.underline();
                    }
                    item = item.child(text.build());
                }
                item.build()
            };
            row = row.child(child);
        }
        row.build()
    }
}

#[cfg(test)]
#[path = "bottom_navigation_tests.rs"]
mod conversion_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Selected(usize),
    }

    fn select_msg(i: usize) -> Msg {
        Msg::Selected(i)
    }

    #[test]
    fn bottom_navigation_produces_row() {
        let node: WidgetNode<Msg> = bottom_navigation()
            .action(BottomNavigationAction::new("Home"))
            .into();
        assert!(matches!(node, WidgetNode::Row(_)));
    }

    #[test]
    fn bottom_navigation_child_count() {
        let node: WidgetNode<Msg> = bottom_navigation()
            .action(BottomNavigationAction::new("Home").icon(crate::IconName::User))
            .action(BottomNavigationAction::new("Search").icon(crate::IconName::Search))
            .action(BottomNavigationAction::new("Settings").icon(crate::IconName::Settings))
            .into();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row");
        };
        assert_eq!(r.children.len(), 3);
    }

    #[test]
    fn bottom_navigation_selected_index() {
        let b = bottom_navigation::<Msg>().selected_index(2);
        assert_eq!(b.selected_index, 2);
    }

    #[test]
    fn bottom_navigation_on_select_emits_selected_with_index() {
        let b = bottom_navigation::<Msg>().on_select(select_msg);
        assert_eq!(b.on_select.map(|f| f(3)), Some(Msg::Selected(3)));
    }
}
