//! List component — vertical list of items.
//!
//! Each item can have an optional leading icon, label text, description, and
//! selected indicator.

use crate::{IconName, icon};
use acmeui_core::WidgetKey;
use acmeui_widgets::*;

// ---------------------------------------------------------------------------
// ListItem
// ---------------------------------------------------------------------------

/// Builder for a single list item.
pub struct ListItemBuilder<M> {
    pub id: WidgetKey,
    pub label: String,
    pub description: Option<String>,
    pub icon: Option<IconName>,
    pub selected: bool,
    pub disabled: bool,
    pub on_click: Option<M>,
}

/// Create a new list item builder.
pub fn list_item<M: Clone + 'static>(
    id: impl Into<WidgetKey>,
    label: impl Into<String>,
) -> ListItemBuilder<M> {
    ListItemBuilder {
        id: id.into(),
        label: label.into(),
        description: None,
        icon: None,
        selected: false,
        disabled: false,
        on_click: None,
    }
}

impl<M: Clone + 'static> ListItemBuilder<M> {
    /// Set the optional description text.
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Set the leading icon.
    pub fn icon(mut self, value: IconName) -> Self {
        self.icon = Some(value);
        self
    }

    /// Set the selected state.
    pub fn selected(mut self, value: bool) -> Self {
        self.selected = value;
        self
    }

    /// Set whether the item is disabled.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// Set the message dispatched when the item is activated.
    pub fn on_click(mut self, msg: M) -> Self {
        self.on_click = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<ListItemBuilder<M>> for WidgetNode<M> {
    fn from(b: ListItemBuilder<M>) -> Self {
        item_node(b, 4.0)
    }
}

/// The item padding of a list size (ROADMAP 177).
fn item_padding(size: crate::ControlSize) -> f32 {
    match size {
        crate::ControlSize::Xs | crate::ControlSize::Sm => 2.0,
        crate::ControlSize::Md => 4.0,
        crate::ControlSize::Lg => 6.0,
        crate::ControlSize::Xl => 8.0,
    }
}

fn item_node<M: Clone + 'static>(b: ListItemBuilder<M>, padding: f32) -> WidgetNode<M> {
    use crate::style::{ColorToken, Styled};
    // ROADMAP 131: vector icons centre on the item's line.
    let mut item_row = crate::style::Styled::items_center(row::<M>().key(b.id))
        .gap(8.0)
        .padding(padding);
    // ROADMAP 177: an enabled item sends `on_click`; a disabled one
    // sends nothing and draws its text in the disabled token. A selected
    // item reports itself selected. on_click and disabled were never
    // applied.
    if b.selected {
        item_row = item_row.access_selected(true);
    }
    if let Some(msg) = b.on_click.filter(|_| !b.disabled) {
        item_row = item_row.on_click(msg);
    }
    let (text_ink, description_ink) = if b.disabled {
        (
            Some(ColorToken::DisabledForeground),
            ColorToken::DisabledForeground,
        )
    } else {
        (None, ColorToken::MutedForeground)
    };

    // Optional leading icon
    if let Some(name) = b.icon {
        item_row = item_row.child(icon(name).size(16.0));
    }

    // Label
    let mut title = crate::label_builder::<M>(b.label);
    if let Some(ink) = text_ink {
        title = title.text_color(ink);
    }
    item_row = item_row.child(title.build());

    // Optional description, in muted text
    if let Some(desc) = b.description {
        item_row = item_row.child(
            crate::label_builder::<M>(desc)
                .text_color(description_ink)
                .build(),
        );
    }

    // Selected indicator
    if b.selected {
        item_row = item_row.child(icon(IconName::Check).size(14.0));
    }

    item_row.build()
}

// ---------------------------------------------------------------------------
// List
// ---------------------------------------------------------------------------

/// List display variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListVariant {
    #[default]
    Plain,
    Bordered,
}

/// Builder for a List component.
pub struct ListBuilder<M> {
    pub id: WidgetKey,
    pub items: Vec<ListItemBuilder<M>>,
    pub variant: ListVariant,
    pub size: crate::ControlSize,
}

/// Create a new List builder.
pub fn list<M: Clone + 'static>(id: impl Into<WidgetKey>) -> ListBuilder<M> {
    ListBuilder {
        id: id.into(),
        items: vec![],
        variant: ListVariant::Plain,
        size: crate::ControlSize::Md,
    }
}

impl<M: Clone + 'static> ListBuilder<M> {
    /// Add an item to the list.
    pub fn item(mut self, item: ListItemBuilder<M>) -> Self {
        self.items.push(item);
        self
    }

    /// Set the list variant (Plain or Bordered).
    pub fn variant(mut self, value: ListVariant) -> Self {
        self.variant = value;
        self
    }

    /// Set the list item size.
    pub fn size(mut self, value: crate::ControlSize) -> Self {
        self.size = value;
        self
    }
}

impl<M: Clone + 'static> From<ListBuilder<M>> for WidgetNode<M> {
    fn from(b: ListBuilder<M>) -> Self {
        match b.variant {
            ListVariant::Plain => {
                let mut col = column::<M>().key(b.id).gap(0.0);
                for item in b.items {
                    col = col.child(item_node(item, item_padding(b.size)));
                }
                col.build()
            }
            ListVariant::Bordered => {
                let mut card = card::<M>()
                    .key(b.id)
                    .variant(CardVariant::Outlined)
                    .gap(0.0);
                for item in b.items {
                    card = card.child(item_node(item, item_padding(b.size)));
                }
                card.build()
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::NodeId;
    use acmeui_layout::LayoutKind;

    #[derive(Clone, Debug, PartialEq)]
    #[allow(dead_code)]
    enum TestMsg {
        ItemClicked,
    }

    #[test]
    fn list_item_builder_defaults() {
        let item = list_item::<TestMsg>("i1", "Home");
        assert_eq!(item.label, "Home");
        assert!(item.description.is_none());
        assert!(item.icon.is_none());
        assert!(!item.selected);
        assert!(!item.disabled);
        assert!(item.on_click.is_none());
    }

    #[test]
    fn list_item_builds_row_with_label() {
        let node: WidgetNode<TestMsg> = list_item("i1", "Settings").into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row variant");
        };
        assert_eq!(container.key.as_ref().unwrap().as_str(), "i1");
        // At minimum one child: the label
        assert!(!container.children.is_empty());
    }

    #[test]
    fn list_item_icon_and_description() {
        let node: WidgetNode<TestMsg> = list_item("i1", "Files")
            .icon(IconName::Folder)
            .description("12 items")
            .into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row variant");
        };
        // icon + label + description = 3 children
        assert_eq!(container.children.len(), 3);
    }

    #[test]
    fn list_item_selected_shows_check() {
        let node: WidgetNode<TestMsg> = list_item("i1", "Selected").selected(true).into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row variant");
        };
        // label + check icon = 2 children (no icon, no description)
        assert_eq!(container.children.len(), 2);
        // The last child is the vector Check icon (ROADMAP 131).
        assert!(crate::foundations::icon::is_icon(
            &container.children[1],
            IconName::Check
        ));
    }

    #[test]
    fn list_plain_builds_column() {
        let node: WidgetNode<TestMsg> = list("mylist")
            .item(list_item("a", "Alpha"))
            .item(list_item("b", "Beta"))
            .into();
        let WidgetNode::Column(c) = &node else {
            panic!("expected Column variant");
        };
        assert_eq!(c.key.as_ref().unwrap().as_str(), "mylist");
        assert_eq!(c.children.len(), 2);
    }

    #[test]
    fn list_bordered_builds_card() {
        let node: WidgetNode<TestMsg> = list("blist")
            .variant(ListVariant::Bordered)
            .item(list_item("a", "Item A"))
            .into();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card variant for bordered list");
        };
        assert_eq!(c.children.len(), 1);
    }

    #[test]
    fn list_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = list("l")
            .item(list_item("a", "Alpha"))
            .item(list_item("b", "Beta"))
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert_eq!(layout.children.len(), 2);
        for child in &layout.children {
            assert!(!child.children.is_empty());
        }
    }

    /// ROADMAP 177: an enabled item sends `on_click`; a disabled one sends
    /// nothing and draws its text in the disabled token.
    #[test]
    fn enabled_items_send_on_click_and_disabled_items_are_muted() {
        use crate::style::ColorToken as T;
        #[derive(Clone, Debug, PartialEq)]
        enum Msg {
            Open,
        }
        let text = |node: &WidgetNode<Msg>, i: usize| match &node.children()[i] {
            WidgetNode::Label(l) => l.style.text_color,
            _ => panic!("expected a label"),
        };
        let on: WidgetNode<Msg> = list_item("a", "Inbox")
            .description("12 unread")
            .on_click(Msg::Open)
            .into();
        let WidgetNode::Row(r) = &on else {
            panic!("expected Row");
        };
        assert_eq!(r.message, Some(Msg::Open));
        assert_eq!(
            (text(&on, 0), text(&on, 1)),
            (None, Some(T::MutedForeground))
        );

        let off: WidgetNode<Msg> = list_item("a", "Inbox")
            .description("12 unread")
            .on_click(Msg::Open)
            .disabled(true)
            .into();
        let WidgetNode::Row(r) = &off else {
            panic!("expected Row");
        };
        assert_eq!(r.message, None);
        let disabled = Some(T::DisabledForeground);
        assert_eq!((text(&off, 0), text(&off, 1)), (disabled, disabled));
    }

    /// ROADMAP 177: a selected item reports itself selected.
    #[test]
    fn a_selected_item_reports_itself_selected() {
        let node: WidgetNode<TestMsg> = list_item("a", "A").selected(true).into();
        assert_eq!(node.access_state().and_then(|s| s.selected), Some(true));
        let node: WidgetNode<TestMsg> = list_item("a", "A").into();
        assert_eq!(node.access_state().and_then(|s| s.selected), None);
    }

    /// ROADMAP 177: the list size sets each item's padding.
    #[test]
    fn the_list_size_sets_item_padding() {
        for (size, pad) in [
            (crate::ControlSize::Sm, 2.0),
            (crate::ControlSize::Md, 4.0),
            (crate::ControlSize::Lg, 6.0),
            (crate::ControlSize::Xl, 8.0),
        ] {
            for variant in [ListVariant::Plain, ListVariant::Bordered] {
                let node: WidgetNode<TestMsg> = list("l")
                    .item(list_item("a", "A"))
                    .variant(variant)
                    .size(size)
                    .into();
                let WidgetNode::Row(r) = &node.children()[0] else {
                    panic!("expected the item row");
                };
                assert_eq!(r.padding, acmeui_layout::Edges::all(pad), "{size:?}");
            }
        }
    }
}
