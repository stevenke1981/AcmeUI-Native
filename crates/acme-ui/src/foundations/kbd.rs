//! Kbd component — a keyboard key: a 12 px label in a small outlined box
//! (ROADMAP 173; it was a bare label).

use crate::WidgetNode;

/// Builder for a keyboard shortcut (kbd) widget.
pub struct KbdBuilder<M> {
    pub text: String,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a kbd builder.
pub fn kbd<M>(text: impl Into<String>) -> KbdBuilder<M> {
    KbdBuilder {
        text: text.into(),
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> KbdBuilder<M> {
    /// Build the kbd widget.
    pub fn build(self) -> WidgetNode<M> {
        let mut lbl = crate::label(self.text);
        if let WidgetNode::Label(ref mut l) = lbl {
            l.font_size = Some(12.0);
        }
        crate::card::<M>()
            .variant(crate::CardVariant::Outlined)
            .padding(4.0)
            .border_radius(4.0)
            .child(lbl)
            .build()
    }
}

impl<M: Clone + 'static> From<KbdBuilder<M>> for WidgetNode<M> {
    fn from(b: KbdBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    use acmeui_core::NodeId;
    use acmeui_layout::{LayoutEngine, WidgetLayoutContext};

    fn test_context() -> WidgetLayoutContext {
        WidgetLayoutContext {
            body_font_size: 16.0,
            body_line_height: 22.0,
            label_font_size: 14.0,
            control_height: 32.0,
            scale_factor: 1.0,
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn kbd_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = kbd("Ctrl+S").build();
        let ctx = test_context();
        let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
        let mut fonts = acmeui_text::FontSystem::new();
        let snapshot = LayoutEngine::new()
            .compute_with_text(&layout, (800.0, 600.0), &mut fonts, 1.0)
            .unwrap();
        let rect = snapshot.get(NodeId::new(1)).unwrap();
        assert!(rect.width > 0.0, "kbd width should be > 0");
        assert!(rect.height > 0.0, "kbd height should be > 0");
    }

    #[test]
    fn kbd_displays_label_text() {
        let node: WidgetNode<TestMsg> = kbd("Ctrl+S").build();
        let WidgetNode::Label(l) = &node.children()[0] else {
            panic!("expected the key's Label");
        };
        assert_eq!(l.text, "Ctrl+S");
    }

    /// ROADMAP 173: a 12 px label in a small outlined box.
    #[test]
    fn the_key_is_a_12px_label_in_an_outlined_box() {
        let node: WidgetNode<TestMsg> = kbd("Ctrl").build();
        let WidgetNode::Card(card) = &node else {
            panic!("expected Card");
        };
        assert_eq!(card.variant, crate::CardVariant::Outlined);
        assert_eq!(card.border_radius, Some(4.0));
        let WidgetNode::Label(l) = &card.children[0] else {
            panic!("expected Label");
        };
        assert_eq!((l.text.as_str(), l.font_size), ("Ctrl", Some(12.0)));
    }
}
