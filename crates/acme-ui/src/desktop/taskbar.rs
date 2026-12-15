//! Taskbar component — a desktop-style taskbar with start button,
//! window buttons, and system tray area.
//!
//! Renders as a horizontal Row inside a muted Card bar across the bottom.
//! Suitable for desktop application shells.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// A taskbar item representing a window or application.
#[derive(Clone, Debug)]
pub struct TaskbarItem {
    pub label: String,
    pub active: bool,
}

impl TaskbarItem {
    /// Create a new taskbar window item.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            active: false,
        }
    }

    /// Mark this item as the active window.
    pub fn active(mut self, value: bool) -> Self {
        self.active = value;
        self
    }
}

/// Builder for a desktop taskbar.
pub struct TaskbarBuilder<M> {
    pub id: WidgetKey,
    pub items: Vec<TaskbarItem>,
    pub start_label: String,
    pub tray_icons: Vec<crate::WidgetNode<M>>,
    pub height: f32,
    pub show_start: bool,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a taskbar builder.
pub fn taskbar<M: Clone + 'static>(id: impl Into<WidgetKey>) -> TaskbarBuilder<M> {
    TaskbarBuilder {
        id: id.into(),
        items: vec![],
        start_label: "Start".to_string(),
        tray_icons: vec![],
        height: 40.0,
        show_start: true,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> TaskbarBuilder<M> {
    /// Set the Start button label.
    pub fn start_label(mut self, value: impl Into<String>) -> Self {
        self.start_label = value.into();
        self
    }

    /// Add a taskbar window item.
    pub fn item(mut self, entry: TaskbarItem) -> Self {
        self.items.push(entry);
        self
    }

    /// Add a tray icon widget.
    pub fn tray_icon(mut self, icon: impl Into<crate::WidgetNode<M>>) -> Self {
        self.tray_icons.push(icon.into());
        self
    }

    /// Set the taskbar height.
    pub fn height(mut self, value: f32) -> Self {
        self.height = value;
        self
    }

    /// Show/hide the Start button.
    pub fn show_start(mut self, value: bool) -> Self {
        self.show_start = value;
        self
    }

    /// Build the taskbar widget.
    pub fn build(self) -> WidgetNode<M> {
        let id = self.id.as_str().to_string();
        use crate::style::Styled;
        let mut row = crate::row::<M>()
            .key(self.id.clone())
            .gap(4.0)
            .items_center();

        // Start button. Keys carry the taskbar id: fixed keys gave two
        // taskbars the same retained identity.
        if self.show_start {
            row = row.child(crate::button(format!("{id}_start"), &self.start_label).primary());
        }

        // Window items. The active window is exposed as a pressed button
        // (ROADMAP 126, owner decision), not only drawn in the primary colour.
        for (i, item) in self.items.iter().enumerate() {
            let btn = crate::button(format!("{id}_item_{i}"), &item.label)
                .with_accessibility_toggled(item.active);
            let btn = if item.active { btn.primary() } else { btn };
            row = row.child(btn);
        }

        // Spacer before tray. ROADMAP 182: it grows, so the tray sits at the
        // right; an empty row took no space.
        row = row.child(crate::row::<M>().flex_1().build());

        // Tray icons
        for icon in self.tray_icons {
            row = row.child(icon);
        }

        // Wrap in a Card with the inner row
        // ROADMAP 182: the bar is at least `height` tall with its items
        // centred; `height` was never applied.
        crate::card::<M>()
            .variant(crate::CardVariant::Muted)
            .border_radius(0.0)
            .padding(4.0)
            .min_h(crate::Length::Px(self.height))
            .justify_center()
            .child(row.build())
            .build()
    }
}

impl<M: Clone + 'static> From<TaskbarBuilder<M>> for WidgetNode<M> {
    fn from(b: TaskbarBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::NodeId;
    use acmeui_layout::{LayoutEngine, WidgetLayoutContext};

    fn test_context() -> WidgetLayoutContext {
        WidgetLayoutContext {
            body_font_size: 16.0,
            body_line_height: 22.0,
            label_font_size: 14.0,
            control_height: 32.0,
            scale_factor: 1.0,
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn taskbar_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = taskbar("tb").build();
        let ctx = test_context();
        let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
        let snapshot = LayoutEngine::new()
            .compute(&layout, (800.0, 600.0))
            .unwrap();
        let rect = snapshot.get(NodeId::new(1)).unwrap();
        assert!(rect.width > 0.0);
        assert!(rect.height > 0.0);
    }

    #[test]
    fn taskbar_with_items() {
        let node: WidgetNode<TestMsg> = taskbar("tb")
            .item(TaskbarItem::new("Terminal"))
            .item(TaskbarItem::new("Browser").active(true))
            .tray_icon(crate::label::<TestMsg>("🔊"))
            .build();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card")
        };
        let WidgetNode::Row(r) = &c.children[0] else {
            panic!("expected Row")
        };
        // start button + 2 items + spacer + 1 tray icon = 5 children
        assert_eq!(r.children.len(), 5);
    }

    #[test]
    fn taskbar_no_start_button() {
        let node: WidgetNode<TestMsg> = taskbar("tb").show_start(false).build();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card")
        };
        let WidgetNode::Row(r) = &c.children[0] else {
            panic!("expected Row")
        };
        // spacer only (no start, no items, no tray)
        assert_eq!(r.children.len(), 1);
    }

    #[test]
    fn taskbar_builder_defaults() {
        let t = taskbar::<TestMsg>("tb");
        assert_eq!(t.start_label, "Start");
        assert!(t.show_start);
        assert!(t.items.is_empty());
        assert!(t.tray_icons.is_empty());
        assert!((t.height - 40.0).abs() < f32::EPSILON);
    }

    #[test]
    fn taskbar_stores_items() {
        let t = taskbar::<TestMsg>("tb")
            .item(TaskbarItem::new("App1"))
            .item(TaskbarItem::new("App2").active(true));
        assert_eq!(t.items.len(), 2);
        assert!(t.items[1].active);
    }

    #[test]
    fn taskbar_tray_icons() {
        let t = taskbar::<TestMsg>("tb")
            .tray_icon(crate::label::<TestMsg>("🔊"))
            .tray_icon(crate::label::<TestMsg>("📶"));
        assert_eq!(t.tray_icons.len(), 2);
    }

    /// ROADMAP 118: button keys carry the taskbar id, and the active window
    /// item is exposed as selected.
    #[test]
    fn keys_carry_the_id_and_the_active_item_is_selected() {
        let node: WidgetNode<TestMsg> = taskbar("tb")
            .item(TaskbarItem::new("Notes").active(true))
            .item(TaskbarItem::new("Mail"))
            .build();
        let WidgetNode::Card(card) = &node else {
            panic!("expected Card");
        };
        let buttons: Vec<&acmeui_widgets::Button<TestMsg>> = card.children[0]
            .children()
            .iter()
            .filter_map(|child| match child {
                WidgetNode::Button(b) => Some(b),
                _ => None,
            })
            .collect();
        let keys: Vec<&str> = buttons.iter().map(|b| b.key.as_str()).collect();
        assert_eq!(keys, ["tb_start", "tb_item_0", "tb_item_1"]);
        // ROADMAP 126: the active window is a pressed toggle button.
        assert_eq!(buttons[1].accessibility_toggled(), Some(true));
        assert_eq!(buttons[2].accessibility_toggled(), Some(false));
        assert_eq!(buttons[1].accessibility_selected(), None, "not a tab");
    }

    /// ROADMAP 182: the bar is at least `height` tall with its items
    /// centred, and the spacer before the tray grows.
    #[test]
    fn the_bar_takes_its_height_and_the_spacer_grows() {
        let node: WidgetNode<TestMsg> = taskbar("t")
            .height(56.0)
            .item(TaskbarItem::new("Notes"))
            .build();
        let WidgetNode::Card(card) = &node else {
            panic!("expected Card");
        };
        assert_eq!(card.style.min_height, Some(crate::Length::Px(56.0)));
        assert_eq!(
            card.style.justify_content,
            Some(acmeui_layout::JustifyContent::Center)
        );
        let WidgetNode::Row(row) = &card.children[0] else {
            panic!("expected the inner row");
        };
        assert_eq!(
            row.style.align_items,
            Some(acmeui_layout::AlignItems::Center)
        );
        // Start button, one item, then the spacer.
        let WidgetNode::Row(spacer) = &row.children[2] else {
            panic!("expected the spacer");
        };
        assert_eq!(spacer.style.flex_grow, Some(1.0));
    }
}
