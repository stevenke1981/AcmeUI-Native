//! Radio button and RadioGroup input components.
//!
//! Radio renders as a Row with a drawn ring indicator and a label.
//! RadioGroup wraps multiple Radio items in a Column.

use acmeui_core::WidgetKey;
use acmeui_layout::Edges;
use acmeui_widgets::*;

/// Builder for a single Radio button.
pub struct RadioBuilder<M> {
    pub id: WidgetKey,
    pub value: String,
    pub label: String,
    pub selected: bool,
    pub disabled: bool,
    pub on_click: Option<M>,
}

/// Create a new Radio builder.
pub fn radio<M: Clone + 'static>(
    id: impl Into<WidgetKey>,
    value: impl Into<String>,
) -> RadioBuilder<M> {
    RadioBuilder {
        id: id.into(),
        value: value.into(),
        label: String::new(),
        selected: false,
        disabled: false,
        on_click: None,
    }
}

impl<M: Clone + 'static> RadioBuilder<M> {
    /// Set the label text displayed next to the radio indicator.
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = value.into();
        self
    }

    /// Mark this radio as selected (shows filled circle).
    pub fn selected(mut self, value: bool) -> Self {
        self.selected = value;
        self
    }

    /// Set whether the radio is disabled.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// Set the message dispatched when this radio is selected.
    pub fn on_click(mut self, msg: M) -> Self {
        self.on_click = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<RadioBuilder<M>> for WidgetNode<M> {
    fn from(b: RadioBuilder<M>) -> Self {
        // ROADMAP 126: the row is the radio button, named by its label and
        // reporting checked; the dot is drawn only, not read as "● Option".
        use crate::style::{AccessRole, Styled};
        // ROADMAP 146: a drawn ring, with a centre dot when selected, in
        // place of "●" / "○" glyphs most UI fonts lack.
        use crate::dot_mark::{DotFill, dot_mark};
        let dot = if b.selected {
            dot_mark::<M>(DotFill::RingDot, 16.0, crate::style::ColorToken::Primary)
        } else {
            dot_mark::<M>(
                DotFill::Ring,
                16.0,
                crate::style::ColorToken::MutedForeground,
            )
        };
        let mut text = label::<M>(b.label.clone());
        if let WidgetNode::Label(ref mut l) = text {
            l.decorative = true;
        }
        let mut radio = row::<M>()
            .key(b.id)
            .gap(8.0)
            .items_center()
            .access_role(AccessRole::RadioButton)
            .access_name(b.label)
            .access_checked(b.selected)
            .child(dot)
            .child(text);
        // `on_click` was stored but never sent; a disabled radio sends nothing.
        if let Some(msg) = b.on_click.filter(|_| !b.disabled) {
            radio = radio.on_click(msg);
        }
        radio.build()
    }
}

/// Builder for a RadioGroup — a Column of Radio items.
pub struct RadioGroupBuilder<M> {
    pub selected: Option<String>,
    pub children: Vec<WidgetNode<M>>,
}

/// Create a new RadioGroup builder.
pub fn radio_group<M: Clone + 'static>() -> RadioGroupBuilder<M> {
    RadioGroupBuilder {
        selected: None,
        children: vec![],
    }
}

impl<M: Clone + 'static> RadioGroupBuilder<M> {
    /// Add a child widget (typically a RadioBuilder or WidgetNode).
    pub fn child(mut self, child: impl Into<WidgetNode<M>>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Set the currently selected value.
    pub fn selected(mut self, value: Option<String>) -> Self {
        self.selected = value;
        self
    }
}

impl<M: Clone + 'static> From<RadioGroupBuilder<M>> for WidgetNode<M> {
    fn from(b: RadioGroupBuilder<M>) -> Self {
        WidgetNode::Column(Container {
            key: None,
            children: b.children,
            gap: 4.0,
            padding: Edges::default(),
            width: None,
            height: None,
            // ROADMAP 126: the column is the radio group its radios belong to.
            style: {
                let mut style = crate::Style::new();
                style.access_mut().role = Some(crate::style::AccessRole::RadioGroup);
                style
            },
            message: None,
        })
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
    fn radio_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = radio("r1", "opt1").label("Option 1").selected(true).into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Row);
        assert!(!layout.children.is_empty());
        let label_leaf = &layout.children[1];
        assert!(label_leaf.children.is_empty());
        assert_ne!(label_leaf.style.min_height, Length::px(0.0));
    }

    #[test]
    fn radio_builder_defaults() {
        let r = radio::<TestMsg>("r", "val");
        assert_eq!(r.value, "val");
        assert!(!r.selected);
        assert!(!r.disabled);
    }

    #[test]
    fn radio_selected_shows_filled() {
        let node: WidgetNode<TestMsg> = radio("r", "a").label("A").selected(true).into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row");
        };
        assert_eq!(container.children.len(), 2);
        // ROADMAP 146: a drawn ring around a dot, in the primary ink.
        let primary = acmeui_widgets::painter_bridge::theme_color(
            acmeui_theme::Theme::light().colors.primary,
        );
        assert_eq!(
            crate::dot_mark::dot_fill(&container.children[0]),
            Some((crate::dot_mark::DotFill::RingDot, primary))
        );
    }

    #[test]
    fn radio_unselected_shows_empty() {
        let node: WidgetNode<TestMsg> = radio("r", "a").label("A").into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row");
        };
        // ROADMAP 146: an empty drawn ring in the muted ink.
        let muted = acmeui_widgets::painter_bridge::theme_color(
            acmeui_theme::Theme::light().colors.muted_foreground,
        );
        assert_eq!(
            crate::dot_mark::dot_fill(&container.children[0]),
            Some((crate::dot_mark::DotFill::Ring, muted))
        );
    }

    #[test]
    fn radio_group_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = radio_group()
            .child(radio("r1", "a").label("A"))
            .child(radio("r2", "b").label("B").selected(true))
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert_eq!(layout.children.len(), 2);
        assert!(
            layout.children[0].style.min_height != Length::px(0.0)
                || layout.children[0].style.height != Length::px(0.0)
        );
    }

    #[test]
    fn radio_group_column_structure() {
        let node: WidgetNode<TestMsg> = radio_group()
            .child(radio("r1", "a").label("A"))
            .child(radio("r2", "b").label("B"))
            .into();
        let WidgetNode::Column(container) = &node else {
            panic!("expected Column");
        };
        assert_eq!(container.children.len(), 2);
    }

    /// ROADMAP 126: a radio is one radio button named by its label, reporting
    /// checked; its dot and text are drawn only.
    #[test]
    fn the_radio_reports_checked_instead_of_a_dot() {
        use crate::style::AccessRole;
        for selected in [true, false] {
            let node: WidgetNode<TestMsg> = radio("r", "express")
                .label("Express")
                .selected(selected)
                .into();
            let state = node.access_state().expect("state");
            assert_eq!(state.role, Some(AccessRole::RadioButton));
            assert_eq!(state.name.as_deref(), Some("Express"));
            assert_eq!(state.checked, Some(selected));
            // The drawn mark and the label text are both decorative.
            let [mark, text] = node.children() else {
                panic!("a mark and a label");
            };
            assert!(crate::dot_mark::dot_fill(mark).is_some());
            assert!(matches!(text, WidgetNode::Label(l) if l.decorative));
        }
    }

    /// ROADMAP 126: a radio group reports the radio group role.
    #[test]
    fn the_radio_group_is_a_radio_group() {
        let node: WidgetNode<TestMsg> = radio_group().child(radio("a", "a")).into();
        assert_eq!(
            node.access_state().and_then(|s| s.role),
            Some(crate::style::AccessRole::RadioGroup)
        );
    }

    /// ROADMAP 126: a radio sends its `on_click` unless disabled.
    #[test]
    fn the_radio_sends_its_message_unless_disabled() {
        #[derive(Clone, Debug, PartialEq)]
        struct Pick;
        let node: WidgetNode<Pick> = radio("a", "a").on_click(Pick).into();
        let WidgetNode::Row(row) = &node else {
            panic!("expected Row");
        };
        assert_eq!(row.activation_message(), Some(&Pick));
        let off: WidgetNode<Pick> = radio("a", "a").on_click(Pick).disabled(true).into();
        let WidgetNode::Row(row) = &off else {
            panic!("expected Row");
        };
        assert_eq!(row.activation_message(), None);
    }
}
