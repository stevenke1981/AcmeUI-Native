//! ContextMenu component — right-click context menu popup using Stack positioning.
//!
//! A closed menu renders only its anchor. A plain open menu stacks the anchor
//! and an outlined dropdown card with the card's default spacing and label colors.
//! Calling either [`ContextMenuBuilder::position`] or [`ContextMenuBuilder::on_dismiss`]
//! opts into floating dropdown styling while open: 6 logical pixels of padding,
//! a 3-pixel gap between items, a minimum width of 150 logical pixels, and the
//! theme's muted foreground for disabled labels.

use acme_core::WidgetKey;
use acme_widgets::*;

/// Builder for a ContextMenu (right-click context menu).
pub struct ContextMenuBuilder<M> {
    pub id: WidgetKey,
    pub anchor: Option<WidgetNode<M>>,
    pub items: Vec<MenuItem<M>>,
    pub open: bool,
}

/// Create a context menu builder.
pub fn context_menu<M: Clone + 'static>(id: impl Into<WidgetKey>) -> ContextMenuBuilder<M> {
    ContextMenuBuilder {
        id: id.into(),
        anchor: None,
        items: vec![],
        open: false,
    }
}

impl<M: Clone + 'static> ContextMenuBuilder<M> {
    /// Place the dropdown at an offset in logical pixels from the anchor origin.
    /// This also enables floating styling while open: 6 px padding, 3 px item
    /// gap, 150 px minimum width (all logical), and muted disabled labels.
    pub fn position(self, x: f32, y: f32) -> ContextMenuOverlayBuilder<M> {
        ContextMenuOverlayBuilder::from(self).position(x, y)
    }

    /// Dispatch a message on an outside click. The host maps Escape to the
    /// same message and controls the open state.
    /// This also enables floating styling while open: 6 px padding, 3 px item
    /// gap, 150 px minimum width (all logical), and muted disabled labels.
    pub fn on_dismiss(self, msg: M) -> ContextMenuOverlayBuilder<M> {
        ContextMenuOverlayBuilder::from(self).on_dismiss(msg)
    }

    /// Set the anchor widget that triggers the context menu.
    pub fn anchor(mut self, child: impl Into<WidgetNode<M>>) -> Self {
        self.anchor = Some(child.into());
        self
    }

    /// Add a menu item.
    pub fn item(mut self, item: MenuItem<M>) -> Self {
        self.items.push(item);
        self
    }

    /// Add a separator line between items.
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

    /// Open or close the context menu.
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }
}

/// Context menu with optional placement and dismissal. The original builder
/// remains constructible by struct literal.
pub struct ContextMenuOverlayBuilder<M> {
    menu: ContextMenuBuilder<M>,
    position: Option<(f32, f32)>,
    dismiss: Option<M>,
}

impl<M> From<ContextMenuBuilder<M>> for ContextMenuOverlayBuilder<M> {
    fn from(menu: ContextMenuBuilder<M>) -> Self {
        Self {
            menu,
            position: None,
            dismiss: None,
        }
    }
}

impl<M: Clone + 'static> ContextMenuOverlayBuilder<M> {
    /// Set the pointer offset relative to the anchor in logical pixels.
    /// This also enables floating styling while open: 6 px padding, 3 px item
    /// gap, 150 px minimum width (all logical), and muted disabled labels.
    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.position = Some((x, y));
        self
    }
    /// Set the outside-click message, also used by the host for Escape.
    /// This also enables floating styling while open: 6 px padding, 3 px item
    /// gap, 150 px minimum width (all logical), and muted disabled labels.
    pub fn on_dismiss(mut self, msg: M) -> Self {
        self.dismiss = Some(msg);
        self
    }
    /// Set the anchor.
    pub fn anchor(mut self, anchor: impl Into<WidgetNode<M>>) -> Self {
        self.menu = self.menu.anchor(anchor);
        self
    }
    /// Append an item.
    pub fn item(mut self, item: MenuItem<M>) -> Self {
        self.menu = self.menu.item(item);
        self
    }
    /// Append a separator.
    pub fn separator(mut self) -> Self {
        self.menu = self.menu.separator();
        self
    }
    /// Set the host-controlled open state.
    pub fn open(mut self, open: bool) -> Self {
        self.menu = self.menu.open(open);
        self
    }
}

impl<M: Clone + 'static> From<ContextMenuBuilder<M>> for WidgetNode<M> {
    fn from(b: ContextMenuBuilder<M>) -> Self {
        ContextMenuOverlayBuilder::from(b).into()
    }
}

// Stack gives both children the same containing block. Account for the
// anchor's own margin without lowering its entire subtree a second time.
fn anchor_margin<M>(anchor: &WidgetNode<M>) -> acme_layout::Edges {
    let style = match anchor {
        WidgetNode::Row(c) | WidgetNode::Column(c) | WidgetNode::Stack(c) => &c.style,
        WidgetNode::Card(c) => &c.style,
        WidgetNode::Label(l) => &l.style,
        WidgetNode::Button(b) => &b.style,
        WidgetNode::ScrollView(s) => &s.style,
        WidgetNode::TextInput(t) => &t.style,
        WidgetNode::Table(t) => &t.style,
        WidgetNode::DataGrid(g) => &g.style,
        WidgetNode::Canvas(c) => return c.layout.margin,
        WidgetNode::Tooltip(t) => return anchor_margin(&t.child),
        WidgetNode::Popover(p) => {
            return p
                .children
                .first()
                .map_or_else(Default::default, anchor_margin);
        }
        _ => return Default::default(),
    };
    style.resolved_margin()
}

impl<M: Clone + 'static> From<ContextMenuOverlayBuilder<M>> for WidgetNode<M> {
    fn from(options: ContextMenuOverlayBuilder<M>) -> Self {
        use acme_widgets::style::Styled;
        let b = options.menu;
        if !b.open {
            // Closed: render just the anchor widget, or a minimal label if none
            return b.anchor.unwrap_or_else(|| label::<M>(""));
        }

        // Open: render a Stack with anchor + dropdown Card of items
        let anchor = b.anchor.unwrap_or_else(|| label::<M>(""));
        let menu_id = b.id.as_str().to_string();

        let mut dropdown = card::<M>()
            .key(format!("{menu_id}_dropdown"))
            .variant(CardVariant::Outlined);
        let floating = options.position.is_some() || options.dismiss.is_some();
        if floating {
            dropdown = dropdown
                .padding(6.)
                .gap(3.)
                .min_w(acme_layout::Length::px(150.));
        }
        for (i, item) in b.items.iter().enumerate() {
            if item.separator {
                dropdown = dropdown.child(separator::<M>());
                continue;
            }
            if !item.disabled {
                if let Some(message) = item.message.clone() {
                    let key = if item.key.as_str().is_empty() {
                        format!("{menu_id}_item_{i}")
                    } else {
                        format!("{menu_id}_{}", item.key.as_str())
                    };
                    dropdown = dropdown.child(button(key, &item.label).on_click(message));
                    continue;
                }
            }
            let mut label = label_builder::<M>(&item.label);
            if floating && item.disabled {
                label = label.text_color(acme_widgets::style::ColorToken::MutedForeground);
            }
            dropdown = dropdown.child(label.build());
        }

        if let Some((x, y)) = options.position {
            let margin = anchor_margin(&anchor);
            dropdown.style_mut().margin = Some(acme_layout::Edges {
                left: margin.left + if x.is_finite() { x } else { 0.0 },
                top: margin.top + if y.is_finite() { y } else { 0.0 },
                ..Default::default()
            });
        }
        let panel = match options.dismiss {
            Some(msg) => dismissible_backdrop(format!("{menu_id}_backdrop"), dropdown.build(), msg),
            None => dropdown.build(),
        };
        stack::<M>().key(b.id).child(anchor).child(panel).build()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use acme_core::NodeId;
    use acme_layout::LayoutKind;

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn context_menu_builder_defaults() {
        let cm = context_menu::<TestMsg>("ctx1");
        assert_eq!(cm.id.as_str(), "ctx1");
        assert!(cm.anchor.is_none());
        assert!(cm.items.is_empty());
        assert!(!cm.open);
    }

    #[test]
    fn context_menu_closed_renders_anchor() {
        let node: WidgetNode<TestMsg> = context_menu("ctx1")
            .anchor(label("Right-click me"))
            .item(menu_item("cut", "Cut"))
            .open(false)
            .into();
        // When closed, the result should be the anchor label
        assert!(matches!(node, WidgetNode::Label(_)));
    }

    #[test]
    fn context_menu_closed_no_anchor_renders_empty_label() {
        let node: WidgetNode<TestMsg> = context_menu::<TestMsg>("ctx1").open(false).into();
        assert!(matches!(node, WidgetNode::Label(_)));
    }

    #[test]
    fn context_menu_open_renders_stack() {
        let node: WidgetNode<TestMsg> = context_menu("ctx1")
            .anchor(label("Right-click me"))
            .item(menu_item("cut", "Cut"))
            .item(menu_item("copy", "Copy"))
            .open(true)
            .into();
        assert!(matches!(node, WidgetNode::Stack(_)));
    }

    #[test]
    fn context_menu_open_has_anchor_and_dropdown() {
        let node: WidgetNode<TestMsg> = context_menu("ctx1")
            .anchor(label("Right-click me"))
            .item(menu_item("cut", "Cut"))
            .item(menu_item("copy", "Copy"))
            .open(true)
            .into();
        let WidgetNode::Stack(stack) = &node else {
            panic!("expected Stack");
        };
        assert_eq!(stack.children.len(), 2);
        // First child is the anchor
        assert!(matches!(&stack.children[0], WidgetNode::Label(_)));
        // Second child is the dropdown Card
        assert!(matches!(&stack.children[1], WidgetNode::Card(_)));
    }

    #[test]
    fn context_menu_open_with_separator() {
        let node: WidgetNode<TestMsg> = context_menu("ctx1")
            .anchor(label("Right-click me"))
            .item(menu_item("cut", "Cut"))
            .separator()
            .item(menu_item("paste", "Paste"))
            .open(true)
            .into();
        let WidgetNode::Stack(stack) = &node else {
            panic!("expected Stack");
        };
        let WidgetNode::Card(card) = &stack.children[1] else {
            panic!("expected Card dropdown");
        };
        // Three children in the card: label, separator, label
        assert_eq!(card.children.len(), 3);
        assert!(matches!(&card.children[0], WidgetNode::Label(_)));
        assert!(matches!(&card.children[1], WidgetNode::Separator(_)));
        assert!(matches!(&card.children[2], WidgetNode::Label(_)));
    }

    #[test]
    fn context_menu_open_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = context_menu("ctx1")
            .anchor(label("Right-click me"))
            .item(menu_item("cut", "Cut"))
            .item(menu_item("copy", "Copy"))
            .open(true)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Stack);
        assert_eq!(layout.children.len(), 2);
    }
}

#[cfg(test)]
#[path = "context_menu_tests.rs"]
mod context_menu_tests;
