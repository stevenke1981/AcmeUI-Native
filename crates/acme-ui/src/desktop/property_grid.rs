//! PropertyGrid — a key-value property listing like an inspector panel.

use crate::*;

/// A single property row in the grid.
#[derive(Clone, Debug)]
pub struct PropertyItem {
    pub label: String,
    pub value: String,
    pub editable: bool,
}

impl PropertyItem {
    /// Create a new property item.
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            editable: false,
        }
    }

    /// Mark this property as editable.
    pub fn editable(mut self, value: bool) -> Self {
        self.editable = value;
        self
    }
}

/// Builder for a PropertyGrid component.
pub struct PropertyGridBuilder<M> {
    pub id: WidgetKey,
    pub items: Vec<PropertyItem>,
    pub alternating_rows: bool,
    pub on_change: Option<M>,
}

/// Create a new PropertyGrid builder.
pub fn property_grid<M: Clone + 'static>(id: impl Into<WidgetKey>) -> PropertyGridBuilder<M> {
    PropertyGridBuilder {
        id: id.into(),
        items: Vec::new(),
        alternating_rows: true,
        on_change: None,
    }
}

impl<M: Clone + 'static> PropertyGridBuilder<M> {
    /// Add a single property item by label and value.
    pub fn item(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.items.push(PropertyItem::new(label, value));
        self
    }

    /// Set all property items at once.
    pub fn items(mut self, items: Vec<PropertyItem>) -> Self {
        self.items = items;
        self
    }

    /// Toggle alternating row backgrounds.
    pub fn alternating_rows(mut self, value: bool) -> Self {
        self.alternating_rows = value;
        self
    }

    /// Set the message dispatched when a property value changes.
    pub fn on_change(mut self, msg: M) -> Self {
        self.on_change = Some(msg);
        self
    }
}

/// Space around each row's name and value (ROADMAP 159).
const ROW_PADDING: f32 = 6.0;

impl<M: Clone + 'static> From<PropertyGridBuilder<M>> for WidgetNode<M> {
    fn from(b: PropertyGridBuilder<M>) -> Self {
        let mut col = column::<M>().key(b.id).gap(0.0);

        // ROADMAP 159: the name takes 40 % in the muted text token and the
        // value the rest, 12 px apart; they were painted against each other
        // ("Width1280"). With `alternating_rows`, every second row is a
        // muted card (only cards paint a background); the flag was stored
        // but never applied.
        use crate::style::{ColorToken, Styled};
        for (i, item) in b.items.iter().enumerate() {
            let line = row::<M>()
                .gap(12.0)
                .child(
                    crate::label_builder::<M>(item.label.clone())
                        .text_color(ColorToken::MutedForeground)
                        .wrap(crate::LabelWrap::Character)
                        .w(crate::Length::Percent(0.4))
                        .flex_shrink(0.0)
                        .build(),
                )
                .child(
                    crate::label_builder::<M>(item.value.clone())
                        .wrap(crate::LabelWrap::Character)
                        .min_w(crate::Length::px(0.0))
                        .flex_1()
                        .build(),
                )
                .build();
            let cell = if b.alternating_rows && i % 2 == 1 {
                card::<M>()
                    .variant(CardVariant::Muted)
                    .border_radius(4.0)
                    .padding(ROW_PADDING)
                    .child(line)
                    .build()
            } else {
                column::<M>().padding(ROW_PADDING).child(line).build()
            };
            col = col.child(cell);
        }

        col.build()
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
    fn property_grid_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = property_grid("pg")
            .item("Width", "800")
            .item("Height", "600")
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert_eq!(layout.children.len(), 2);
    }

    #[test]
    fn property_grid_builder_defaults() {
        let pg = property_grid::<TestMsg>("pg");
        assert!(pg.items.is_empty());
        assert!(pg.alternating_rows);
        assert!(pg.on_change.is_none());
    }

    #[test]
    fn property_grid_field_setters_work() {
        let pg = property_grid::<TestMsg>("pg")
            .item("Name", "Alice")
            .item("Age", "30")
            .alternating_rows(false);

        assert_eq!(pg.items.len(), 2);
        assert_eq!(pg.items[0].label, "Name");
        assert_eq!(pg.items[0].value, "Alice");
        assert_eq!(pg.items[1].label, "Age");
        assert_eq!(pg.items[1].value, "30");
        assert!(!pg.alternating_rows);
    }

    /// ROADMAP 159: the name and value are separate cells 12 px apart, the
    /// name muted at 40 %; every second row is a muted card only with
    /// alternating rows.
    #[test]
    fn rows_separate_name_and_value_and_alternate_muted_cards() {
        use crate::style::ColorToken;
        let grid = || {
            property_grid::<TestMsg>("pg")
                .item("Width", "1280")
                .item("Height", "720")
                .item("Depth", "32")
        };
        let line = |cell: &WidgetNode<TestMsg>| -> (String, String) {
            let WidgetNode::Row(r) = &cell.children()[0] else {
                panic!("expected the name / value row");
            };
            assert_eq!(r.gap, 12.0);
            let [WidgetNode::Label(name), WidgetNode::Label(value)] = r.children.as_slice() else {
                panic!("expected two labels");
            };
            assert_eq!(name.style.text_color, Some(ColorToken::MutedForeground));
            assert_eq!(name.style.width, Some(crate::Length::Percent(0.4)));
            assert_eq!(value.style.text_color, None);
            assert_eq!(value.style.flex_grow, Some(1.0));
            (name.text.clone(), value.text.clone())
        };
        let striped: WidgetNode<TestMsg> = grid().into();
        let kinds: Vec<bool> = striped
            .children()
            .iter()
            .map(|c| matches!(c, WidgetNode::Card(card) if card.variant == CardVariant::Muted))
            .collect();
        assert_eq!(kinds, [false, true, false]);
        let pairs: Vec<_> = striped.children().iter().map(line).collect();
        assert_eq!(
            pairs,
            [
                ("Width".to_string(), "1280".to_string()),
                ("Height".to_string(), "720".to_string()),
                ("Depth".to_string(), "32".to_string()),
            ]
        );
        let plain: WidgetNode<TestMsg> = grid().alternating_rows(false).into();
        assert!(
            plain
                .children()
                .iter()
                .all(|c| matches!(c, WidgetNode::Column(_)))
        );
    }
}
