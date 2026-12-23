//! Autocomplete input component.
//!
//! Renders as a Column with a TextInput showing the current value and,
//! when open, a Card dropdown of filterable option labels.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

use super::value::{Part, clickable};

/// A single autocomplete option.
#[derive(Clone, Debug)]
pub struct AutoCompleteOption {
    pub label: String,
    pub value: String,
}

/// Create a new autocomplete option.
pub fn autocomplete_option(
    label: impl Into<String>,
    value: impl Into<String>,
) -> AutoCompleteOption {
    AutoCompleteOption {
        label: label.into(),
        value: value.into(),
    }
}

/// Builder for an Autocomplete component.
pub struct AutoCompleteBuilder<M> {
    pub id: WidgetKey,
    pub placeholder: String,
    pub options: Vec<AutoCompleteOption>,
    pub value: String,
    pub open: bool,
    pub disabled: bool,
    pub on_select: Option<M>,
    /// See [`Self::on_value`].
    pub on_value: Option<fn(&str) -> M>,
    pub on_change: Option<M>,
}

/// Create a new Autocomplete builder.
pub fn autocomplete<M: Clone + 'static>(id: impl Into<WidgetKey>) -> AutoCompleteBuilder<M> {
    AutoCompleteBuilder {
        id: id.into(),
        placeholder: String::new(),
        options: vec![],
        value: String::new(),
        open: false,
        disabled: false,
        on_select: None,
        on_value: None,
        on_change: None,
    }
}

impl<M: Clone + 'static> AutoCompleteBuilder<M> {
    /// Set the placeholder text shown when the input is empty.
    pub fn placeholder(mut self, value: impl Into<String>) -> Self {
        self.placeholder = value.into();
        self
    }

    /// Add an option to the dropdown list.
    pub fn option(mut self, opt: AutoCompleteOption) -> Self {
        self.options.push(opt);
        self
    }

    /// Set the current text value.
    pub fn value(mut self, v: impl Into<String>) -> Self {
        self.value = v.into();
        self
    }

    /// Set whether the dropdown is open.
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }

    /// Set whether the input is disabled.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// Set the message dispatched when an option is selected.
    pub fn on_select(mut self, msg: M) -> Self {
        self.on_select = Some(msg);
        self
    }

    /// Send `f(value)` when an option is clicked, with that option's value
    /// (ROADMAP 237). It takes the place of `on_select`. The host owns the
    /// typed text.
    pub fn on_value(mut self, f: fn(&str) -> M) -> Self {
        self.on_value = Some(f);
        self
    }

    /// Set the `on_change` message of the text input inside. The host owns the
    /// typed text; a click router sends the message when the field is clicked.
    pub fn on_change(mut self, msg: M) -> Self {
        self.on_change = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<AutoCompleteBuilder<M>> for WidgetNode<M> {
    fn from(b: AutoCompleteBuilder<M>) -> Self {
        let input_key = format!("{}_input", b.id.as_str());

        // Text input showing the current value
        let input = text_input::<M>(input_key.as_str())
            .value(b.value.as_str())
            .placeholder(b.placeholder.as_str())
            .disabled(b.disabled);
        // ROADMAP 237: `on_change` was stored but never sent.
        let input = match b.on_change.clone() {
            Some(msg) => input.on_change(msg),
            None => input.build(),
        };

        // Build the dropdown card if open
        if b.open {
            let mut dropdown = card::<M>().variant(CardVariant::Outlined);
            for (i, opt) in b.options.iter().enumerate() {
                let message = b.on_value.map(|f| f(&opt.value)).or(b.on_select.clone());
                dropdown = dropdown.child(clickable(
                    label::<M>(&opt.label),
                    format!("{}-o{i}", b.id.as_str()),
                    Part::Plain,
                    message.filter(|_| !b.disabled),
                ));
            }

            column::<M>()
                .key(b.id)
                .gap(2.0)
                .child(input)
                .child(dropdown)
                .build()
        } else {
            column::<M>().key(b.id).gap(2.0).child(input).build()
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
    enum TestMsg {}

    #[test]
    fn autocomplete_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = autocomplete("ac1")
            .placeholder("Search...")
            .option(autocomplete_option("Apple", "apple"))
            .option(autocomplete_option("Banana", "banana"))
            .open(true)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert!(!layout.children.is_empty());
        // Second child = dropdown with options
        let dropdown = &layout.children[1];
        assert!(!dropdown.children.is_empty());
    }

    #[test]
    fn autocomplete_builder_defaults() {
        let a = autocomplete::<TestMsg>("a");
        assert!(a.placeholder.is_empty());
        assert!(a.options.is_empty());
        assert!(a.value.is_empty());
        assert!(!a.open);
        assert!(!a.disabled);
        assert!(a.on_select.is_none());
        assert!(a.on_change.is_none());
    }

    #[test]
    fn autocomplete_shows_text_input() {
        let node: WidgetNode<TestMsg> = autocomplete("ac").value("hello").into();
        let WidgetNode::Column(container) = &node else {
            panic!("expected Column");
        };
        // First child = TextInput
        let WidgetNode::TextInput(input) = &container.children[0] else {
            panic!("expected TextInput");
        };
        assert_eq!(input.value, "hello");
    }

    #[test]
    fn autocomplete_open_shows_dropdown() {
        let node: WidgetNode<TestMsg> = autocomplete("ac")
            .option(autocomplete_option("Red", "red"))
            .option(autocomplete_option("Blue", "blue"))
            .open(true)
            .into();
        let WidgetNode::Column(container) = &node else {
            panic!("expected Column");
        };
        assert_eq!(container.children.len(), 2);
        // Second child = Card dropdown
        let WidgetNode::Card(_) = &container.children[1] else {
            panic!("expected Card dropdown");
        };
    }

    #[test]
    fn autocomplete_closed_hides_dropdown() {
        let node: WidgetNode<TestMsg> = autocomplete("ac")
            .option(autocomplete_option("Red", "red"))
            .option(autocomplete_option("Blue", "blue"))
            .open(false)
            .into();
        let WidgetNode::Column(container) = &node else {
            panic!("expected Column");
        };
        // Only one child (input) when closed
        assert_eq!(container.children.len(), 1);
    }
}
