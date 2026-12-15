//! Fullscreen overlay component — a full-viewport overlay for displaying
//! images, videos, or maximized content with a close control.
//!
//! Composes a plain Card with content and an optional close control.
//! The host owns viewport placement, backdrop painting and dismissal state.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// Builder for a fullscreen overlay.
pub struct FullscreenBuilder<M> {
    pub id: WidgetKey,
    pub children: Vec<WidgetNode<M>>,
    pub background_opacity: f32,
    pub close_button: bool,
    pub on_close: Option<M>,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a fullscreen overlay builder.
pub fn fullscreen<M: Clone + 'static>(id: impl Into<WidgetKey>) -> FullscreenBuilder<M> {
    FullscreenBuilder {
        id: id.into(),
        children: vec![],
        background_opacity: 0.85,
        close_button: true,
        on_close: None,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> FullscreenBuilder<M> {
    /// Add content to display in the overlay.
    pub fn child(mut self, child: impl Into<WidgetNode<M>>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Set backdrop opacity metadata (0.0 = transparent, 1.0 = solid black).
    /// The host paints the backdrop; `build` does not apply this opacity.
    pub fn background_opacity(mut self, value: f32) -> Self {
        self.background_opacity = value.clamp(0.0, 1.0);
        self
    }

    /// Show/hide the close button.
    pub fn close_button(mut self, value: bool) -> Self {
        self.close_button = value;
        self
    }

    /// Set the message dispatched when the overlay is dismissed.
    pub fn on_close(mut self, msg: M) -> Self {
        self.on_close = Some(msg);
        self
    }

    /// Build the fullscreen overlay widget.
    pub fn build(self) -> WidgetNode<M> {
        let mut content = crate::column::<M>().key(self.id.clone()).gap(12.0);

        // Optional close control; preserve the passive Label without a callback.
        if self.close_button {
            let close = if let Some(message) = self.on_close {
                crate::button(format!("{}_close", self.id.as_str()), "")
                    .leading_icon(acmeui_widgets::IconName::Close)
                    .with_accessible_name("Close")
                    .on_click(message)
            } else {
                crate::foundations::icon::icon::<M>(acmeui_widgets::IconName::Close).build()
            };
            // ROADMAP 208: the spacer grows, so the close control sits at the
            // header's right end; an empty row had no width, leaving it at
            // the left.
            use crate::style::Styled;
            let header = crate::row::<M>()
                .key(format!("{}_header", self.id.as_str()))
                .items_center()
                .child(crate::row::<M>().flex_1().build())
                .child(close)
                .build();
            content = content.child(header);
        }

        // Keep body identity when the optional close header is removed.
        let mut body = crate::column::<M>()
            .key(format!("{}_body", self.id.as_str()))
            .gap(8.0);
        for child in self.children {
            body = body.child(child);
        }
        content = content.child(body.build());

        // Full-area backdrop card
        crate::card::<M>()
            .variant(crate::CardVariant::Plain)
            .border_radius(0.0)
            .padding(16.0)
            .child(content)
            .build()
    }
}

impl<M: Clone + 'static> From<FullscreenBuilder<M>> for WidgetNode<M> {
    fn from(b: FullscreenBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn fullscreen_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = fullscreen("fs")
            .child(crate::label::<TestMsg>("Content"))
            .build();
        let ctx = test_context();
        let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
        let snapshot = LayoutEngine::new()
            .compute(&layout, (800.0, 600.0))
            .unwrap();
        let rect = snapshot.get(NodeId::new(1)).unwrap();
        assert!(rect.width > 0.0);
        assert!(rect.height > 0.0);
    }

    #[test]
    fn fullscreen_with_content() {
        let node: WidgetNode<TestMsg> = fullscreen("fs")
            .child(crate::label::<TestMsg>("Image"))
            .build();
        let WidgetNode::Card(outer) = &node else {
            panic!("expected Card")
        };
        let WidgetNode::Column(col) = &outer.children[0] else {
            panic!("expected Column")
        };
        // header row + body column = 2
        assert_eq!(col.children.len(), 2);
    }

    #[test]
    fn fullscreen_no_close_button() {
        let node: WidgetNode<TestMsg> = fullscreen("fs").close_button(false).build();
        let WidgetNode::Card(outer) = &node else {
            panic!("expected Card")
        };
        let WidgetNode::Column(col) = &outer.children[0] else {
            panic!("expected Column")
        };
        // only body column (no header row)
        assert_eq!(col.children.len(), 1);
    }

    #[derive(Clone, Debug, PartialEq)]
    enum CloseMsg {
        Close,
    }

    /// ROADMAP 208: the close control sits at the header's right end.
    #[test]
    fn the_close_control_sits_at_the_right_end() {
        let node: WidgetNode<CloseMsg> = fullscreen("fs")
            .on_close(CloseMsg::Close)
            .child(crate::label::<CloseMsg>("Content"))
            .build();
        // The fullscreen fills a 400 px column, as it fills its overlay.
        let root = crate::column::<CloseMsg>()
            .width(400.0)
            .child(node.clone())
            .build();
        let layout = root.to_layout_with_context(NodeId::new(1), &test_context());
        let snapshot = LayoutEngine::new()
            .compute(&layout, (400.0, 300.0))
            .unwrap();
        let card_layout = &layout.children[0];
        let header = &card_layout.children[0].children[0];
        let card = *snapshot.get(card_layout.id).unwrap();
        let close = *snapshot.get(header.children[1].id).unwrap();
        assert_eq!(card.width, 400.0);
        // The card's 16 px padding is the only gap at the right.
        assert_eq!(close.x + close.width, card.x + card.width - 16.0);
        let WidgetNode::Card(c) = &node else {
            panic!("expected the card");
        };
        let WidgetNode::Column(content) = &c.children[0] else {
            panic!("expected the content column");
        };
        let WidgetNode::Row(row) = &content.children[0] else {
            panic!("expected the header row");
        };
        assert_eq!(row.style.align_items, Some(crate::AlignItems::Center));
    }

    #[test]
    fn fullscreen_clamps_opacity() {
        let f = fullscreen::<TestMsg>("fs").background_opacity(1.5);
        assert!((f.background_opacity - 1.0).abs() < f32::EPSILON);
        let f2 = fullscreen::<TestMsg>("fs").background_opacity(-0.5);
        assert!((f2.background_opacity - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn fullscreen_builder_defaults() {
        let f = fullscreen::<TestMsg>("fs");
        assert!(f.close_button);
        assert!((f.background_opacity - 0.85).abs() < f32::EPSILON);
        assert!(f.children.is_empty());
    }

    #[test]
    fn fullscreen_on_close_default_none() {
        let f = fullscreen::<TestMsg>("fs");
        assert!(f.on_close.is_none());
    }
}

#[cfg(test)]
#[path = "fullscreen_tests.rs"]
mod conversion_tests;
