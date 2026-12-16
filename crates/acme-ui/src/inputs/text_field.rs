//! TextField — a labelled text input with helper or error text.
//! Aligns with MUI TextField component.
//!
//! The field is a [`TextInput`](crate::TextInput) keyed `{key}__input`. The
//! host owns its editing state (focus, caret, IME, clipboard) by that key, as
//! for `mobile_search`; see ADR 0007.

use crate::WidgetNode;
use acmeui_core::WidgetKey;
use acmeui_layout::Length;
use acmeui_widgets::style::prelude::*;

/// TextField variant. All three variants currently share the outlined
/// input chrome.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextFieldVariant {
    #[default]
    Outlined,
    Filled,
    Standard,
}

/// TextField size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextFieldSize {
    Small,
    #[default]
    Medium,
}

/// Builder for a text field.
pub struct TextFieldBuilder<M> {
    pub id: WidgetKey,
    pub label: Option<String>,
    pub placeholder: Option<String>,
    pub helper_text: Option<String>,
    pub error: Option<String>,
    pub variant: TextFieldVariant,
    pub size: TextFieldSize,
    pub disabled: bool,
    pub required: bool,
    /// Controlled value; update it from the host's text-input state.
    pub value: String,
    pub readonly: bool,
    /// Input-change marker message carried by the inner `TextInput`.
    pub on_change: Option<M>,
}

/// Create a text field builder.
pub fn text_field<M: Clone + 'static>() -> TextFieldBuilder<M> {
    TextFieldBuilder {
        id: WidgetKey::from("text_field"),
        label: None,
        placeholder: None,
        helper_text: None,
        error: None,
        variant: TextFieldVariant::default(),
        size: TextFieldSize::default(),
        disabled: false,
        required: false,
        value: String::new(),
        readonly: false,
        on_change: None,
    }
}

impl<M: Clone + 'static> TextFieldBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn label(mut self, text: impl Into<String>) -> Self {
        self.label = Some(text.into());
        self
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    pub fn helper_text(mut self, text: impl Into<String>) -> Self {
        self.helper_text = Some(text.into());
        self
    }

    pub fn error(mut self, text: impl Into<String>) -> Self {
        self.error = Some(text.into());
        self
    }

    pub fn variant(mut self, value: TextFieldVariant) -> Self {
        self.variant = value;
        self
    }

    pub fn size(mut self, value: TextFieldSize) -> Self {
        self.size = value;
        self
    }

    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    pub fn required(mut self, value: bool) -> Self {
        self.required = value;
        self
    }

    /// Set the current text. The host owns editing state for `{key}__input`.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// A read-only field can be focused and selected but not edited.
    pub fn readonly(mut self, value: bool) -> Self {
        self.readonly = value;
        self
    }

    pub fn on_change(mut self, msg: M) -> Self {
        self.on_change = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<TextFieldBuilder<M>> for WidgetNode<M> {
    fn from(b: TextFieldBuilder<M>) -> Self {
        let mut input = crate::text_input(format!("{}__input", b.id.as_str()))
            .value(b.value)
            .disabled(b.disabled)
            .readonly(b.readonly);
        if let Some(placeholder) = b.placeholder {
            input = input.placeholder(placeholder);
        }
        if b.size == TextFieldSize::Small {
            input = input.min_h(Length::px(32.0));
        }
        // This is an input-change marker, never a submit action.
        input.message = b.on_change;

        let mut col = crate::column::<M>().key(b.id).gap(4.0);
        if let Some(label) = b.label {
            let suffix = if b.required { " *" } else { "" };
            // The input carries the label as its accessible name.
            col = col.child(
                crate::label_builder(format!("{label}{suffix}"))
                    .decorative()
                    .build(),
            );
            input = input.label(label);
        }
        if let Some(err) = b.error {
            // Read as the input's description; the visible text is decorative.
            input = input.invalid(true).validation(err.clone());
            // ROADMAP 141: a decorative warning icon beside the plain
            // message, rather than a "⚠ " text prefix.
            use crate::style::{ColorToken, Styled};
            col = col.child(input).child(
                crate::row::<M>()
                    .gap(4.0)
                    .items_center()
                    .child(crate::foundations::icon::token_icon::<M>(
                        crate::IconName::Warning,
                        16.0,
                        ColorToken::Danger,
                    ))
                    .child(crate::label_builder(err).decorative().build())
                    .build(),
            );
        } else if let Some(helper) = b.helper_text {
            // ROADMAP 221: helper text is muted, as other secondary text.
            col = col.child(input.description(helper.clone())).child(
                crate::style::Styled::text_color(
                    crate::label_builder::<M>(helper),
                    crate::style::ColorToken::MutedForeground,
                )
                .build(),
            );
        } else {
            col = col.child(input);
        }
        col.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Changed,
    }

    #[test]
    fn text_field_produces_column() {
        let node: WidgetNode<Msg> = text_field().into();
        assert!(matches!(node, WidgetNode::Column(_)));
    }

    #[test]
    fn text_field_with_label_and_helper() {
        let node: WidgetNode<Msg> = text_field()
            .label("Email")
            .helper_text("We never share")
            .into();
        let WidgetNode::Column(c) = &node else {
            panic!("expected Column");
        };
        // label + input + helper = 3
        assert_eq!(c.children.len(), 3);
    }

    #[test]
    fn text_field_error_replaces_helper() {
        let node: WidgetNode<Msg> = text_field()
            .label("Age")
            .helper_text("ignored")
            .error("Must be a number")
            .into();
        let WidgetNode::Column(c) = &node else {
            panic!("expected Column");
        };
        // label + input + error = 3
        assert_eq!(c.children.len(), 3);
    }

    #[test]
    fn text_field_default_variant_outlined() {
        let b = text_field::<Msg>();
        assert_eq!(b.variant, TextFieldVariant::Outlined);
    }

    fn parts(
        node: &WidgetNode<Msg>,
    ) -> (Vec<&acmeui_widgets::Label>, &acmeui_widgets::TextInput<Msg>) {
        let WidgetNode::Column(c) = node else {
            panic!("expected Column");
        };
        let labels = c
            .children
            .iter()
            .filter_map(|child| match child {
                WidgetNode::Label(l) => Some(l),
                _ => None,
            })
            .collect();
        let input = c
            .children
            .iter()
            .find_map(|child| match child {
                WidgetNode::TextInput(t) => Some(t),
                _ => None,
            })
            .expect("a TextInput child");
        (labels, input)
    }

    #[test]
    fn text_field_builds_a_real_text_input() {
        let node: WidgetNode<Msg> = text_field()
            .key("email")
            .label("Email")
            .required(true)
            .placeholder("name@example.com")
            .value("ada@")
            .helper_text("We never share")
            .readonly(true)
            .on_change(Msg::Changed)
            .into();
        let (labels, input) = parts(&node);
        assert_eq!(input.key.as_str(), "email__input");
        assert_eq!(input.label.as_deref(), Some("Email"));
        assert_eq!(input.placeholder.as_deref(), Some("name@example.com"));
        assert_eq!(input.value, "ada@");
        assert_eq!(input.description.as_deref(), Some("We never share"));
        assert!(input.readonly && !input.disabled && !input.invalid);
        assert_eq!(input.message, Some(Msg::Changed));
        assert_eq!(labels[0].text, "Email *");
        assert!(labels[0].decorative, "the input already carries the name");
        assert_eq!(labels[1].text, "We never share");
        assert!(!labels[1].decorative, "helper text is read");
        assert_eq!(
            labels[1].style.text_color,
            Some(crate::style::ColorToken::MutedForeground),
            "ROADMAP 221: helper text is muted"
        );
    }

    #[test]
    fn text_field_error_marks_the_input_invalid() {
        let node: WidgetNode<Msg> = text_field().error("Must be a number").disabled(true).into();
        let (labels, input) = parts(&node);
        assert!(input.invalid && input.disabled);
        assert_eq!(
            input.validation_message.as_deref(),
            Some("Must be a number")
        );
        // ROADMAP 141: a decorative warning icon and the plain message.
        assert!(labels.is_empty(), "the error sits in a row");
        let WidgetNode::Column(c) = &node else {
            panic!("expected Column");
        };
        let error = c.children.last().unwrap();
        let [icon, WidgetNode::Label(text)] = error.children() else {
            panic!("an icon and a label: {error:?}")
        };
        assert!(crate::foundations::icon::is_icon(
            icon,
            crate::IconName::Warning
        ));
        assert_eq!(text.text, "Must be a number");
        assert!(text.decorative);
    }

    #[test]
    fn text_field_input_is_focusable_and_small_is_shorter() {
        use acmeui_core::NodeId;
        use acmeui_widgets::view_bridge::widget_to_views;
        let node: WidgetNode<Msg> = text_field().key("f").into();
        let views = widget_to_views(std::slice::from_ref(&node));
        let input_view = &views[0].children[0];
        assert_eq!(input_view.kind, "text_input");
        assert!(input_view.focusable);

        let height = |size| {
            let node: WidgetNode<Msg> = text_field().size(size).into();
            let layout = node.to_layout(NodeId::new(1));
            let snapshot = acmeui_layout::LayoutEngine::new()
                .compute(&layout, (300.0, 200.0))
                .expect("layout");
            snapshot
                .get(layout.children[0].id)
                .expect("input rect")
                .height
        };
        assert_eq!(height(TextFieldSize::Small), 32.0);
        assert!(height(TextFieldSize::Medium) > 32.0);
    }

    #[test]
    fn text_field_on_change_stores_message() {
        let b = text_field::<Msg>().on_change(Msg::Changed);
        assert_eq!(b.on_change, Some(Msg::Changed));
    }
}
