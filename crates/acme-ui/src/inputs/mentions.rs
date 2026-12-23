//! Mentions input component.
//!
//! Renders as a Column with a Row containing an "@" badge label and a TextInput,
//! and when open, a dropdown Card of filterable option labels.

use crate::inputs::select::SelectOption;
use acmeui_core::WidgetKey;
use acmeui_widgets::*;

use super::value::{Part, clickable};

/// The input's minimum width (ROADMAP 222).
const INPUT_MIN_WIDTH: f32 = 120.0;

/// Builder for a Mentions component.
pub struct MentionsBuilder<M> {
    pub id: WidgetKey,
    pub value: String,
    pub placeholder: String,
    pub options: Vec<SelectOption>,
    pub open: bool,
    pub on_select: Option<M>,
    /// See [`Self::on_value`].
    pub on_value: Option<fn(&str) -> M>,
}

/// Create a new Mentions builder.
pub fn mentions<M: Clone + 'static>(id: impl Into<WidgetKey>) -> MentionsBuilder<M> {
    MentionsBuilder {
        id: id.into(),
        value: String::new(),
        placeholder: String::new(),
        options: vec![],
        open: false,
        on_select: None,
        on_value: None,
    }
}

impl<M: Clone + 'static> MentionsBuilder<M> {
    /// Set the current text value.
    pub fn value(mut self, v: impl Into<String>) -> Self {
        self.value = v.into();
        self
    }

    /// Set the placeholder text shown when empty.
    pub fn placeholder(mut self, v: impl Into<String>) -> Self {
        self.placeholder = v.into();
        self
    }

    /// Add an option to the dropdown list.
    pub fn option(mut self, opt: SelectOption) -> Self {
        self.options.push(opt);
        self
    }

    /// Set whether the dropdown is open.
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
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
}

impl<M: Clone + 'static> From<MentionsBuilder<M>> for WidgetNode<M> {
    fn from(b: MentionsBuilder<M>) -> Self {
        let input_key = format!("{}_input", b.id.as_str());

        // Row: "@" badge + text input. ROADMAP 222: the input fills the row,
        // at least `INPUT_MIN_WIDTH` wide; unsized, it collapsed to zero and
        // only the "@" showed.
        use acmeui_widgets::style::Styled;
        let input_row = row::<M>()
            .gap(4.0)
            .items_center()
            .child(label::<M>("@"))
            .child(
                text_input::<M>(input_key.as_str())
                    .value(b.value.as_str())
                    .placeholder(b.placeholder.as_str())
                    .min_w(acmeui_layout::Length::Px(INPUT_MIN_WIDTH))
                    .flex_1(),
            );

        // Dropdown list when open
        if b.open {
            let mut dropdown = card::<M>().variant(CardVariant::Outlined);
            for (i, opt) in b.options.iter().enumerate() {
                let message = b.on_value.map(|f| f(&opt.value)).or(b.on_select.clone());
                dropdown = dropdown.child(clickable(
                    label::<M>(&opt.label),
                    format!("{}-o{i}", b.id.as_str()),
                    Part::Plain,
                    message,
                ));
            }

            column::<M>()
                .key(b.id)
                .gap(2.0)
                .child(input_row)
                .child(dropdown)
                .build()
        } else {
            column::<M>().key(b.id).gap(2.0).child(input_row).build()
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
    fn mentions_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = mentions("m1")
            .placeholder("Type @ to mention...")
            .option(SelectOption::new("Alice", "alice"))
            .option(SelectOption::new("Bob", "bob"))
            .option(SelectOption::new("Charlie", "charlie"))
            .open(true)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert!(!layout.children.is_empty());
        // Second child = dropdown with options
        let dropdown = &layout.children[1];
        assert!(!dropdown.children.is_empty());
    }

    /// ROADMAP 222: the input fills the row beside the "@", at least
    /// `INPUT_MIN_WIDTH` wide.
    #[test]
    fn the_input_fills_the_row() {
        let context = acmeui_layout::WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 21.0,
            label_font_size: 13.0,
            control_height: 36.0,
            scale_factor: 1.0,
        };
        let mut fonts = acmeui_text::FontSystem::new();
        let long = "Mention someone from the whole team in this conversation thread";
        for (width, placeholder) in [(100.0_f32, "Mention"), (240.0, long), (600.0, "Mention")] {
            let root: WidgetNode<TestMsg> = column::<TestMsg>()
                .width(width)
                .child(mentions::<TestMsg>("m").placeholder(placeholder))
                .build();
            let layout = root.to_layout_with_context(NodeId::new(1), &context);
            let snapshot = acmeui_layout::LayoutEngine::new()
                .compute_with_text(&layout, (width, 400.0), &mut fonts, 1.0)
                .unwrap();
            let row = &layout.children[0].children[0];
            let at = snapshot.get(row.children[0].id).unwrap();
            let input = snapshot.get(row.children[1].id).unwrap();
            assert!(input.width >= 120.0, "{width}: {input:?}");
            assert!(input.x >= at.x + at.width, "{width}: {at:?} {input:?}");
            if width > INPUT_MIN_WIDTH + 40.0 {
                let right = input.x + input.width;
                assert!((right - width).abs() < 1.0, "{width}: fills to {right}");
            }
        }
    }

    #[test]
    fn mentions_builder_defaults() {
        let m = mentions::<TestMsg>("m");
        assert!(m.value.is_empty());
        assert!(m.placeholder.is_empty());
        assert!(m.options.is_empty());
        assert!(!m.open);
        assert!(m.on_select.is_none());
    }

    #[test]
    fn mentions_shows_mention_badge_and_input() {
        let node: WidgetNode<TestMsg> = mentions("m").value("hello").into();
        let WidgetNode::Column(container) = &node else {
            panic!("expected Column");
        };
        // First child = input Row
        let WidgetNode::Row(input_row) = &container.children[0] else {
            panic!("expected Row");
        };
        // First child of row = "@" badge label
        let WidgetNode::Label(badge) = &input_row.children[0] else {
            panic!("expected Label badge");
        };
        assert_eq!(badge.text, "@");
        // Second child of row = TextInput
        let WidgetNode::TextInput(input) = &input_row.children[1] else {
            panic!("expected TextInput");
        };
        assert_eq!(input.value, "hello");
    }

    #[test]
    fn mentions_open_shows_dropdown() {
        let node: WidgetNode<TestMsg> = mentions("m")
            .option(SelectOption::new("Red", "red"))
            .option(SelectOption::new("Blue", "blue"))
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
    fn mentions_closed_hides_dropdown() {
        let node: WidgetNode<TestMsg> = mentions("m")
            .option(SelectOption::new("Red", "red"))
            .option(SelectOption::new("Blue", "blue"))
            .open(false)
            .into();
        let WidgetNode::Column(container) = &node else {
            panic!("expected Column");
        };
        // Only one child (input row) when closed
        assert_eq!(container.children.len(), 1);
    }

    #[test]
    fn mentions_with_multiple_options() {
        let m = mentions::<TestMsg>("m")
            .option(SelectOption::new("Alice", "alice"))
            .option(SelectOption::new("Bob", "bob"))
            .option(SelectOption::new("Charlie", "charlie"));
        assert_eq!(m.options.len(), 3);
        assert_eq!(m.options[0].label, "Alice");
        assert_eq!(m.options[1].label, "Bob");
        assert_eq!(m.options[2].label, "Charlie");
    }
}
