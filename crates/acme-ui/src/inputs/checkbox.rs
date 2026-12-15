//! Checkbox input component.
//!
//! Renders as a Row with a check indicator (a Card holding a check icon)
//! and a label. The row is the check box: it is named by the label,
//! reports checked, and sends `on_click` unless disabled (ROADMAP 139).
//! The parent app manages checked state via `on_click`.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

/// Builder for a Checkbox component.
pub struct CheckboxBuilder<M> {
    pub id: WidgetKey,
    pub label: String,
    pub checked: bool,
    pub disabled: bool,
    pub on_click: Option<M>,
}

/// Create a new Checkbox builder.
pub fn checkbox<M: Clone + 'static>(id: impl Into<WidgetKey>, checked: bool) -> CheckboxBuilder<M> {
    CheckboxBuilder {
        id: id.into(),
        label: String::new(),
        checked,
        disabled: false,
        on_click: None,
    }
}

impl<M: Clone + 'static> CheckboxBuilder<M> {
    /// Set the label text displayed next to the checkbox.
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = value.into();
        self
    }

    /// Set whether the checkbox is disabled.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// Set the message dispatched when the checkbox is toggled.
    pub fn on_click(mut self, msg: M) -> Self {
        self.on_click = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<CheckboxBuilder<M>> for WidgetNode<M> {
    fn from(b: CheckboxBuilder<M>) -> Self {
        // ROADMAP 139: a check icon, not a "✓" text, and the row reports the
        // check box role and checked state rather than reading its parts.
        use crate::style::{AccessRole, Styled};
        let indicator = card::<M>()
            .padding(2.0)
            .variant(if b.checked {
                CardVariant::Interactive
            } else {
                CardVariant::Outlined
            })
            .child(crate::foundations::icon::selection_mark::<M>(b.checked));
        let mut text = label::<M>(b.label.clone());
        if let WidgetNode::Label(ref mut l) = text {
            l.decorative = true;
        }
        let mut checkbox = row::<M>()
            .key(b.id)
            .gap(8.0)
            .items_center()
            .access_role(AccessRole::CheckBox)
            .access_name(b.label)
            .access_checked(b.checked)
            .child(indicator)
            .child(text);
        // `on_click` was stored but never sent; a disabled box sends nothing.
        if let Some(msg) = b.on_click.filter(|_| !b.disabled) {
            checkbox = checkbox.on_click(msg);
        }
        checkbox.build()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::NodeId;
    use acmeui_layout::{LayoutKind, Length};

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn checkbox_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = checkbox("test-cb", true).label("Enable feature").into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Row);
        // The Card child (index 0) holds the check indicator
        assert!(!layout.children.is_empty());
        // The Label child (index 1) has a non-zero min_height
        let label_leaf = &layout.children[1];
        assert!(label_leaf.children.is_empty());
        assert_ne!(label_leaf.style.min_height, Length::px(0.0));
    }

    #[test]
    fn checkbox_builder_defaults() {
        let cb = checkbox::<TestMsg>("cb", false);
        assert!(!cb.checked);
        assert!(!cb.disabled);
        assert!(cb.on_click.is_none());
        assert!(cb.label.is_empty());
    }

    #[test]
    fn checkbox_checked_shows_mark() {
        let node: WidgetNode<TestMsg> = checkbox("cb", true).label("Opt").into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row");
        };
        assert_eq!(container.children.len(), 2);
        // First child is the Card indicator
        assert!(matches!(&container.children[0], WidgetNode::Card(_)));
        // Second child is the Label
        let WidgetNode::Label(lbl) = &container.children[1] else {
            panic!("expected Label");
        };
        assert_eq!(lbl.text, "Opt");
    }

    /// ROADMAP 139: the row is a check box named by its label and reporting
    /// checked; the card holds a check icon or an equal blank, not "✓".
    #[test]
    fn the_checkbox_reports_checked_and_draws_a_check_icon() {
        use crate::style::AccessRole;
        for checked in [true, false] {
            let node: WidgetNode<TestMsg> = checkbox("cb", checked).label("Notify").into();
            let state = node.access_state().expect("state");
            assert_eq!(state.role, Some(AccessRole::CheckBox));
            assert_eq!(state.name.as_deref(), Some("Notify"));
            assert_eq!(state.checked, Some(checked));
            let WidgetNode::Card(card) = &node.children()[0] else {
                panic!("the indicator card");
            };
            assert_eq!(
                crate::foundations::icon::is_icon(&card.children[0], crate::IconName::Check),
                checked
            );
            assert!(
                matches!(&node.children()[1], WidgetNode::Label(l) if l.decorative && l.text == "Notify")
            );
        }
    }

    /// ROADMAP 139: a checkbox sends its `on_click` unless disabled.
    #[test]
    fn the_checkbox_sends_its_message_unless_disabled() {
        #[derive(Clone, Debug, PartialEq)]
        struct Toggle;
        let node: WidgetNode<Toggle> = checkbox("cb", false).on_click(Toggle).into();
        let WidgetNode::Row(row) = &node else {
            panic!("expected Row");
        };
        assert_eq!(row.activation_message(), Some(&Toggle));
        let off: WidgetNode<Toggle> = checkbox("cb", false).on_click(Toggle).disabled(true).into();
        let WidgetNode::Row(row) = &off else {
            panic!("expected Row");
        };
        assert_eq!(row.activation_message(), None);
    }
}
