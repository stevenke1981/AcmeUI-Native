//! Lightbox component — a full-screen overlay for viewing images/media.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

/// Builder for a Lightbox (full-screen media overlay).
pub struct LightboxBuilder<M> {
    pub id: WidgetKey,
    pub open: bool,
    pub label: String,
    pub caption: Option<String>,
    pub on_close: Option<M>,
}

/// Create a new Lightbox builder.
pub fn lightbox<M: Clone + 'static>(
    id: impl Into<WidgetKey>,
    label: impl Into<String>,
) -> LightboxBuilder<M> {
    LightboxBuilder {
        id: id.into(),
        open: false,
        label: label.into(),
        caption: None,
        on_close: None,
    }
}

impl<M: Clone + 'static> LightboxBuilder<M> {
    /// Open or close the lightbox.
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }

    /// Set a caption displayed below the media area.
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// Set the message dispatched when the close button is clicked.
    pub fn on_close(mut self, msg: M) -> Self {
        self.on_close = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<LightboxBuilder<M>> for WidgetNode<M> {
    fn from(b: LightboxBuilder<M>) -> Self {
        if !b.open {
            // Closed state: minimal indicator. ROADMAP 155: the Image icon in
            // the muted token, not a "📷" label.
            let indicator = acmeui_widgets::canvas::<M>()
                .size(16.0, 16.0)
                .paint(|painter, rect, theme| {
                    let ink = crate::style::ColorToken::MutedForeground.resolve(theme);
                    acmeui_widgets::paint_icon(
                        painter,
                        acmeui_widgets::IconName::Image,
                        rect,
                        acmeui_widgets::painter_bridge::theme_color(ink),
                    );
                })
                .decorative()
                .build();
            return crate::card::<M>()
                .key(b.id)
                .variant(CardVariant::Muted)
                .child(indicator)
                .padding(4.0)
                .build();
        }

        // Close button
        let close_key = format!("{}_close", b.id.as_str());
        let close_btn: WidgetNode<M> = if let Some(msg) = b.on_close {
            crate::button(close_key.as_str(), "")
                .leading_icon(acmeui_widgets::IconName::Close)
                .with_accessible_name("Close")
                .variant(ButtonVariant::Ghost)
                .on_click(msg)
        } else {
            crate::button(close_key.as_str(), "")
                .leading_icon(acmeui_widgets::IconName::Close)
                .with_accessible_name("Close")
                .variant(ButtonVariant::Ghost)
                .into()
        };

        // Top bar with close button right-aligned. ROADMAP 230: the empty
        // spacer takes the free room, so the button does sit at the right;
        // it sat at the left, after a zero-width spacer.
        use crate::style::Styled;
        let top_bar = crate::row::<M>()
            .items_center()
            .child(crate::label_builder::<M>("").flex_1().build())
            .child(close_btn)
            .build();

        // Media area
        let media_card = crate::card::<M>()
            .variant(CardVariant::Muted)
            .child(crate::label::<M>(b.label))
            .padding(24.0)
            .build();

        // Build content column
        // A column, keyed by the lightbox: a stack laid out at zero height,
        // so later content drew over the open lightbox.
        let mut col = crate::column::<M>()
            .key(b.id)
            .gap(8.0)
            .child(top_bar)
            .child(media_card);

        if let Some(caption) = b.caption {
            col = col.child(crate::label::<M>(caption));
        }

        // Wrap in a Stack for overlay effect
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

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn lightbox_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = lightbox("lb", "Photo")
            .open(true)
            .caption("A beautiful view")
            .into();
        // ROADMAP 120: the open lightbox lays out at the height of its bar,
        // media card and caption. As a stack it laid out at zero height.
        let ctx = acmeui_layout::WidgetLayoutContext {
            body_font_size: 16.0,
            body_line_height: 22.0,
            label_font_size: 14.0,
            control_height: 32.0,
            scale_factor: 1.0,
        };
        let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
        assert_eq!(layout.children.len(), 3, "bar, media card, caption");
        let mut fonts = acmeui_text::FontSystem::new();
        let snapshot = acmeui_layout::LayoutEngine::new()
            .compute_with_text(&layout, (400.0, 600.0), &mut fonts, 1.0)
            .unwrap();
        let root = snapshot.get(layout.id).unwrap();
        let parts: f32 = layout
            .children
            .iter()
            .map(|child| snapshot.get(child.id).unwrap().height)
            .sum();
        assert!(root.height >= parts && parts > 60.0, "{root:?} vs {parts}");
    }

    /// ROADMAP 120: the close button key carries the lightbox id.
    #[test]
    fn the_close_key_carries_the_id() {
        let node: WidgetNode<TestMsg> = lightbox("lb", "Photo").open(true).into();
        let bar = &node.children()[0];
        assert_eq!(
            bar.children()[1].key().map(|k| k.as_str()),
            Some("lb_close")
        );
    }

    /// ROADMAP 230: in a 400 px lightbox the close button ends at the bar's
    /// right edge.
    #[test]
    fn the_close_button_sits_at_the_right() {
        let node: WidgetNode<TestMsg> = lightbox("lb", "Photo").open(true).into();
        let ctx = acmeui_layout::WidgetLayoutContext {
            body_font_size: 16.0,
            body_line_height: 22.0,
            label_font_size: 14.0,
            control_height: 32.0,
            scale_factor: 1.0,
        };
        let root: WidgetNode<TestMsg> = crate::column::<TestMsg>().width(400.0).child(node).build();
        let layout = root.to_layout_with_context(NodeId::new(1), &ctx);
        let mut fonts = acmeui_text::FontSystem::new();
        let snapshot = acmeui_layout::LayoutEngine::new()
            .compute_with_text(&layout, (400.0, 600.0), &mut fonts, 1.0)
            .unwrap();
        let bar = &layout.children[0].children[0];
        let close = snapshot.get(bar.children[1].id).unwrap();
        assert!((close.x + close.width - 400.0).abs() < 1.0, "{close:?}");
        let WidgetNode::Row(row) = &root.children()[0].children()[0] else {
            panic!("expected the bar row");
        };
        assert_eq!(row.style.align_items, Some(crate::AlignItems::Center));
    }

    #[test]
    fn lightbox_builder_defaults() {
        let lb = lightbox::<TestMsg>("lb", "Photo");
        assert!(!lb.open);
        assert!(lb.caption.is_none());
        assert!(lb.on_close.is_none());
        assert_eq!(lb.label, "Photo");
    }

    #[test]
    fn lightbox_closed_shows_minimal() {
        let node: WidgetNode<TestMsg> = lightbox("lb", "Photo").open(false).into();
        // Closed: Card with Muted variant
        assert!(matches!(node, WidgetNode::Card(_)));
    }

    /// ROADMAP 155: closed, the indicator is a decorative canvas that paints
    /// exactly the Image icon in the muted token, in light and dark.
    #[test]
    fn the_closed_indicator_draws_the_muted_image_icon() {
        let node: WidgetNode<()> = lightbox::<()>("lb", "View").into();
        let WidgetNode::Card(card) = &node else {
            panic!("expected the closed card");
        };
        let WidgetNode::Canvas(canvas) = &card.children[0] else {
            panic!("expected the indicator canvas");
        };
        assert!(canvas.decorative);
        let rect = acmeui_core::Rect::new(0.0, 0.0, 16.0, 16.0);
        for theme in [acmeui_theme::Theme::light(), acmeui_theme::Theme::dark()] {
            let mut drawn = acmeui_core::Painter::new();
            canvas.paint_into(&mut drawn, rect, &theme);
            let mut expected = acmeui_core::Painter::new();
            acmeui_widgets::paint_icon(
                &mut expected,
                acmeui_widgets::IconName::Image,
                rect,
                acmeui_widgets::painter_bridge::theme_color(theme.colors.muted_foreground),
            );
            let (drawn, expected) = (drawn.finish(), expected.finish());
            assert!(!expected.commands().is_empty());
            assert_eq!(drawn.commands(), expected.commands());
        }
    }
}
