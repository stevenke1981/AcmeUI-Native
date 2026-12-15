//! ToggleGroup — group of toggle buttons with single or multiple selection.
//! Aligns with shadcn/ui Toggle Group.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// Selection mode for the toggle group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleGroupMode {
    #[default]
    Single,
    Multiple,
}

/// A single toggle item.
#[derive(Clone, Debug)]
pub struct ToggleItem {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

impl ToggleItem {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
}

/// Builder for a toggle group.
pub struct ToggleGroupBuilder<M> {
    pub id: WidgetKey,
    pub items: Vec<ToggleItem>,
    pub selected: Vec<String>,
    pub mode: ToggleGroupMode,
    pub on_select: Option<fn(&str) -> M>,
}

/// Create a toggle group builder.
pub fn toggle_group<M: Clone + 'static>() -> ToggleGroupBuilder<M> {
    ToggleGroupBuilder {
        id: WidgetKey::from("toggle_group"),
        items: Vec::new(),
        selected: Vec::new(),
        mode: ToggleGroupMode::Single,
        on_select: None,
    }
}

impl<M: Clone + 'static> ToggleGroupBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn item(mut self, item: ToggleItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn selected(mut self, values: Vec<impl Into<String>>) -> Self {
        self.selected = values.into_iter().map(Into::into).collect();
        self
    }

    pub fn mode(mut self, value: ToggleGroupMode) -> Self {
        self.mode = value;
        self
    }

    pub fn on_select(mut self, f: fn(&str) -> M) -> Self {
        self.on_select = Some(f);
        self
    }
}

impl<M: Clone + 'static> From<ToggleGroupBuilder<M>> for WidgetNode<M> {
    fn from(b: ToggleGroupBuilder<M>) -> Self {
        // ROADMAP 126: each item is a toggle button that reports pressed and
        // sends `on_select`. Items were labels that read "▢ Left", and
        // `on_select` was never sent.
        let id = b.id.as_str().to_string();
        let mut row = crate::row::<M>().key(b.id).gap(4.0).padding(4.0);
        for item in &b.items {
            let is_selected = b.selected.contains(&item.value);
            let key = format!("{id}_{}", item.value);
            let button = crate::button::<M>(key.as_str(), item.label.as_str())
                .variant(if is_selected {
                    acmeui_widgets::ButtonVariant::Primary
                } else {
                    acmeui_widgets::ButtonVariant::Ghost
                })
                .with_accessibility_toggled(is_selected)
                .disabled(item.disabled);
            let node: WidgetNode<M> = match b.on_select {
                Some(select) => button.on_click(select(&item.value)),
                None => button.into(),
            };
            row = row.child(node);
        }
        row.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Selected(String),
    }

    fn select_msg(v: &str) -> Msg {
        Msg::Selected(v.to_string())
    }

    #[test]
    fn toggle_group_produces_row() {
        let node: WidgetNode<Msg> = toggle_group()
            .item(ToggleItem::new("b", "Bold"))
            .item(ToggleItem::new("i", "Italic"))
            .into();
        assert!(matches!(node, WidgetNode::Row(_)));
    }

    #[test]
    fn toggle_group_child_count() {
        let node: WidgetNode<Msg> = toggle_group()
            .item(ToggleItem::new("a", "A"))
            .item(ToggleItem::new("b", "B"))
            .item(ToggleItem::new("c", "C"))
            .into();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row");
        };
        assert_eq!(r.children.len(), 3);
    }

    #[test]
    fn toggle_group_mode_default_single() {
        let b = toggle_group::<Msg>();
        assert_eq!(b.mode, ToggleGroupMode::Single);
    }

    #[test]
    fn toggle_group_on_select_emits_selected_with_value() {
        let b = toggle_group::<Msg>().on_select(select_msg);
        assert_eq!(
            b.on_select.map(|f| f("i")),
            Some(Msg::Selected("i".to_string()))
        );
    }

    /// ROADMAP 126: items are toggle buttons that report pressed and send
    /// `on_select`; they were labels reading "▢ Left".
    #[test]
    fn items_are_pressed_toggle_buttons_that_select() {
        let node: WidgetNode<Msg> = toggle_group()
            .key("align")
            .item(ToggleItem::new("left", "Left"))
            .item(ToggleItem::new("right", "Right").disabled(true))
            .selected(vec!["right".to_string()])
            .on_select(select_msg)
            .into();
        let buttons: Vec<_> = node
            .children()
            .iter()
            .map(|c| match c {
                WidgetNode::Button(b) => b,
                other => panic!("expected Button, got {other:?}"),
            })
            .collect();
        assert_eq!(buttons[0].label, "Left");
        assert_eq!(buttons[0].accessibility_toggled(), Some(false));
        assert_eq!(buttons[1].accessibility_toggled(), Some(true));
        assert_eq!(buttons[1].key.as_str(), "align_right");
        assert_eq!(buttons[0].activate(), Some(&Msg::Selected("left".into())));
        assert!(buttons[1].disabled && buttons[1].activate().is_none());
    }
}
