//! Select (dropdown) component.
//!
//! Renders as a Column with an outlined trigger showing the selected label
//! or placeholder with a chevron and, while open, a Card listing the
//! options with the selected one checked (ROADMAP 161).

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

use super::value::{Part, clickable};

/// A single selectable option.
#[derive(Clone, Debug)]
pub struct SelectOption {
    pub label: String,
    pub value: String,
}

impl SelectOption {
    /// Create a new SelectOption.
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }
}

/// Builder for a Select component.
pub struct SelectBuilder<M> {
    pub id: WidgetKey,
    pub placeholder: String,
    pub options: Vec<SelectOption>,
    pub selected_index: Option<usize>,
    pub open: bool,
    pub disabled: bool,
    pub on_select: Option<M>,
    /// See [`Self::on_value`].
    pub on_value: Option<fn(&str) -> M>,
    /// See [`Self::on_toggle`].
    pub on_toggle: Option<M>,
}

/// Create a new Select builder.
pub fn select<M: Clone + 'static>(id: impl Into<WidgetKey>) -> SelectBuilder<M> {
    SelectBuilder {
        id: id.into(),
        placeholder: String::new(),
        options: vec![],
        selected_index: None,
        open: false,
        disabled: false,
        on_select: None,
        on_value: None,
        on_toggle: None,
    }
}

impl<M: Clone + 'static> SelectBuilder<M> {
    /// Set the placeholder text shown when no option is selected.
    pub fn placeholder(mut self, value: impl Into<String>) -> Self {
        self.placeholder = value.into();
        self
    }

    /// Add an option to the dropdown.
    pub fn option(mut self, opt: SelectOption) -> Self {
        self.options.push(opt);
        self
    }

    /// Set the index of the currently selected option.
    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected_index = index;
        self
    }

    /// Set whether the dropdown is open.
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }

    /// Set whether the select is disabled.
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
    /// (ROADMAP 237). It takes the place of `on_select`.
    pub fn on_value(mut self, f: fn(&str) -> M) -> Self {
        self.on_value = Some(f);
        self
    }

    /// Send `msg` when the trigger is clicked, to open or close it
    /// (ROADMAP 237). The host owns `open`.
    pub fn on_toggle(mut self, msg: M) -> Self {
        self.on_toggle = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<SelectBuilder<M>> for WidgetNode<M> {
    fn from(b: SelectBuilder<M>) -> Self {
        // Determine the displayed text
        let trigger_text = b
            .selected_index
            .and_then(|idx| b.options.get(idx))
            .map(|opt| opt.label.as_str())
            .unwrap_or(&b.placeholder);

        // ROADMAP 147: the caret is the ChevronDown icon, not a "▾" glyph.
        // ROADMAP 161: the trigger is an outlined field (only cards paint a
        // border) that reports its text and whether the list is shown; the
        // caret turns up while open. A disabled select is muted and never
        // shows its list. The list was always shown before, whatever `open`
        // said, and the selected option was not marked.
        use crate::style::{ColorToken, Styled};
        let open = b.open && !b.disabled;
        let mut text = crate::label_builder::<M>(trigger_text)
            .min_w(crate::Length::px(0.0))
            .flex_1();
        if b.disabled || b.selected_index.is_none() {
            text = text.text_color(ColorToken::MutedForeground);
        }
        let caret = if open {
            acmeui_widgets::IconName::ChevronUp
        } else {
            acmeui_widgets::IconName::ChevronDown
        };
        let trigger = card::<M>()
            .key(format!("{}_trigger", b.id.as_str()))
            .variant(CardVariant::Outlined)
            .padding(8.0)
            .access_name(trigger_text)
            .access_expanded(open)
            .child(
                row::<M>()
                    .gap(8.0)
                    .items_center()
                    .child(text.build())
                    .child(crate::foundations::icon::icon::<M>(caret).build()),
            );

        let id = b.id.as_str().to_owned();
        let toggle = b.on_toggle.filter(|_| !b.disabled);
        let trigger = clickable(
            trigger.build(),
            format!("{id}-toggle"),
            Part::Opens(open),
            toggle,
        );
        let mut select = column::<M>().key(b.id).gap(2.0).child(trigger);
        if open {
            // Each option has a check mark slot; the selected one shows the
            // check and reports itself selected.
            let mut list = card::<M>().variant(CardVariant::Outlined).padding(4.0);
            for (i, opt) in b.options.iter().enumerate() {
                let selected = b.selected_index == Some(i);
                let mut text = label::<M>(&opt.label);
                if let WidgetNode::Label(ref mut l) = text {
                    l.decorative = true;
                }
                let message = b.on_value.map(|f| f(&opt.value)).or(b.on_select.clone());
                let option = row::<M>()
                    .gap(8.0)
                    .items_center()
                    .padding(4.0)
                    .access_name(&opt.label)
                    .access_selected(selected)
                    .child(crate::foundations::icon::selection_mark::<M>(selected))
                    .child(text);
                list = list.child(match message {
                    Some(message) => option.key(format!("{id}-o{i}")).on_click(message),
                    None => option,
                });
            }
            select = select.child(list);
        }
        select.build()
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
    fn select_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = select("sel1")
            .placeholder("Choose...")
            .option(SelectOption::new("Apple", "apple"))
            .option(SelectOption::new("Banana", "banana"))
            .open(true)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        // The trigger, then the open list with its two options.
        assert_eq!(layout.children.len(), 2);
        assert!(!layout.children[1].children.is_empty());
    }

    #[test]
    fn select_builder_defaults() {
        let s = select::<TestMsg>("s");
        assert!(s.placeholder.is_empty());
        assert!(s.options.is_empty());
        assert!(s.selected_index.is_none());
        assert!(!s.open);
        assert!(!s.disabled);
        assert!(s.on_select.is_none());
    }

    fn trigger_text(node: &WidgetNode<TestMsg>) -> String {
        let WidgetNode::Card(trigger) = &node.children()[0] else {
            panic!("expected the trigger card");
        };
        let WidgetNode::Label(l) = &trigger.children[0].children()[0] else {
            panic!("expected the trigger label");
        };
        l.text.clone()
    }

    #[test]
    fn select_selected_shows_label() {
        let node: WidgetNode<TestMsg> = select("sel")
            .placeholder("Pick")
            .option(SelectOption::new("Item1", "i1"))
            .option(SelectOption::new("Item2", "i2"))
            .selected_index(Some(0))
            .into();
        assert_eq!(trigger_text(&node), "Item1");
    }

    /// ROADMAP 161: the list is shown only while open and not disabled; the
    /// trigger reports its text and expanded state, its caret turns up, and
    /// the selected option shows the check and reports itself selected.
    #[test]
    fn the_list_follows_open_and_marks_the_selected_option() {
        use crate::foundations::icon::is_icon;
        use acmeui_widgets::IconName;
        let base = || {
            select::<TestMsg>("s")
                .placeholder("Pick")
                .option(SelectOption::new("Taipei", "tpe"))
                .option(SelectOption::new("Kaohsiung", "khh"))
                .selected_index(Some(1))
        };
        fn has_icon(n: &WidgetNode<TestMsg>, name: IconName) -> bool {
            is_icon(n, name) || n.children().iter().any(|c| has_icon(c, name))
        }
        for (open, disabled, shown) in [
            (false, false, false),
            (true, false, true),
            (true, true, false),
        ] {
            let node: WidgetNode<TestMsg> = base().open(open).disabled(disabled).into();
            assert_eq!(node.children().len(), if shown { 2 } else { 1 });
            let trigger = &node.children()[0];
            let state = trigger.access_state().expect("trigger state");
            assert_eq!(state.name.as_deref(), Some("Kaohsiung"));
            assert_eq!(state.expanded, Some(shown));
            assert_eq!(has_icon(trigger, IconName::ChevronUp), shown);
            assert_eq!(has_icon(trigger, IconName::ChevronDown), !shown);
            let WidgetNode::Card(card) = trigger else {
                panic!("expected the trigger card");
            };
            assert_eq!(card.variant, CardVariant::Outlined);
            let WidgetNode::Label(text) = &card.children[0].children()[0] else {
                panic!("expected the trigger label");
            };
            let muted = Some(crate::style::ColorToken::MutedForeground);
            assert_eq!(text.style.text_color == muted, disabled);
            if shown {
                let options = node.children()[1].children();
                assert_eq!(options.len(), 2);
                for (i, option) in options.iter().enumerate() {
                    let state = option.access_state().expect("option state");
                    assert_eq!(state.selected, Some(i == 1));
                    assert_eq!(has_icon(option, IconName::Check), i == 1);
                }
            }
        }
        // With nothing selected, the placeholder is shown muted.
        let empty: WidgetNode<TestMsg> = select("s").placeholder("Pick").into();
        assert_eq!(trigger_text(&empty), "Pick");
        let WidgetNode::Card(card) = &empty.children()[0] else {
            panic!("expected the trigger card");
        };
        let WidgetNode::Label(text) = &card.children[0].children()[0] else {
            panic!("expected the trigger label");
        };
        assert_eq!(
            text.style.text_color,
            Some(crate::style::ColorToken::MutedForeground)
        );
    }

    /// ROADMAP 147: the trigger's caret is the ChevronDown icon.
    #[test]
    fn the_trigger_caret_is_the_chevron_icon() {
        let node: WidgetNode<TestMsg> = select("s").placeholder("Pick").into();
        fn find(n: &WidgetNode<TestMsg>) -> bool {
            crate::foundations::icon::is_icon(n, acmeui_widgets::IconName::ChevronDown)
                || n.children().iter().any(find)
        }
        assert!(find(&node));
        fn texts(n: &WidgetNode<TestMsg>, out: &mut Vec<String>) {
            if let WidgetNode::Label(l) = n {
                out.push(l.text.clone());
            }
            n.children().iter().for_each(|c| texts(c, out));
        }
        let mut all = Vec::new();
        texts(&node, &mut all);
        assert!(!all.iter().any(|t| t.contains('▾')), "{all:?}");
    }
}
