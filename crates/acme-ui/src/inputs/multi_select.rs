//! MultiSelect component.
//!
//! Renders as a Column with a Row of selected tags (each a small label with a
//! decorative close icon)
//! and, when open, a Card dropdown with checkable option labels.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

use super::value::{Part, clickable, toggled};

/// A single multi-select option.
#[derive(Clone, Debug)]
pub struct MultiSelectOption {
    pub label: String,
    pub value: String,
}

/// Create a new multi-select option.
pub fn multi_select_option(
    label: impl Into<String>,
    value: impl Into<String>,
) -> MultiSelectOption {
    MultiSelectOption {
        label: label.into(),
        value: value.into(),
    }
}

/// Builder for a MultiSelect component.
pub struct MultiSelectBuilder<M> {
    pub id: WidgetKey,
    pub placeholder: String,
    pub options: Vec<MultiSelectOption>,
    pub selected_values: Vec<String>,
    pub open: bool,
    pub disabled: bool,
    pub on_change: Option<M>,
    /// See [`Self::on_value`].
    pub on_value: Option<fn(&[String]) -> M>,
    /// See [`Self::on_toggle`].
    pub on_toggle: Option<M>,
}

/// Create a new MultiSelect builder.
pub fn multi_select<M: Clone + 'static>(id: impl Into<WidgetKey>) -> MultiSelectBuilder<M> {
    MultiSelectBuilder {
        id: id.into(),
        placeholder: String::new(),
        options: vec![],
        selected_values: vec![],
        open: false,
        disabled: false,
        on_change: None,
        on_value: None,
        on_toggle: None,
    }
}

impl<M: Clone + 'static> MultiSelectBuilder<M> {
    /// Set the placeholder text shown when no items are selected.
    pub fn placeholder(mut self, value: impl Into<String>) -> Self {
        self.placeholder = value.into();
        self
    }

    /// Add an option to the dropdown list.
    pub fn option(mut self, opt: MultiSelectOption) -> Self {
        self.options.push(opt);
        self
    }

    /// Set the list of currently selected values.
    pub fn selected_values(mut self, values: Vec<String>) -> Self {
        self.selected_values = values;
        self
    }

    /// Set whether the dropdown is open.
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }

    /// Set whether the multi-select is disabled.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// Set the message dispatched when the selection changes.
    pub fn on_change(mut self, msg: M) -> Self {
        self.on_change = Some(msg);
        self
    }

    /// Send `f(values)` when an option is clicked, with the new selection: the
    /// option is removed if it was selected and added last if not (ROADMAP 237).
    /// It takes the place of `on_change`.
    pub fn on_value(mut self, f: fn(&[String]) -> M) -> Self {
        self.on_value = Some(f);
        self
    }

    /// Send `msg` when the row of chips is clicked, to open or close it
    /// (ROADMAP 237). The host owns `open`.
    pub fn on_toggle(mut self, msg: M) -> Self {
        self.on_toggle = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<MultiSelectBuilder<M>> for WidgetNode<M> {
    fn from(b: MultiSelectBuilder<M>) -> Self {
        // ROADMAP 169: each chosen option is a Muted chip (tags were
        // unpainted rows), the placeholder is muted, and `disabled`, never
        // applied, mutes the chips and keeps the list closed.
        use crate::style::{ColorToken, Styled};
        let muted = |text: &str| {
            crate::label_builder::<M>(text)
                .text_color(ColorToken::MutedForeground)
                .build()
        };
        let mut tag_row = row::<M>().gap(4.0).items_center();

        // Find selected options to build tags
        let chosen: Vec<_> = b
            .options
            .iter()
            .enumerate()
            .filter(|(_, opt)| b.selected_values.contains(&opt.value))
            .collect();
        let id = b.id.as_str().to_owned();
        let message = |value: &str| {
            b.on_value
                .map(|f| f(&toggled(&b.selected_values, value)))
                .or(b.on_change.clone())
                .filter(|_| !b.disabled)
        };

        if chosen.is_empty() {
            tag_row = tag_row.child(muted(&b.placeholder));
        } else {
            for (i, opt) in chosen {
                let text = if b.disabled {
                    muted(&opt.label)
                } else {
                    label::<M>(&opt.label)
                };
                let close = crate::foundations::icon::icon::<M>(crate::IconName::Close)
                    .size(12.0)
                    .build();
                // ROADMAP 237: the icon removes its chip when it can send so.
                let close = match message(&opt.value) {
                    Some(message) => column::<M>()
                        .key(format!("{id}-x{i}"))
                        .access_name(format!("Remove {}", opt.label))
                        .on_click(message)
                        .child(close)
                        .build(),
                    None => close,
                };
                let chip = card::<M>().variant(CardVariant::Muted).padding(4.0).child(
                    row::<M>()
                        .gap(4.0)
                        .items_center()
                        .child(text)
                        .child(close)
                        .build(),
                );
                tag_row = tag_row.child(chip.build());
            }
        }

        let open = b.open && !b.disabled;
        let toggle = b.on_toggle.clone().filter(|_| !b.disabled);
        let tag_row = clickable(
            tag_row.build(),
            format!("{id}-toggle"),
            Part::Opens(open),
            toggle,
        );

        // Build the dropdown with all options
        if open {
            let mut dropdown = card::<M>().variant(CardVariant::Outlined);
            // ROADMAP 137: a check icon marks the chosen options, not "✓ ".
            for (i, opt) in b.options.iter().enumerate() {
                let is_chosen = b.selected_values.contains(&opt.value);
                let option =
                    crate::foundations::icon::marked_label::<M>(is_chosen, opt.label.clone());
                dropdown = dropdown.child(clickable(
                    option,
                    format!("{id}-o{i}"),
                    Part::Option(is_chosen),
                    message(&opt.value),
                ));
            }

            column::<M>()
                .key(b.id)
                .gap(2.0)
                .child(tag_row)
                .child(dropdown)
                .build()
        } else {
            column::<M>().key(b.id).gap(2.0).child(tag_row).build()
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

    /// ROADMAP 137: the open dropdown marks chosen options with a check
    /// icon, not a "✓ " text prefix.
    #[test]
    fn chosen_options_draw_a_check_icon_and_plain_labels() {
        let node: WidgetNode<TestMsg> = multi_select::<TestMsg>("tags")
            .option(multi_select_option("Rust", "rs"))
            .option(multi_select_option("Go", "go"))
            .selected_values(vec!["rs".to_string()])
            .open(true)
            .into();
        let dropdown = &node.children()[1];
        let rows: Vec<(bool, String)> = dropdown
            .children()
            .iter()
            .map(|row| {
                let [mark, WidgetNode::Label(l)] = row.children() else {
                    panic!("a mark and a label: {row:?}")
                };
                (
                    crate::foundations::icon::is_icon(mark, crate::IconName::Check),
                    l.text.clone(),
                )
            })
            .collect();
        assert_eq!(
            rows,
            [(true, "Rust".to_string()), (false, "Go".to_string())]
        );
    }

    #[test]
    fn multi_select_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = multi_select("ms1")
            .placeholder("Select items...")
            .option(multi_select_option("A", "a"))
            .option(multi_select_option("B", "b"))
            .selected_values(vec!["a".to_string()])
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
    fn multi_select_builder_defaults() {
        let m = multi_select::<TestMsg>("m");
        assert!(m.placeholder.is_empty());
        assert!(m.options.is_empty());
        assert!(m.selected_values.is_empty());
        assert!(!m.open);
        assert!(!m.disabled);
        assert!(m.on_change.is_none());
    }

    #[test]
    fn multi_select_shows_placeholder_when_empty() {
        let node: WidgetNode<TestMsg> = multi_select("ms")
            .placeholder("Pick something")
            .option(multi_select_option("A", "a"))
            .into();
        let WidgetNode::Column(container) = &node else {
            panic!("expected Column");
        };
        // First child = tag Row
        let WidgetNode::Row(tag_row) = &container.children[0] else {
            panic!("expected Row");
        };
        // When no selection, shows placeholder label
        let WidgetNode::Label(lbl) = &tag_row.children[0] else {
            panic!("expected Label");
        };
        assert_eq!(lbl.text, "Pick something");
    }

    #[test]
    fn multi_select_shows_selected_tags() {
        let node: WidgetNode<TestMsg> = multi_select("ms")
            .option(multi_select_option("Apple", "apple"))
            .option(multi_select_option("Banana", "banana"))
            .selected_values(vec!["apple".to_string()])
            .into();
        let WidgetNode::Column(container) = &node else {
            panic!("expected Column");
        };
        let WidgetNode::Row(tag_row) = &container.children[0] else {
            panic!("expected Row");
        };
        // The tag row has one tag: a Muted chip (ROADMAP 169).
        assert_eq!(tag_row.children.len(), 1);
        let WidgetNode::Card(chip) = &tag_row.children[0] else {
            panic!("expected a Card chip");
        };
        assert_eq!(chip.variant, CardVariant::Muted);
    }

    #[test]
    fn multi_select_open_shows_dropdown() {
        let node: WidgetNode<TestMsg> = multi_select("ms")
            .option(multi_select_option("Red", "red"))
            .open(true)
            .into();
        let WidgetNode::Column(container) = &node else {
            panic!("expected Column");
        };
        assert_eq!(container.children.len(), 2);
        let WidgetNode::Card(_) = &container.children[1] else {
            panic!("expected Card dropdown");
        };
    }

    /// ROADMAP 169: the placeholder is muted, and `disabled` mutes the chips
    /// and keeps the list closed.
    #[test]
    fn disabled_mutes_the_chips_and_keeps_the_list_closed() {
        let muted = Some(crate::style::ColorToken::MutedForeground);
        for disabled in [false, true] {
            let node: WidgetNode<TestMsg> = multi_select("ms")
                .option(multi_select_option("Red", "red"))
                .selected_values(vec!["red".to_string()])
                .open(true)
                .disabled(disabled)
                .into();
            let WidgetNode::Column(col) = &node else {
                panic!("expected Column");
            };
            assert_eq!(col.children.len(), if disabled { 1 } else { 2 });
            let chip = &col.children[0].children()[0];
            let WidgetNode::Label(text) = &chip.children()[0].children()[0] else {
                panic!("expected the chip label");
            };
            assert_eq!(text.text, "Red");
            assert_eq!(text.style.text_color, disabled.then_some(muted).flatten());
        }
        let empty: WidgetNode<TestMsg> = multi_select("ms").placeholder("Pick").into();
        let WidgetNode::Label(hint) = &empty.children()[0].children()[0] else {
            panic!("expected the placeholder");
        };
        assert_eq!(hint.style.text_color, muted);
    }
}
