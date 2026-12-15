//! Notice banner shorthand.
use crate::WidgetNode;
pub fn notice<M: Clone + 'static>(text: impl Into<String>) -> WidgetNode<M> {
    // ROADMAP 173: an outlined, padded box; the plain card's text touched
    // its edge.
    crate::card::<M>()
        .variant(crate::CardVariant::Outlined)
        .padding(8.0)
        .child(crate::label(text))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ROADMAP 173: an outlined box with 8 px of padding.
    #[test]
    fn the_notice_is_an_outlined_padded_box() {
        let node: WidgetNode<()> = notice("Saved");
        let WidgetNode::Card(card) = &node else {
            panic!("expected Card");
        };
        assert_eq!(card.variant, crate::CardVariant::Outlined);
        assert_eq!(card.padding, acmeui_layout::Edges::all(8.0));
        assert!(matches!(&card.children[0], WidgetNode::Label(l) if l.text == "Saved"));
    }
}
