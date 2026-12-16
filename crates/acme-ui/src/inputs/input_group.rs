//! InputGroup — input with leading/trailing addons (prefix, suffix, buttons).
//! Absorbs gpui-component's input-with-addons strength.
//!
//! The input is a flexible [`TextInput`](crate::TextInput) keyed `{key}__input`
//! whose editing state the host owns by that key; see ADR 0007.

use crate::WidgetNode;
use acmeui_core::WidgetKey;
use acmeui_layout::Length;
use acmeui_widgets::style::prelude::*;

/// Builder for an input group.
pub struct InputGroupBuilder<M> {
    pub id: WidgetKey,
    pub placeholder: String,
    pub prefix: Option<String>,
    pub suffix: Option<String>,
    pub leading: Option<WidgetNode<M>>,
    pub trailing: Option<WidgetNode<M>>,
    /// Controlled value; update it from the host's text-input state.
    pub value: String,
    pub disabled: bool,
    pub readonly: bool,
    /// Input-change marker message carried by the inner `TextInput`.
    pub on_input: Option<M>,
}

/// Create an input group builder.
pub fn input_group<M: Clone + 'static>(placeholder: impl Into<String>) -> InputGroupBuilder<M> {
    InputGroupBuilder {
        id: WidgetKey::from("input_group"),
        placeholder: placeholder.into(),
        prefix: None,
        suffix: None,
        leading: None,
        trailing: None,
        value: String::new(),
        disabled: false,
        readonly: false,
        on_input: None,
    }
}

impl<M: Clone + 'static> InputGroupBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn prefix(mut self, text: impl Into<String>) -> Self {
        self.prefix = Some(text.into());
        self
    }

    pub fn suffix(mut self, text: impl Into<String>) -> Self {
        self.suffix = Some(text.into());
        self
    }

    pub fn leading(mut self, node: WidgetNode<M>) -> Self {
        self.leading = Some(node);
        self
    }

    pub fn trailing(mut self, node: WidgetNode<M>) -> Self {
        self.trailing = Some(node);
        self
    }

    /// Set the current text. The host owns editing state for `{key}__input`.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// A read-only input can be focused and selected but not edited.
    pub fn readonly(mut self, value: bool) -> Self {
        self.readonly = value;
        self
    }

    pub fn on_input(mut self, msg: M) -> Self {
        self.on_input = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<InputGroupBuilder<M>> for WidgetNode<M> {
    fn from(b: InputGroupBuilder<M>) -> Self {
        let mut input = crate::text_input(format!("{}__input", b.id.as_str()))
            .placeholder(b.placeholder)
            .value(b.value)
            .disabled(b.disabled)
            .readonly(b.readonly)
            .w(Length::px(0.0))
            .min_w(Length::px(0.0))
            .flex_1();
        // This is an input-change marker, never a submit action.
        input.message = b.on_input;
        // Fill the parent's width, as `mobile_search` does, so the flexible
        // input has room; an auto-width row would shrink it to nothing.
        let mut row = crate::row::<M>()
            .key(b.id)
            .w(Length::Percent(1.0))
            .gap(4.0)
            .padding(4.0)
            // ROADMAP 230: the prefix, suffix and add-ons share the input's
            // centre line; they sat at the top of the row.
            .items_center();

        if let Some(leading) = b.leading {
            row = row.child(leading);
        }
        if let Some(prefix) = b.prefix {
            row = row.child(crate::label(prefix));
        }
        row = row.child(input);
        if let Some(suffix) = b.suffix {
            row = row.child(crate::label(suffix));
        }
        if let Some(trailing) = b.trailing {
            row = row.child(trailing);
        }
        row.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Input,
    }

    #[test]
    fn input_group_input_is_a_flexible_text_input_between_its_addons() {
        use acmeui_core::NodeId;
        let node: WidgetNode<Msg> = input_group("0.00")
            .key("amount")
            .prefix("$")
            .suffix("USD")
            .value("12")
            .disabled(true)
            .on_input(Msg::Input)
            .into();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row");
        };
        let WidgetNode::TextInput(input) = &r.children[1] else {
            panic!("expected the TextInput between prefix and suffix");
        };
        assert_eq!(input.key.as_str(), "amount__input");
        assert_eq!(input.placeholder.as_deref(), Some("0.00"));
        assert_eq!(input.value, "12");
        assert!(input.disabled && !input.readonly);
        assert_eq!(input.message, Some(Msg::Input));

        let layout = node.to_layout(NodeId::new(1));
        let snapshot = acmeui_layout::LayoutEngine::new()
            .compute(&layout, (400.0, 100.0))
            .expect("layout");
        let rect = |i: usize| *snapshot.get(layout.children[i].id).expect("rect");
        let (prefix, field, suffix) = (rect(0), rect(1), rect(2));
        assert!(
            field.width > 200.0,
            "the input takes the free width: {field:?}"
        );
        assert!(field.x >= prefix.x + prefix.width && suffix.x >= field.x + field.width);
    }

    #[test]
    fn input_group_produces_row() {
        let node: WidgetNode<Msg> = input_group("amount").into();
        assert!(matches!(node, WidgetNode::Row(_)));
    }

    #[test]
    fn input_group_with_prefix_suffix() {
        let node: WidgetNode<Msg> = input_group("0.00").prefix("$").suffix("USD").into();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row");
        };
        // prefix + input + suffix = 3
        assert_eq!(r.children.len(), 3);
        // ROADMAP 230: the add-ons share the input's centre line.
        assert_eq!(r.style.align_items, Some(crate::AlignItems::Center));
    }

    #[test]
    fn input_group_with_leading_trailing() {
        let node: WidgetNode<Msg> = input_group("search")
            .leading(crate::label("⌕"))
            .trailing(crate::label("✕"))
            .into();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row");
        };
        // leading + input + trailing = 3
        assert_eq!(r.children.len(), 3);
    }
}
