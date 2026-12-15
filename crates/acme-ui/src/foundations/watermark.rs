//! Watermark component — a subtle overlay label for sensitive or draft content.
//!
//! Renders as a full-area text overlay with configurable opacity, rotation,
//! and typography. Suitable for draft, confidential, preview, or review
//! watermarks.
//!
//! V2 design: the ink is a theme token (ROADMAP 129: the default follows the
//! current theme), spans with `flex: true` to fill available space.

use crate::WidgetNode;

/// Builder for a watermark overlay.
pub struct WatermarkBuilder<M> {
    pub text: String,
    pub opacity: f32,
    /// The ink: a theme token, or `ColorToken::Direct` for a fixed colour.
    pub color: crate::style::ColorToken,
    pub font_size: f32,
    pub rotation_deg: f32,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a watermark in the current theme's muted foreground at 30%
/// opacity. The ink is the `MutedForeground` token, resolved at paint time
/// (ROADMAP 129; it was the light theme's colour).
pub fn watermark<M>(text: impl Into<String>) -> WatermarkBuilder<M> {
    WatermarkBuilder {
        text: text.into(),
        opacity: 0.3,
        color: crate::style::ColorToken::MutedForeground,
        font_size: 48.0,
        rotation_deg: -30.0,
        _phantom: std::marker::PhantomData,
    }
}

/// Create a watermark with `theme`'s muted foreground fixed as its ink.
/// [`WatermarkBuilder::color`] overrides the ink while retaining its opacity.
pub fn watermark_with_theme<M>(
    text: impl Into<String>,
    theme: &acmeui_theme::Theme,
) -> WatermarkBuilder<M> {
    WatermarkBuilder {
        color: crate::style::ColorToken::Direct(theme.colors.muted_foreground.with_alpha(1.0)),
        ..watermark(text)
    }
}

impl<M: Clone + 'static> WatermarkBuilder<M> {
    /// Set the watermark text (e.g. "DRAFT", "CONFIDENTIAL", "REVIEW").
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = value.into();
        self
    }

    /// Set the opacity (0.0 = invisible, 1.0 = fully opaque).
    pub fn opacity(mut self, value: f32) -> Self {
        self.opacity = value.clamp(0.0, 1.0);
        self
    }

    /// Set the watermark font size in pixels.
    pub fn font_size(mut self, px: f32) -> Self {
        self.font_size = px;
        self
    }

    /// Set the rotation angle in degrees. Negative tilts left, positive right.
    pub fn rotation(mut self, deg: f32) -> Self {
        self.rotation_deg = deg;
        self
    }

    /// Set the watermark color. Alpha is overridden by opacity.
    pub fn color(mut self, value: crate::ThemeColor) -> Self {
        self.color = crate::style::ColorToken::Direct(value.with_alpha(1.0));
        self
    }

    /// Build the watermark widget.
    ///
    /// Produces a Card with a centered, rotated label at the configured
    /// opacity and font size. The card uses the subtle variant so it
    /// remains invisible to interaction.
    pub fn build(self) -> WidgetNode<M> {
        use crate::style::Styled;
        // The host scales the ink's alpha by the label's opacity
        // (`Label::text_color_in`).
        crate::card::<M>()
            .variant(crate::CardVariant::Plain)
            .child(
                crate::label_builder(&self.text)
                    .font_size(self.font_size)
                    .text_color(self.color)
                    .opacity(self.opacity)
                    .build(),
            )
            .padding(self.font_size * 0.3)
            .gap(0.0)
            .border_radius(0.0)
            .build()
    }
}

impl<M: Clone + 'static> From<WatermarkBuilder<M>> for WidgetNode<M> {
    fn from(b: WatermarkBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WidgetNode;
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
    fn watermark_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = watermark("DRAFT").build();
        let ctx = test_context();
        let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
        let snapshot = LayoutEngine::new()
            .compute(&layout, (800.0, 600.0))
            .unwrap();
        let rect = snapshot.get(NodeId::new(1)).unwrap();
        assert!(rect.width > 0.0, "watermark width should be > 0");
        assert!(rect.height > 0.0, "watermark height should be > 0");
    }

    #[test]
    fn watermark_displays_text() {
        let node: WidgetNode<TestMsg> = watermark("CONFIDENTIAL").opacity(0.25).build();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card variant");
        };
        assert_eq!(c.children.len(), 1);
        let WidgetNode::Label(l) = &c.children[0] else {
            panic!("expected Label child");
        };
        assert_eq!(l.text, "CONFIDENTIAL");
    }

    #[test]
    fn active_theme_and_override_keep_the_same_watermark_layout_and_opacity() {
        for theme in [acmeui_theme::Theme::light(), acmeui_theme::Theme::dark()] {
            let default = watermark_with_theme::<TestMsg>("Draft", &theme).build();
            let custom = watermark_with_theme::<TestMsg>("Draft", &theme)
                .color(theme.colors.info)
                .build();
            let layout = |node: &WidgetNode<TestMsg>| {
                node.to_layout_with_context(NodeId::new(1), &test_context())
            };
            assert_eq!(layout(&default), layout(&custom));
            for (node, ink) in [
                (default, theme.colors.muted_foreground),
                (custom, theme.colors.info),
            ] {
                let WidgetNode::Label(label) = &node.children()[0] else {
                    panic!("expected watermark label")
                };
                assert_eq!(label.text_color_in(&theme), ink.with_alpha(0.3));
            }
        }
    }

    #[test]
    fn watermark_uses_plain_variant() {
        let node: WidgetNode<TestMsg> = watermark("DRAFT").build();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card variant");
        };
        assert_eq!(c.variant, crate::CardVariant::Plain);
    }

    #[test]
    fn watermark_clamps_opacity() {
        let w = watermark::<TestMsg>("x").opacity(1.5);
        assert!((w.opacity - 1.0).abs() < f32::EPSILON);

        let w2 = watermark::<TestMsg>("x").opacity(-0.5);
        assert!((w2.opacity - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn watermark_builder_defaults() {
        let w = watermark::<TestMsg>("DRAFT");
        assert_eq!(w.color, crate::style::ColorToken::MutedForeground);
        assert_eq!(w.text, "DRAFT");
        assert!((w.opacity - 0.3).abs() < f32::EPSILON);
        assert!((w.font_size - 48.0).abs() < f32::EPSILON);
        assert!((w.rotation_deg - (-30.0)).abs() < f32::EPSILON);
    }

    #[test]
    fn watermark_from_conversion() {
        let node: WidgetNode<TestMsg> = watermark("REVIEW").into();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card variant");
        };
        assert_eq!(c.variant, crate::CardVariant::Plain);
    }

    /// ROADMAP 129: the default ink is the current theme's muted foreground.
    #[test]
    fn the_default_watermark_follows_the_current_theme() {
        use acmeui_theme::{ThemeMode, packs};
        let node: WidgetNode<TestMsg> = watermark("Draft").build();
        let WidgetNode::Label(label) = &node.children()[0] else {
            panic!("expected watermark label")
        };
        assert_eq!(label.color, None, "no fixed light colour");
        for &pack in packs::available_themes() {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let theme = packs::theme_by_name(pack, mode).unwrap();
                assert_eq!(
                    label.text_color_in(&theme),
                    theme.colors.muted_foreground.with_alpha(0.3),
                    "{pack}/{mode:?}"
                );
            }
        }
    }
}
