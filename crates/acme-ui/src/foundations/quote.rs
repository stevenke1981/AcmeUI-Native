//! Quote block.
use crate::WidgetNode;
pub fn quote<M: Clone + 'static>(
    text: impl Into<String>,
    author: Option<impl Into<String>>,
) -> WidgetNode<M> {
    let mut c = crate::column::<M>().gap(4.0).child(crate::label(text));
    // ROADMAP 209: the author is muted, set apart from the quoted text.
    if let Some(a) = author {
        use crate::style::{ColorToken, Styled};
        c = c.child(
            crate::label_builder::<M>(a)
                .text_color(ColorToken::MutedForeground)
                .build(),
        );
    }
    c.build()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ROADMAP 209: the quoted text is plain and the author muted.
    #[test]
    fn the_author_is_muted() {
        use crate::style::ColorToken;
        let node: WidgetNode<()> = quote("Simple things.", Some("Alan Kay"));
        let WidgetNode::Column(col) = &node else {
            panic!("expected a column");
        };
        let ink = |n: &WidgetNode<()>| match n {
            WidgetNode::Label(l) => (l.text.clone(), l.style.text_color),
            other => panic!("expected a label, got {other:?}"),
        };
        assert_eq!(ink(&col.children[0]), ("Simple things.".into(), None));
        assert_eq!(
            ink(&col.children[1]),
            ("Alan Kay".into(), Some(ColorToken::MutedForeground))
        );
    }
}
