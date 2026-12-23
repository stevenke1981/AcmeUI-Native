//! Transfer component — two-column transfer list.
//!
//! Renders a Row with a source Column, a middle button Column (▶ / ◀), and a
//! target Column. Items can be visually marked as selected.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

use super::value::{Part, clickable, send, toggled};

/// An item in the transfer list.
#[derive(Clone, Debug)]
pub struct TransferItem {
    pub label: String,
    pub value: String,
    pub disabled: bool,
}

/// The values on each side of a transfer list, in order, and which of them
/// are selected (ROADMAP 237).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TransferState {
    pub source: Vec<String>,
    pub target: Vec<String>,
    pub source_selected: Vec<String>,
    pub target_selected: Vec<String>,
}

/// Move the selected, enabled `items` of one side to the end of the other.
/// `None` when there are none.
fn moved(
    items: &[TransferItem],
    selected: &[String],
    other: &[TransferItem],
) -> Option<(Vec<String>, Vec<String>)> {
    let values = |items: &[TransferItem]| items.iter().map(|i| i.value.clone()).collect::<Vec<_>>();
    let (moving, staying): (Vec<_>, Vec<_>) = items
        .iter()
        .cloned()
        .partition(|item| !item.disabled && selected.contains(&item.value));
    if moving.is_empty() {
        return None;
    }
    let mut other = values(other);
    other.extend(values(&moving));
    Some((values(&staying), other))
}

/// Builder for a Transfer component.
pub struct TransferBuilder<M> {
    pub id: WidgetKey,
    pub source: Vec<TransferItem>,
    pub target: Vec<TransferItem>,
    pub source_selected: Vec<String>,
    pub target_selected: Vec<String>,
    pub on_change: Option<M>,
    /// See [`Self::on_value`].
    pub on_value: Option<fn(&TransferState) -> M>,
}

/// Create a new Transfer builder.
pub fn transfer<M: Clone + 'static>(id: impl Into<WidgetKey>) -> TransferBuilder<M> {
    TransferBuilder {
        id: id.into(),
        source: vec![],
        target: vec![],
        source_selected: vec![],
        target_selected: vec![],
        on_change: None,
        on_value: None,
    }
}

/// Create a transfer list item.
pub fn transfer_item(label: impl Into<String>, value: impl Into<String>) -> TransferItem {
    TransferItem {
        label: label.into(),
        value: value.into(),
        disabled: false,
    }
}

impl TransferItem {
    /// Mark the item as disabled.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
}

impl<M: Clone + 'static> TransferBuilder<M> {
    /// Add a source-side item.
    pub fn source_item(mut self, item: TransferItem) -> Self {
        self.source.push(item);
        self
    }

    /// Add a target-side item.
    pub fn target_item(mut self, item: TransferItem) -> Self {
        self.target.push(item);
        self
    }

    /// Set the source-side selected values.
    pub fn source_selected(mut self, values: Vec<String>) -> Self {
        self.source_selected = values;
        self
    }

    /// Set the target-side selected values.
    pub fn target_selected(mut self, values: Vec<String>) -> Self {
        self.target_selected = values;
        self
    }

    /// Set the message dispatched when items are transferred.
    pub fn on_change(mut self, msg: M) -> Self {
        self.on_change = Some(msg);
        self
    }

    /// Send `f(state)` with the new state when an item is clicked, which
    /// selects or deselects it, and when a move button is clicked (ROADMAP 237).
    /// Disabled items do neither. It takes the place of `on_change`, which only
    /// the move buttons send.
    pub fn on_value(mut self, f: fn(&TransferState) -> M) -> Self {
        self.on_value = Some(f);
        self
    }
}

/// Render a list of items inside a Card.
fn render_item_list<M: Clone + 'static>(
    items: &[TransferItem],
    selected: &[String],
    header: &str,
    count: usize,
    key: &str,
    message: &dyn Fn(&TransferItem) -> Option<M>,
) -> WidgetNode<M> {
    let header = label::<M>(format!("{header} ({count})"));
    let mut list_col = column::<M>().gap(2.0).child(header);

    for (i, item) in items.iter().enumerate() {
        let is_selected = selected.contains(&item.value);
        let item_card = card::<M>()
            .padding(6.0)
            .variant(if is_selected {
                CardVariant::Interactive
            } else {
                CardVariant::Plain
            })
            .child(label::<M>(item.label.clone()));
        list_col = list_col.child(clickable(
            item_card.build(),
            format!("{key}{i}"),
            Part::Option(is_selected),
            message(item).filter(|_| !item.disabled),
        ));
    }

    let panel = card::<M>()
        .variant(CardVariant::Outlined)
        .padding(8.0)
        .child(list_col);

    panel.build()
}

impl<M: Clone + 'static> From<TransferBuilder<M>> for WidgetNode<M> {
    fn from(b: TransferBuilder<M>) -> Self {
        let id = b.id.as_str().to_owned();
        let values = |items: &[TransferItem]| items.iter().map(|i| i.value.clone()).collect();
        let state = TransferState {
            source: values(&b.source),
            target: values(&b.target),
            source_selected: b.source_selected.clone(),
            target_selected: b.target_selected.clone(),
        };
        let send_state = |change: &dyn Fn(&mut TransferState)| {
            b.on_value.map(|f| {
                let mut next = state.clone();
                change(&mut next);
                f(&next)
            })
        };
        // ROADMAP 237: the move buttons sent nothing.
        let to_target = moved(&b.source, &b.source_selected, &b.target).and_then(|(from, to)| {
            send_state(&|next| {
                (next.source, next.target) = (from.clone(), to.clone());
                next.source_selected.retain(|v| from.contains(v));
            })
            .or(b.on_change.clone())
        });
        let to_source = moved(&b.target, &b.target_selected, &b.source).and_then(|(from, to)| {
            send_state(&|next| {
                (next.target, next.source) = (from.clone(), to.clone());
                next.target_selected.retain(|v| from.contains(v));
            })
            .or(b.on_change.clone())
        });

        let source_panel = render_item_list::<M>(
            &b.source,
            &b.source_selected,
            "Source",
            b.source.len(),
            &format!("{id}-s"),
            &|item| {
                send_state(&|next| {
                    next.source_selected = toggled(&next.source_selected, &item.value);
                })
            },
        );

        let middle = column::<M>()
            .gap(8.0)
            .child(
                // ROADMAP 149: Chevron icons, not "▶" / "◀" glyphs.
                send(
                    button::<M>(format!("{id}-to").as_str(), "")
                        .leading_icon(acmeui_widgets::IconName::ChevronRight)
                        .with_accessible_name("Move to target"),
                    to_target,
                ),
            )
            .child(send(
                button::<M>(format!("{id}-from").as_str(), "")
                    .leading_icon(acmeui_widgets::IconName::ChevronLeft)
                    .with_accessible_name("Move to source"),
                to_source,
            ));

        let target_panel = render_item_list::<M>(
            &b.target,
            &b.target_selected,
            "Target",
            b.target.len(),
            &format!("{id}-t"),
            &|item| {
                send_state(&|next| {
                    next.target_selected = toggled(&next.target_selected, &item.value);
                })
            },
        );

        row::<M>()
            .key(b.id)
            .gap(8.0)
            .child(source_panel)
            .child(middle)
            .child(target_panel)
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
    use acmeui_layout::LayoutKind;

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn transfer_builder_defaults() {
        let t = transfer::<TestMsg>("t");
        assert!(t.source.is_empty());
        assert!(t.target.is_empty());
        assert!(t.source_selected.is_empty());
        assert!(t.target_selected.is_empty());
    }

    #[test]
    fn transfer_renders_row_with_three_panels() {
        let node: WidgetNode<TestMsg> = transfer("t")
            .source_item(transfer_item("Item 1", "1"))
            .source_item(transfer_item("Item 2", "2"))
            .target_item(transfer_item("Item A", "a"))
            .into();
        let WidgetNode::Row(row) = &node else {
            panic!("expected Row variant");
        };
        // source panel + middle buttons + target panel = 3 children
        assert_eq!(row.children.len(), 3);
    }

    #[test]
    fn transfer_source_item_count_in_header() {
        let node: WidgetNode<TestMsg> = transfer("t")
            .source_item(transfer_item("A", "a"))
            .source_item(transfer_item("B", "b"))
            .target_item(transfer_item("C", "c"))
            .into();
        let WidgetNode::Row(row) = &node else {
            panic!("expected Row");
        };
        // Source panel contains header "Source (2)"
        let WidgetNode::Card(source_card) = &row.children[0] else {
            panic!("expected Card for source panel");
        };
        let WidgetNode::Column(source_col) = &source_card.children[0] else {
            panic!("expected Column inside source Card");
        };
        let WidgetNode::Label(header) = &source_col.children[0] else {
            panic!("expected Label header");
        };
        assert_eq!(header.text, "Source (2)");
    }

    #[test]
    fn transfer_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = transfer("t")
            .source_item(transfer_item("X", "x"))
            .target_item(transfer_item("Y", "y"))
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Row);
        assert!(!layout.children.is_empty());
    }

    /// ROADMAP 149: the move buttons draw Chevron icons and keep their names.
    #[test]
    fn the_move_buttons_draw_chevron_icons() {
        fn buttons<M>(
            n: &WidgetNode<M>,
            out: &mut Vec<(String, Option<acmeui_widgets::IconName>, Option<String>)>,
        ) {
            if let WidgetNode::Button(b) = n {
                out.push((
                    b.label.clone(),
                    b.leading_icon,
                    b.accessible_name().map(str::to_string),
                ));
            }
            n.children().iter().for_each(|c| buttons(c, out));
        }
        let node: WidgetNode<TestMsg> = transfer("t").into();
        let mut found = Vec::new();
        buttons(&node, &mut found);
        use acmeui_widgets::IconName::{ChevronLeft, ChevronRight};
        assert_eq!(
            found,
            [
                (
                    String::new(),
                    Some(ChevronRight),
                    Some("Move to target".into())
                ),
                (
                    String::new(),
                    Some(ChevronLeft),
                    Some("Move to source".into())
                ),
            ]
        );
    }
}
