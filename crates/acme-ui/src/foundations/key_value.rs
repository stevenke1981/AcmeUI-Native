//! Key/value display row.
use crate::WidgetNode;
pub fn key_value<M: Clone + 'static>(
    key: impl Into<String>,
    value: impl Into<String>,
) -> WidgetNode<M> {
    // ROADMAP 212: the key is muted, set apart from its value.
    use crate::style::{ColorToken, Styled};
    crate::row::<M>()
        .gap(8.0)
        .child(
            crate::label_builder::<M>(key)
                .text_color(ColorToken::MutedForeground)
                .build(),
        )
        .child(crate::label(value))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ROADMAP 212: a muted key and a plain value.
    #[test]
    fn the_key_is_muted() {
        use crate::style::ColorToken;
        let node: WidgetNode<()> = key_value("Region", "Taipei");
        let WidgetNode::Row(row) = &node else {
            panic!("expected a row");
        };
        let ink = |n: &WidgetNode<()>| match n {
            WidgetNode::Label(l) => (l.text.clone(), l.style.text_color),
            other => panic!("expected a label, got {other:?}"),
        };
        assert_eq!(
            ink(&row.children[0]),
            ("Region".into(), Some(ColorToken::MutedForeground))
        );
        assert_eq!(ink(&row.children[1]), ("Taipei".into(), None));
    }
}
