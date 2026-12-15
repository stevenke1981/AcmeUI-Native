//! Small semantic chip.
use crate::WidgetNode;
pub fn chip<M: Clone + 'static>(text: impl Into<String>) -> WidgetNode<M> {
    // ROADMAP 173: a Muted pill around the text, as `tag_input`'s chips; it
    // was a bare label.
    crate::card::<M>()
        .variant(crate::CardVariant::Muted)
        .padding(4.0)
        .border_radius(999.0)
        .child(crate::label(text))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ROADMAP 173: a Muted pill around the text.
    #[test]
    fn the_chip_is_a_muted_pill() {
        let node: WidgetNode<()> = chip("Design");
        let WidgetNode::Card(card) = &node else {
            panic!("expected Card");
        };
        assert_eq!(card.variant, crate::CardVariant::Muted);
        assert_eq!(card.border_radius, Some(999.0));
        assert!(matches!(&card.children[0], WidgetNode::Label(l) if l.text == "Design"));
    }
}
