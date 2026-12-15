//! ActionSheet component — a mobile-style bottom action sheet that
//! presents a list of action options.
//!
//! Renders as a Card with action rows. Each action shows a label
//! and optional icon. A cancel button is optionally rendered at the bottom.
//!
//! Clicking an enabled action sends `on_select(index)`, where `index` counts
//! every added action, disabled ones included. Disabled actions are disabled
//! buttons and send nothing; destructive actions use the Danger variant.

use crate::WidgetNode;
use crate::style::{ColorToken, Styled};
use acmeui_core::WidgetKey;

/// A single action in the action sheet.
#[derive(Clone, Debug)]
pub struct ActionItem {
    pub label: String,
    pub destructive: bool,
    pub disabled: bool,
}

impl ActionItem {
    /// Create a normal action item.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            destructive: false,
            disabled: false,
        }
    }

    /// Mark this action as destructive (the theme's danger styling).
    pub fn destructive(mut self, value: bool) -> Self {
        self.destructive = value;
        self
    }

    /// Mark this action as disabled.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
}

/// Builder for an action sheet.
pub struct ActionSheetBuilder<M> {
    pub id: WidgetKey,
    pub title: Option<String>,
    pub actions: Vec<ActionItem>,
    pub show_cancel: bool,
    pub cancel_label: String,
    pub on_select: Option<fn(usize) -> M>,
    /// Sent by the Cancel button (ROADMAP 127).
    pub on_cancel: Option<M>,
    _phantom: std::marker::PhantomData<M>,
}

/// Create an action sheet builder.
pub fn action_sheet<M: Clone + 'static>(id: impl Into<WidgetKey>) -> ActionSheetBuilder<M> {
    ActionSheetBuilder {
        id: id.into(),
        title: None,
        actions: vec![],
        show_cancel: true,
        cancel_label: "Cancel".to_string(),
        on_select: None,
        on_cancel: None,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> ActionSheetBuilder<M> {
    /// Set the action sheet title.
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Add an action item.
    pub fn action(mut self, item: ActionItem) -> Self {
        self.actions.push(item);
        self
    }

    /// Show/hide the cancel button.
    pub fn show_cancel(mut self, value: bool) -> Self {
        self.show_cancel = value;
        self
    }

    /// Set the cancel button label.
    pub fn cancel_label(mut self, value: impl Into<String>) -> Self {
        self.cancel_label = value.into();
        self
    }

    /// Set the callback for action selection (index → message).
    pub fn on_select(mut self, callback: fn(usize) -> M) -> Self {
        self.on_select = Some(callback);
        self
    }

    /// Set the message the Cancel button sends. ROADMAP 127: Cancel sent
    /// nothing before.
    pub fn on_cancel(mut self, msg: M) -> Self {
        self.on_cancel = Some(msg);
        self
    }

    /// Build the action sheet widget.
    pub fn build(self) -> WidgetNode<M> {
        let mut col = crate::column::<M>().key(self.id.clone()).gap(4.0);

        // Optional title
        if let Some(t) = &self.title {
            col = col.child(
                crate::label_builder(t)
                    .font_size(14.0)
                    .text_color(ColorToken::MutedForeground)
                    .build(),
            );
        }

        for (i, action) in self.actions.iter().enumerate() {
            let btn_key = format!("{}_action_{}", self.id.as_str(), i);
            let mut btn = crate::button(btn_key.as_str(), &action.label).disabled(action.disabled);
            if action.destructive {
                btn = btn.variant(crate::ButtonVariant::Danger);
            }
            // A disabled button never activates, so it sends nothing.
            col = col.child(match self.on_select {
                Some(on_select) => btn.on_click(on_select(i)),
                None => btn.into(),
            });
        }

        // Cancel button (separated)
        if self.show_cancel {
            let cancel_key = format!("{}_cancel", self.id.as_str());
            let cancel = crate::button(cancel_key.as_str(), &self.cancel_label);
            col = col.child(match self.on_cancel {
                Some(msg) => cancel.on_click(msg),
                None => cancel.into(),
            });
        }

        crate::card::<M>()
            .variant(crate::CardVariant::Elevated)
            .padding(12.0)
            .child(col)
            .build()
    }
}

impl<M: Clone + 'static> From<ActionSheetBuilder<M>> for WidgetNode<M> {
    fn from(b: ActionSheetBuilder<M>) -> Self {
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
    fn action_sheet_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = action_sheet("as").build();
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
    fn action_sheet_with_actions() {
        let node: WidgetNode<TestMsg> = action_sheet("as")
            .title("Options")
            .action(ActionItem::new("Edit"))
            .action(ActionItem::new("Delete").destructive(true))
            .action(ActionItem::new("Share"))
            .build();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card")
        };
        let WidgetNode::Column(col) = &c.children[0] else {
            panic!("expected Column")
        };
        // title + 3 action buttons + cancel = 5
        assert_eq!(col.children.len(), 5);
    }

    #[test]
    fn action_sheet_no_title_no_cancel() {
        let node: WidgetNode<TestMsg> = action_sheet("as")
            .show_cancel(false)
            .action(ActionItem::new("Save"))
            .build();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card")
        };
        let WidgetNode::Column(col) = &c.children[0] else {
            panic!("expected Column")
        };
        assert_eq!(col.children.len(), 1);
    }

    #[test]
    fn action_sheet_destructive_flag() {
        let a = ActionItem::new("Delete").destructive(true);
        assert!(a.destructive);
        let a2 = ActionItem::new("Save");
        assert!(!a2.destructive);
    }

    #[test]
    fn action_sheet_builder_defaults() {
        let a = action_sheet::<TestMsg>("as");
        assert!(a.title.is_none());
        assert!(a.show_cancel);
        assert_eq!(a.cancel_label, "Cancel");
        assert!(a.actions.is_empty());
    }

    #[test]
    fn action_sheet_cancel_label_custom() {
        let a = action_sheet::<TestMsg>("as").cancel_label("Close");
        assert_eq!(a.cancel_label, "Close");
    }

    #[derive(Clone, Debug, PartialEq)]
    enum Pick {
        Action(usize),
        Cancel,
    }

    fn sheet() -> WidgetNode<Pick> {
        action_sheet("sheet")
            .title("Photo")
            .action(ActionItem::new("Share"))
            .action(ActionItem::new("Archive").disabled(true))
            .action(ActionItem::new("Delete").destructive(true))
            .on_select(Pick::Action)
            .build()
    }

    /// The sheet's buttons in order: (label, variant, disabled, message).
    fn buttons(node: &WidgetNode<Pick>) -> Vec<(String, crate::ButtonVariant, bool, Option<Pick>)> {
        fn walk(
            node: &WidgetNode<Pick>,
            out: &mut Vec<(String, crate::ButtonVariant, bool, Option<Pick>)>,
        ) {
            match node {
                WidgetNode::Button(b) => out.push((
                    b.label.clone(),
                    b.variant,
                    b.disabled,
                    b.activate().cloned(),
                )),
                other => other.children().iter().for_each(|c| walk(c, out)),
            }
        }
        let mut out = Vec::new();
        walk(node, &mut out);
        out
    }

    #[test]
    fn enabled_actions_send_their_index_and_disabled_ones_send_nothing() {
        let rows = buttons(&sheet());
        let labels: Vec<_> = rows.iter().map(|r| r.0.as_str()).collect();
        assert_eq!(labels, ["Share", "Archive", "Delete", "Cancel"]);
        assert_eq!(rows[0].3, Some(Pick::Action(0)));
        assert_eq!((rows[1].2, rows[1].3.clone()), (true, None));
        assert_eq!(
            rows[2].3,
            Some(Pick::Action(2)),
            "indices count disabled actions"
        );
        assert_eq!(rows[3].3, None, "cancel has no selection message");
    }

    #[test]
    fn destructive_actions_use_the_danger_variant() {
        let rows = buttons(&sheet());
        assert_eq!(rows[2].1, crate::ButtonVariant::Danger);
        assert_eq!(rows[0].1, crate::ButtonVariant::Secondary);
    }

    #[test]
    fn without_on_select_actions_send_nothing() {
        let node: WidgetNode<Pick> = action_sheet("sheet")
            .action(ActionItem::new("Share"))
            .build();
        assert_eq!(buttons(&node)[0].3, None);
    }

    #[test]
    fn clicking_an_action_in_real_layout_sends_its_index() {
        use acmeui_core::{ClickDetector, Point, Rect};
        use acmeui_widgets::hit_bridge::build_hit_layer_with_context;

        let node = sheet();
        let ctx = test_context();
        let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
        let mut fonts = acmeui_text::FontSystem::new();
        let snapshot = LayoutEngine::new()
            .compute_with_text(&layout, (400.0, 600.0), &mut fonts, 1.0)
            .expect("layout");
        let hits = build_hit_layer_with_context(
            &node,
            &layout,
            &ctx,
            &snapshot,
            Rect::new(0.0, 0.0, 400.0, 600.0),
        );
        let column = &layout.children[0];
        let click = |child: usize| {
            let rect = snapshot
                .get(column.children[child].id)
                .expect("button rect");
            let point = Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
            let mut detector = ClickDetector::default();
            hits.handle_pointer_button(&mut detector, 0, true, point, 0.0);
            hits.handle_pointer_button(&mut detector, 0, false, point, 0.1)
                .messages
        };
        // Children: title, Share, Archive, Delete, Cancel.
        assert_eq!(click(1), vec![Pick::Action(0)]);
        assert!(click(2).is_empty(), "disabled");
        assert_eq!(click(3), vec![Pick::Action(2)]);
    }

    #[test]
    fn cancel_sends_on_cancel_and_nothing_without_it() {
        let last = |node: &WidgetNode<Pick>| buttons(node).pop().expect("cancel button");
        assert_eq!(last(&sheet()).3, None);
        let with_cancel: WidgetNode<Pick> = action_sheet("sheet")
            .action(ActionItem::new("Share"))
            .on_cancel(Pick::Cancel)
            .build();
        let cancel = last(&with_cancel);
        assert_eq!(cancel.0, "Cancel");
        assert_eq!(cancel.3, Some(Pick::Cancel));
    }
}
