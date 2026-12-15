//! Compact metric card.
use crate::WidgetNode;
pub fn metric_card<M: Clone + 'static>(
    label: impl Into<String>,
    value: impl Into<String>,
) -> WidgetNode<M> {
    // ROADMAP 209: the card is padded, the label muted and the value large;
    // the text sat on the card's edge, all of it plain body text.
    use crate::style::{ColorToken, Styled};
    crate::card::<M>()
        .padding(12.0)
        .child(
            crate::column::<M>()
                .gap(4.0)
                .child(
                    crate::label_builder::<M>(label)
                        .text_color(ColorToken::MutedForeground)
                        .build(),
                )
                .child(
                    crate::label_builder::<M>(value)
                        .font_size(VALUE_SIZE)
                        .build(),
                )
                .build(),
        )
        .build()
}

/// The value's text size (ROADMAP 209).
const VALUE_SIZE: f32 = 20.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// ROADMAP 209: a padded card with a muted label and a 20 px value.
    #[test]
    fn the_card_is_padded_with_a_muted_label_and_a_large_value() {
        use crate::style::ColorToken;
        let node: WidgetNode<()> = metric_card("Revenue", "NT$ 86,400");
        let WidgetNode::Card(card) = &node else {
            panic!("expected a card");
        };
        assert_eq!(card.padding, acmeui_layout::Edges::all(12.0));
        let WidgetNode::Column(col) = &card.children[0] else {
            panic!("expected the column");
        };
        let ink = |n: &WidgetNode<()>| match n {
            WidgetNode::Label(l) => (l.text.clone(), l.style.text_color, l.font_size),
            other => panic!("expected a label, got {other:?}"),
        };
        assert_eq!(
            ink(&col.children[0]),
            ("Revenue".into(), Some(ColorToken::MutedForeground), None)
        );
        assert_eq!(
            ink(&col.children[1]),
            ("NT$ 86,400".into(), None, Some(20.0))
        );
    }
}
