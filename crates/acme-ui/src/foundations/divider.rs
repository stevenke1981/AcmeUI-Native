//! Divider component for separating content with an optional label.

use crate::WidgetNode;
use crate::style::{ColorToken, Styled};

/// A full-width 1 px rule in the theme's border colour.
fn rule<M: Clone + 'static>(key: &str) -> WidgetNode<M> {
    crate::row::<M>()
        .key(key)
        .height(1.0)
        .flex_1()
        .bg(ColorToken::Border)
        .build()
}

/// Build a horizontal divider: a full-width 1 px rule in the theme's border
/// colour.
pub fn divider<M: Clone + 'static>() -> WidgetNode<M> {
    crate::row::<M>()
        .key("acmeui-divider")
        .height(1.0)
        .w_full()
        .bg(ColorToken::Border)
        .build()
}

/// Build a labeled divider: a rule, the muted label, and a rule.
pub fn labeled_divider<M: Clone + 'static>(label: impl Into<String>) -> WidgetNode<M> {
    crate::row::<M>()
        .key("acmeui-labeled-divider")
        .gap(8.0)
        .w_full()
        .items_center()
        .child(rule("acmeui-labeled-divider-start"))
        .child(
            crate::label_builder(label)
                .text_color(ColorToken::MutedForeground)
                .build(),
        )
        .child(rule("acmeui-labeled-divider-end"))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_widgets::WidgetNode;

    #[test]
    fn divider_is_a_full_width_border_coloured_rule() {
        let WidgetNode::Row(row) = divider::<()>() else {
            panic!("expected Row")
        };
        assert_eq!(row.style.background, Some(ColorToken::Border));
        assert!(row.children.is_empty());
    }

    #[test]
    fn labeled_divider_puts_the_muted_label_between_two_rules() {
        let node = labeled_divider::<()>("Advanced");
        let children = node.children();
        assert_eq!(children.len(), 3);
        for rule in [&children[0], &children[2]] {
            let WidgetNode::Row(r) = rule else {
                panic!("expected rule")
            };
            assert_eq!(r.style.background, Some(ColorToken::Border));
        }
        let WidgetNode::Label(l) = &children[1] else {
            panic!("expected Label")
        };
        assert_eq!(l.text, "Advanced");
        assert_eq!(l.style.text_color, Some(ColorToken::MutedForeground));
    }
}
