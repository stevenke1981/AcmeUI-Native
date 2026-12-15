//! Callout content block.
use crate::WidgetNode;
pub fn callout<M: Clone + 'static>(
    title: impl Into<String>,
    body: impl Into<String>,
) -> WidgetNode<M> {
    // ROADMAP 173: a padded Muted panel; the plain card's text touched its
    // edge.
    crate::card::<M>()
        .variant(crate::CardVariant::Muted)
        .padding(12.0)
        .child(
            crate::column::<M>()
                .gap(4.0)
                .child(crate::label(title))
                .child(crate::label(body))
                .build(),
        )
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ROADMAP 173: a padded Muted panel holding the title and the body.
    #[test]
    fn the_callout_is_a_padded_muted_panel() {
        let node: WidgetNode<()> = callout("Tip", "Body");
        let WidgetNode::Card(card) = &node else {
            panic!("expected Card");
        };
        assert_eq!(card.variant, crate::CardVariant::Muted);
        assert_eq!(card.padding, acmeui_layout::Edges::all(12.0));
        let texts: Vec<_> = card.children[0]
            .children()
            .iter()
            .filter_map(|c| match c {
                WidgetNode::Label(l) => Some(l.text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(texts, ["Tip", "Body"]);
    }
}
