//! Tag component — a label, with an optional close button, in a small
//! rounded box filled in its tone (ROADMAP 175).

use crate::WidgetNode;

/// Builder for a tag widget.
pub struct TagBuilder<M> {
    pub label: String,
    pub removable: bool,
    pub size: crate::ControlSize,
    pub tone: crate::Tone,
    pub color: Option<acmeui_theme::ThemeColor>,
    /// Sent when the close control is clicked (ROADMAP 215).
    pub on_remove: Option<M>,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a tag builder.
pub fn tag<M>(label: impl Into<String>) -> TagBuilder<M> {
    TagBuilder {
        label: label.into(),
        removable: false,
        size: crate::ControlSize::Md,
        tone: crate::Tone::Neutral,
        color: None,
        on_remove: None,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> TagBuilder<M> {
    /// Make the tag removable (shows a close button).
    pub fn removable(mut self) -> Self {
        self.removable = true;
        self
    }

    /// Makes the tag removable and sends `msg` when its close control is
    /// clicked (ROADMAP 215). Without it the close control sends nothing.
    pub fn on_remove(mut self, msg: M) -> Self {
        self.removable = true;
        self.on_remove = Some(msg);
        self
    }

    /// Set size to Small.
    pub fn small(mut self) -> Self {
        self.size = crate::ControlSize::Sm;
        self
    }

    /// Set size to Medium.
    pub fn medium(mut self) -> Self {
        self.size = crate::ControlSize::Md;
        self
    }

    /// Set size to Large.
    pub fn large(mut self) -> Self {
        self.size = crate::ControlSize::Lg;
        self
    }

    /// Set the tone to Primary.
    pub fn primary(mut self) -> Self {
        self.tone = crate::Tone::Primary;
        self
    }

    /// Set the tone to Success.
    pub fn success(mut self) -> Self {
        self.tone = crate::Tone::Success;
        self
    }

    /// Set the tone to Warning.
    pub fn warning(mut self) -> Self {
        self.tone = crate::Tone::Warning;
        self
    }

    /// Set the tone to Danger.
    pub fn danger(mut self) -> Self {
        self.tone = crate::Tone::Danger;
        self
    }

    /// Set the tone explicitly.
    pub fn tone(mut self, tone: crate::Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Set the tag color (overrides tone-based color).
    pub fn color(mut self, color: acmeui_theme::ThemeColor) -> Self {
        self.color = Some(color);
        self
    }

    /// Build the tag widget.
    pub fn build(self) -> WidgetNode<M> {
        let gap = match self.size {
            crate::ControlSize::Xs | crate::ControlSize::Sm => 2.0,
            crate::ControlSize::Md => 4.0,
            crate::ControlSize::Lg => 6.0,
            crate::ControlSize::Xl => 8.0,
        };
        // ROADMAP 175: the tag is a small rounded box filled in its tone
        // (the soft pair, as badge), or in `color` with a readable ink. It
        // was a row with no fill, and tone and color were never applied.
        use crate::style::Styled;
        let tokens = crate::tone_tokens(self.tone);
        let fg = tokens.soft_fg.unwrap_or(tokens.fg);
        let text = crate::label_builder::<M>(&self.label);
        let text = match self.color {
            Some(color) => text.color(acmeui_theme::Theme::light().contrasting_foreground(color)),
            None => text.text_color(fg),
        };
        let mut r = crate::row().gap(gap).items_center().child(text.build());
        if self.removable {
            let close = crate::button("tag-close", "")
                .variant(crate::ButtonVariant::Subtle)
                .size(crate::ButtonSize::XS)
                .leading_icon(acmeui_widgets::IconName::Close)
                .with_accessible_name(format!("Remove {}", self.label));
            r = r.child(match self.on_remove.clone() {
                Some(msg) => close.on_click(msg),
                None => close.into(),
            });
        }
        let card = crate::card::<M>()
            .variant(crate::CardVariant::Plain)
            .padding(gap)
            .border_radius(4.0)
            .child(r.build());
        match self.color {
            Some(color) => card.background_color(color).build(),
            None => card.bg(tokens.soft_bg.unwrap_or(tokens.bg)).build(),
        }
    }
}

impl<M: Clone + 'static> From<TagBuilder<M>> for WidgetNode<M> {
    fn from(b: TagBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_button<'a, N>(
        node: &'a WidgetNode<N>,
        key: &str,
    ) -> Option<&'a acmeui_widgets::Button<N>> {
        if let WidgetNode::Button(b) = node
            && b.key.as_str() == key
        {
            return Some(b);
        }
        node.children().iter().find_map(|c| find_button(c, key))
    }

    /// ROADMAP 215: `on_remove` makes the tag removable and its close control
    /// sends the message; `removable()` alone sends nothing.
    #[test]
    fn on_remove_makes_the_close_control_send_its_message() {
        let node: WidgetNode<String> = tag("Beta").on_remove("removed".to_string()).build();
        let close = find_button(&node, "tag-close").expect("close control");
        assert_eq!(close.activate(), Some(&"removed".to_string()));
        assert_eq!(close.accessible_name(), Some("Remove Beta"));

        let plain: WidgetNode<String> = tag("Beta").removable().build();
        let close = find_button(&plain, "tag-close").expect("close control");
        assert_eq!(close.activate(), None);

        let fixed: WidgetNode<String> = tag("Beta").build();
        assert!(find_button(&fixed, "tag-close").is_none());
    }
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
    fn tag_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = tag("rust").build();
        let ctx = test_context();
        let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
        let mut fonts = acmeui_text::FontSystem::new();
        let snapshot = LayoutEngine::new()
            .compute_with_text(&layout, (800.0, 600.0), &mut fonts, 1.0)
            .unwrap();
        let rect = snapshot.get(NodeId::new(1)).unwrap();
        assert!(rect.width > 0.0, "tag width should be > 0");
        assert!(rect.height > 0.0, "tag height should be > 0");
    }

    #[test]
    fn tag_displays_label_text() {
        let node: WidgetNode<TestMsg> = tag("rust").build();
        let WidgetNode::Row(r) = &node.children()[0] else {
            panic!("expected Row variant");
        };
        assert_eq!(r.children.len(), 1);
        let WidgetNode::Label(l) = &r.children[0] else {
            panic!("expected Label child");
        };
        assert_eq!(l.text, "rust");
    }

    #[test]
    fn tag_removable_has_close_button() {
        let node: WidgetNode<TestMsg> = tag("rust").removable().build();
        let WidgetNode::Row(r) = &node.children()[0] else {
            panic!("expected Row variant");
        };
        assert_eq!(r.children.len(), 2);
        let WidgetNode::Button(_) = &r.children[1] else {
            panic!("expected Button as second child");
        };
    }

    /// ROADMAP 175: the box fills with the tone's soft pair (as badge), the
    /// neutral tone with Secondary.
    #[test]
    fn the_tag_fills_in_its_tone() {
        use crate::style::ColorToken as T;
        let cases = [
            (tag::<TestMsg>("a"), T::Secondary, T::SecondaryForeground),
            (tag("a").success(), T::SuccessSoft, T::SuccessSoftForeground),
            (tag("a").danger(), T::DangerSoft, T::DangerSoftForeground),
            (tag("a").primary(), T::Accent, T::AccentForeground),
        ];
        for (builder, bg, fg) in cases {
            let node = builder.build();
            let WidgetNode::Card(card) = &node else {
                panic!("expected Card");
            };
            assert_eq!(card.variant, crate::CardVariant::Plain);
            assert_eq!(card.border_radius, Some(4.0));
            assert_eq!(card.style.background, Some(bg));
            let WidgetNode::Label(l) = &card.children[0].children()[0] else {
                panic!("expected the label");
            };
            assert_eq!(l.style.text_color, Some(fg));
        }
    }

    /// ROADMAP 175: a custom colour fills the box, with a readable ink.
    #[test]
    fn a_custom_color_fills_the_tag_with_a_readable_ink() {
        let fill = acmeui_theme::ThemeColor::rgb(26, 51, 128);
        let node: WidgetNode<TestMsg> = tag("a").color(fill).build();
        let WidgetNode::Card(card) = &node else {
            panic!("expected Card");
        };
        assert_eq!(card.background_color, Some(fill));
        assert_eq!(card.style.background, None);
        let WidgetNode::Label(l) = &card.children[0].children()[0] else {
            panic!("expected the label");
        };
        let ink = l.color.expect("a fixed ink");
        assert!(acmeui_theme::contrast_ratio(ink, fill) >= 4.5);
    }

    /// ROADMAP 175: padding follows the size, like the gap.
    #[test]
    fn the_tag_padding_follows_its_size() {
        for (builder, pad) in [
            (tag::<TestMsg>("a").small(), 2.0),
            (tag("a"), 4.0),
            (tag("a").large(), 6.0),
        ] {
            let WidgetNode::Card(card) = builder.build() else {
                panic!("expected Card");
            };
            assert_eq!(card.padding, acmeui_layout::Edges::all(pad));
        }
    }
}
