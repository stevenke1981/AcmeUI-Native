//! Badge component — a compact pill-shaped label with tone-based coloring.
//!
//! V2 design: uses `crate::Tone` for semantic color, `crate::ControlSize` for sizing,
//! supports soft (default) and solid (`outlined()`) visual variants.

use crate::WidgetNode;

/// Builder for a badge widget.
pub struct BadgeBuilder<M> {
    pub label: String,
    pub tone: crate::Tone,
    pub size: crate::ControlSize,
    pub outlined: bool,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a badge builder. Defaults to Neutral tone, XS size, soft variant.
pub fn badge<M>(label: impl Into<String>) -> BadgeBuilder<M> {
    BadgeBuilder {
        label: label.into(),
        tone: crate::Tone::Neutral,
        size: crate::ControlSize::Xs,
        outlined: false,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> BadgeBuilder<M> {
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

    /// Set size to XS (default badge size).
    pub fn xs(mut self) -> Self {
        self.size = crate::ControlSize::Xs;
        self
    }

    /// Set size to Small (ControlSize::Sm).
    pub fn small(mut self) -> Self {
        self.size = crate::ControlSize::Sm;
        self
    }

    /// Set size to Medium (ControlSize::Md).
    pub fn medium(mut self) -> Self {
        self.size = crate::ControlSize::Md;
        self
    }

    /// Set size to Large (ControlSize::Lg).
    pub fn large(mut self) -> Self {
        self.size = crate::ControlSize::Lg;
        self
    }

    /// Switch to the solid (filled) visual variant.
    /// By default badges use the soft variant.
    pub fn outlined(mut self) -> Self {
        self.outlined = true;
        self
    }

    /// Build the badge widget.
    ///
    /// Produces a `Card` container with:
    /// - Background color from the resolved tone (soft or solid)
    /// - Label with the tone's foreground color and caption font size
    /// - Pill-shaped border radius
    /// - Padding proportional to the badge size
    ///
    /// ROADMAP 129: the colours are theme tokens resolved at paint time, so
    /// the badge follows the current theme; sizes come from the default theme.
    pub fn build(self) -> WidgetNode<M> {
        self.build_inner(&acmeui_theme::Theme::light(), false)
    }

    /// Build with `theme`'s palette fixed into the badge, and its caption
    /// size and pill radius. Rebuild on theme changes; [`build()`](Self::build)
    /// follows the current theme without a rebuild.
    pub fn build_with_theme(self, theme: &acmeui_theme::Theme) -> WidgetNode<M> {
        self.build_inner(theme, true)
    }

    fn build_inner(self, theme: &acmeui_theme::Theme, fixed: bool) -> WidgetNode<M> {
        use crate::style::Styled;
        let padding = match self.size {
            crate::ControlSize::Xs => 2.0,
            crate::ControlSize::Sm => 3.0,
            crate::ControlSize::Md => 4.0,
            crate::ControlSize::Lg => 6.0,
            crate::ControlSize::Xl => 8.0,
        };

        // Solid (outlined) uses the solid pair; soft uses the soft pair,
        // falling back to solid.
        let tokens = crate::tone_tokens(self.tone);
        let (bg, fg) = if self.outlined {
            (tokens.bg, tokens.fg)
        } else {
            (
                tokens.soft_bg.unwrap_or(tokens.bg),
                tokens.soft_fg.unwrap_or(tokens.fg),
            )
        };

        // Pill shape
        let radius = theme.radii.full;

        let text = crate::label_builder(&self.label).font_size(theme.typography.caption);
        let card = crate::card()
            .padding(padding)
            .gap(0.0)
            .variant(crate::CardVariant::Plain)
            .border_radius(radius);
        if fixed {
            card.child(text.color(fg.resolve(theme)).build())
                .background_color(bg.resolve(theme))
                .build()
        } else {
            card.child(text.text_color(fg).build()).bg(bg).build()
        }
    }
}

impl<M: Clone + 'static> From<BadgeBuilder<M>> for WidgetNode<M> {
    fn from(b: BadgeBuilder<M>) -> Self {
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
    fn soft_badge_uses_the_active_fill_and_readable_ink() {
        use acmeui_theme::{ThemeMode, packs};
        for &pack in packs::available_themes() {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let theme = packs::theme_by_name(pack, mode).unwrap();
                let c = theme.colors;
                for (tone, fill) in [
                    (Tone::Success, c.success_soft),
                    (Tone::Warning, c.warning_soft),
                    (Tone::Danger, c.danger_soft),
                    (Tone::Info, c.info_soft),
                ] {
                    let WidgetNode::Card(card) = badge::<TestMsg>("Status")
                        .tone(tone)
                        .build_with_theme(&theme)
                    else {
                        panic!("expected a badge card")
                    };
                    let [WidgetNode::Label(label)] = card.children.as_slice() else {
                        panic!("expected one status label")
                    };
                    assert_eq!(card.background_color, Some(fill));
                    assert!(
                        theme.contrast(label.color.unwrap(), fill) >= 4.5,
                        "{pack}/{mode:?}/{tone:?}"
                    );
                }
            }
        }
    }

    /// A badge's (fill, ink) as painted in `theme`: the token if set, else
    /// the fixed colour.
    fn painted(
        node: &WidgetNode<TestMsg>,
        theme: &acmeui_theme::Theme,
    ) -> (ThemeColor, ThemeColor) {
        let WidgetNode::Card(card) = node else {
            panic!("expected Card variant");
        };
        let WidgetNode::Label(label) = &card.children[0] else {
            panic!("expected Label child");
        };
        let fill = card
            .style
            .background
            .map(|token| token.resolve(theme))
            .or(card.background_color)
            .expect("a fill");
        (fill, label.text_color_in(theme))
    }

    /// ROADMAP 129: the default build carries tokens, so it paints what
    /// `build_with_theme` fixes, in every pack and mode, without a rebuild.
    #[test]
    fn the_default_build_follows_the_current_theme() {
        use acmeui_theme::{ThemeMode, packs};
        let tones = [
            Tone::Neutral,
            Tone::Primary,
            Tone::Success,
            Tone::Warning,
            Tone::Danger,
            Tone::Info,
        ];
        for &pack in packs::available_themes() {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let theme = packs::theme_by_name(pack, mode).unwrap();
                for tone in tones {
                    for outlined in [false, true] {
                        let make = || {
                            let b = badge::<TestMsg>("Status").tone(tone);
                            if outlined { b.outlined() } else { b }
                        };
                        let default = make().build();
                        let WidgetNode::Card(card) = &default else {
                            panic!("expected Card variant");
                        };
                        assert!(card.background_color.is_none(), "no fixed fill");
                        assert_eq!(
                            painted(&default, &theme),
                            painted(&make().build_with_theme(&theme), &theme),
                            "{pack}/{mode:?}/{tone:?}/outlined={outlined}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn badge_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = badge("New").primary().build();
        let ctx = test_context();
        let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
        let snapshot = LayoutEngine::new()
            .compute(&layout, (800.0, 600.0))
            .unwrap();
        let rect = snapshot.get(NodeId::new(1)).unwrap();
        assert!(rect.width > 0.0, "badge width should be > 0");
        assert!(rect.height > 0.0, "badge height should be > 0");
    }

    #[test]
    fn badge_displays_label_text() {
        let node: WidgetNode<TestMsg> = badge("New").primary().build();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card variant");
        };
        assert_eq!(c.children.len(), 1);
        let WidgetNode::Label(l) = &c.children[0] else {
            panic!("expected Label child");
        };
        assert_eq!(l.text, "New");
    }

    #[test]
    fn badge_soft_uses_plain_variant() {
        let node: WidgetNode<TestMsg> = badge("Beta").build();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card variant");
        };
        // Soft (default) → Plain variant
        assert_eq!(c.variant, CardVariant::Plain);
    }

    #[test]
    fn badge_sets_background_and_label_color() {
        let node: WidgetNode<TestMsg> = badge("3").danger().build();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card variant");
        };
        assert_eq!(
            c.style.background,
            Some(crate::style::ColorToken::DangerSoft)
        );
        assert!(c.border_radius.is_some(), "border_radius should be set");
        let WidgetNode::Label(l) = &c.children[0] else {
            panic!("expected Label child");
        };
        assert_eq!(
            l.style.text_color,
            Some(crate::style::ColorToken::DangerSoftForeground)
        );
        assert_eq!(
            l.font_size,
            Some(12.0),
            "badge label should use caption size"
        );
    }

    #[test]
    fn badge_solid_resolves_tone_colors() {
        let node: WidgetNode<TestMsg> = badge("99+").success().outlined().build();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card variant");
        };
        assert_eq!(c.style.background, Some(crate::style::ColorToken::Success));
        let WidgetNode::Label(l) = &c.children[0] else {
            panic!("expected Label child");
        };
        assert_eq!(
            l.style.text_color,
            Some(crate::style::ColorToken::SuccessForeground)
        );
    }

    #[test]
    fn badge_tone_methods_compile() {
        let _ = badge::<TestMsg>("x").primary().build();
        let _ = badge::<TestMsg>("x").success().build();
        let _ = badge::<TestMsg>("x").warning().build();
        let _ = badge::<TestMsg>("x").danger().build();
        let _ = badge::<TestMsg>("x").tone(Tone::Info).build();
    }

    #[test]
    fn badge_from_conversion() {
        let node: WidgetNode<TestMsg> = badge("converted").into();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card variant");
        };
        assert!(c.style.background.is_some(), "a theme fill token");
    }
}
