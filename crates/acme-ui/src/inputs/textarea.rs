//! Placeholder: Textarea is a read-only multi-line display, not an editor.
//!
//! Renders as a Card containing a Label with the value, or the placeholder
//! when the value is empty. `acmeui-textinput` edits a single line only, so the
//! component does not accept focus, a caret or IME text, and `on_input` is
//! never sent (ADR 0007). Use `text_field` for editable single-line text.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

/// Builder for a Textarea component.
pub struct TextareaBuilder<M> {
    pub id: WidgetKey,
    pub placeholder: String,
    pub rows: usize,
    pub value: String,
    pub disabled: bool,
    /// Stored for a future multi-line editor; never sent today.
    pub on_input: Option<M>,
}

/// Create a new Textarea builder.
pub fn textarea<M: Clone + 'static>(id: impl Into<WidgetKey>) -> TextareaBuilder<M> {
    TextareaBuilder {
        id: id.into(),
        placeholder: String::new(),
        rows: 3,
        value: String::new(),
        disabled: false,
        on_input: None,
    }
}

impl<M: Clone + 'static> TextareaBuilder<M> {
    /// Set the placeholder text shown when empty.
    pub fn placeholder(mut self, value: impl Into<String>) -> Self {
        self.placeholder = value.into();
        self
    }

    /// Set the number of visible rows (default 3).
    pub fn rows(mut self, value: usize) -> Self {
        self.rows = value;
        self
    }

    /// Set the current text value.
    pub fn value(mut self, v: impl Into<String>) -> Self {
        self.value = v.into();
        self
    }

    /// Set whether the textarea is disabled.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// Set the message dispatched when the text changes.
    pub fn on_input(mut self, msg: M) -> Self {
        self.on_input = Some(msg);
        self
    }
}

/// One text line and the box padding, for the `rows` height (ROADMAP 167).
const LINE_HEIGHT: f32 = 20.0;
const PADDING: f32 = 8.0;

impl<M: Clone + 'static> From<TextareaBuilder<M>> for WidgetNode<M> {
    fn from(b: TextareaBuilder<M>) -> Self {
        // ROADMAP 167: the box fills its width and is at least `rows` lines
        // tall; the placeholder, and all text when disabled, is muted. The
        // rows and disabled fields were never applied before.
        use crate::style::{ColorToken, Styled};
        let placeholder = b.value.is_empty();
        let display_text = if placeholder {
            b.placeholder.as_str()
        } else {
            b.value.as_str()
        };
        let mut text = crate::label_builder::<M>(display_text);
        if placeholder || b.disabled {
            text = text.text_color(ColorToken::MutedForeground);
        }
        let min_height = b.rows.max(1) as f32 * LINE_HEIGHT + 2.0 * PADDING;

        card::<M>()
            .key(b.id)
            .variant(CardVariant::Outlined)
            .padding(PADDING)
            .w(crate::Length::Percent(1.0))
            .min_h(crate::Length::px(min_height))
            .child(text.build())
            .build()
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
    fn textarea_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = textarea("ta1").value("Hello\nWorld").rows(4).into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert!(!layout.children.is_empty());
        // Inner label child has non-zero sizing
        let label_leaf = &layout.children[0];
        assert!(label_leaf.children.is_empty());
        assert_ne!(label_leaf.style.min_height, Length::px(0.0));
    }

    #[test]
    fn textarea_builder_defaults() {
        let t = textarea::<TestMsg>("t");
        assert!(t.value.is_empty());
        assert_eq!(t.rows, 3);
        assert!(!t.disabled);
        assert!(t.on_input.is_none());
    }

    #[test]
    fn textarea_shows_placeholder_when_empty() {
        let node: WidgetNode<TestMsg> = textarea("ta").placeholder("Enter text...").into();
        let WidgetNode::Card(card) = &node else {
            panic!("expected Card");
        };
        let WidgetNode::Label(lbl) = &card.children[0] else {
            panic!("expected Label");
        };
        assert_eq!(lbl.text, "Enter text...");
    }

    #[test]
    fn textarea_shows_value_when_not_empty() {
        let node: WidgetNode<TestMsg> = textarea("ta").value("Actual content").into();
        let WidgetNode::Card(card) = &node else {
            panic!("expected Card");
        };
        let WidgetNode::Label(lbl) = &card.children[0] else {
            panic!("expected Label");
        };
        assert_eq!(lbl.text, "Actual content");
    }

    /// ROADMAP 167: the box fills its width, is at least `rows` lines tall,
    /// and mutes its placeholder and disabled text.
    #[test]
    fn rows_set_the_height_and_placeholder_or_disabled_text_is_muted() {
        let muted = Some(crate::style::ColorToken::MutedForeground);
        for (rows, value, disabled, height, color) in [
            (3, "", false, 76.0, muted),
            (5, "Body", false, 116.0, None),
            (0, "Body", true, 36.0, muted),
        ] {
            let node: WidgetNode<TestMsg> = textarea("ta")
                .placeholder("Hint")
                .value(value)
                .rows(rows)
                .disabled(disabled)
                .into();
            let WidgetNode::Card(card) = &node else {
                panic!("expected Card");
            };
            assert_eq!(card.style.width, Some(crate::Length::Percent(1.0)));
            assert_eq!(
                card.style.min_height,
                Some(crate::Length::px(height)),
                "{rows} rows"
            );
            let WidgetNode::Label(text) = &card.children[0] else {
                panic!("expected Label");
            };
            assert_eq!(
                text.style.text_color, color,
                "{value:?}, disabled {disabled}"
            );
        }
    }
}
