//! StatusTray component — a compact system tray for status indicators.
//!
//! Renders as a Row of small badge-like indicators. Each indicator
//! shows a vector icon or an icon character, and a label, with a
//! configurable tone color.
//! Suitable for battery, network, notification, clock, and VPN status.

use crate::style::{ColorToken, Styled};
use crate::{Tone, WidgetNode};
use acmeui_core::WidgetKey;

/// A single status indicator descriptor.
#[derive(Clone, Debug)]
pub struct StatusIndicator {
    /// Icon or symbol character (e.g. "🔋", "📶", "🔒"), drawn as text
    /// before the label. Ignored when [`StatusIndicator::vector_icon`] is
    /// set; an empty string draws no prefix.
    pub icon: String,
    /// A vector icon drawn in the chip's ink before the label (ROADMAP 154),
    /// instead of `icon`. Text symbols depend on the font: the golden font
    /// lacks "●", "↻" and "✕", for one.
    pub vector_icon: Option<acmeui_widgets::IconName>,
    /// Short label (e.g. "85%", "WiFi", "Connected").
    pub label: String,
    /// Semantic tone for coloring.
    pub tone: Tone,
    /// Optional tooltip (key for click handling).
    pub key: Option<WidgetKey>,
}

impl StatusIndicator {
    /// Create a new status indicator.
    pub fn new(icon: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            label: label.into(),
            vector_icon: None,
            tone: Tone::Neutral,
            key: None,
        }
    }

    /// Set the indicator tone.
    pub fn tone(mut self, value: Tone) -> Self {
        self.tone = value;
        self
    }

    /// Draw `name` as a decorative vector icon in the chip's ink instead of
    /// the `icon` text; the chip then reads as its label alone.
    pub fn vector_icon(mut self, name: acmeui_widgets::IconName) -> Self {
        self.vector_icon = Some(name);
        self
    }

    /// Set a click key for handling interaction.
    pub fn key(mut self, value: impl Into<WidgetKey>) -> Self {
        self.key = Some(value.into());
        self
    }
}

/// Builder for a StatusTray component.
pub struct StatusTrayBuilder<M> {
    pub id: WidgetKey,
    pub indicators: Vec<StatusIndicator>,
    pub size: crate::ControlSize,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a new StatusTray builder.
pub fn status_tray<M: Clone + 'static>(id: impl Into<WidgetKey>) -> StatusTrayBuilder<M> {
    StatusTrayBuilder {
        id: id.into(),
        indicators: vec![],
        size: crate::ControlSize::Xs,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> StatusTrayBuilder<M> {
    /// Add a status indicator.
    pub fn indicator(mut self, item: StatusIndicator) -> Self {
        self.indicators.push(item);
        self
    }

    /// Set the tray item size.
    pub fn size(mut self, value: crate::ControlSize) -> Self {
        self.size = value;
        self
    }
}

/// The fill and text tokens for a tone (ROADMAP 128). Tokens resolve at
/// paint time, so the tray follows the current theme; a status text token
/// is the theme's own foreground, or else the computed contrast colour.
fn tone_tokens(tone: Tone) -> (ColorToken, ColorToken) {
    let tokens = crate::tone_tokens(tone);
    (tokens.bg, tokens.fg)
}

/// The text size and padding of a tray size (ROADMAP 180): Md keeps the
/// caption text in 3 px of padding.
fn tray_metrics(size: crate::ControlSize, caption: f32) -> (f32, f32) {
    match size {
        crate::ControlSize::Xs => (caption - 2.0, 2.0),
        crate::ControlSize::Sm => (caption - 1.0, 2.0),
        crate::ControlSize::Md => (caption, 3.0),
        crate::ControlSize::Lg => (caption + 2.0, 4.0),
        crate::ControlSize::Xl => (caption + 4.0, 5.0),
    }
}

impl<M: Clone + 'static> From<StatusTrayBuilder<M>> for WidgetNode<M> {
    fn from(b: StatusTrayBuilder<M>) -> Self {
        // Sizes only: the colours are theme tokens.
        let theme = acmeui_theme::Theme::light();
        // ROADMAP 180: `size` sets the text and padding; it was never
        // applied.
        let (text_size, padding) = tray_metrics(b.size, theme.typography.caption);
        let mut row = crate::row::<M>().key(b.id).gap(4.0);

        for indicator in &b.indicators {
            let (fill, ink) = tone_tokens(indicator.tone);
            let label_text = if indicator.vector_icon.is_some() || indicator.icon.is_empty() {
                indicator.label.clone()
            } else {
                format!("{} {}", indicator.icon, indicator.label)
            };
            let text = crate::label_builder(&label_text)
                .font_size(text_size)
                .text_color(ink)
                .build();
            // ROADMAP 154: a vector icon sits before the label in the same
            // ink token, so it follows the theme like the text.
            let text = match indicator.vector_icon {
                Some(name) => {
                    use crate::style::Styled;
                    crate::row::<M>()
                        .items_center()
                        .gap(4.0)
                        .child(crate::foundations::icon::token_icon::<M>(
                            name, text_size, ink,
                        ))
                        .child(text)
                        .build()
                }
                None => text,
            };
            let mut chip = crate::card::<M>();
            if let Some(ref key) = indicator.key {
                chip = chip.key(key.as_str());
            }
            let indicator_widget = chip
                .child(text)
                .padding(padding)
                .variant(if indicator.key.is_some() {
                    // Clickable indicator
                    crate::CardVariant::Interactive
                } else {
                    crate::CardVariant::Plain
                })
                .bg(fill)
                .border_radius(theme.radii.full)
                .build();

            row = row.child(indicator_widget);
        }

        row.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::NodeId;

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn status_tray_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = status_tray::<TestMsg>("tray")
            .indicator(StatusIndicator::new("🔋", "85%").tone(Tone::Success))
            .indicator(StatusIndicator::new("📶", "WiFi").tone(Tone::Primary))
            .into();
        let layout = node.to_layout(NodeId::new(1));
        // Row: [indicator1, indicator2] = 2 children
        assert_eq!(layout.children.len(), 2);
    }

    #[test]
    fn status_tray_empty() {
        let node: WidgetNode<TestMsg> = status_tray::<TestMsg>("empty").into();
        let layout = node.to_layout(NodeId::new(1));
        assert!(layout.children.is_empty());
    }

    #[test]
    fn status_tray_single_indicator() {
        let node: WidgetNode<TestMsg> = status_tray::<TestMsg>("tray")
            .indicator(StatusIndicator::new("🔒", "Secured").tone(Tone::Warning))
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.children.len(), 1);
    }

    #[test]
    fn status_tray_builder_defaults() {
        let t = status_tray::<TestMsg>("tray");
        assert!(t.indicators.is_empty());
        assert_eq!(t.size, crate::ControlSize::Xs);
    }

    #[test]
    fn status_indicator_defaults() {
        let ind = StatusIndicator::new("⚡", "AC");
        assert_eq!(ind.icon, "⚡");
        assert_eq!(ind.label, "AC");
        assert_eq!(ind.tone, Tone::Neutral);
        assert!(ind.key.is_none());
    }

    #[test]
    fn status_indicator_with_key() {
        let ind = StatusIndicator::new("🔔", "3")
            .tone(Tone::Danger)
            .key("notif");
        assert_eq!(ind.key.unwrap().as_str(), "notif");
    }

    fn chips(tray: WidgetNode<()>) -> Vec<(Option<ColorToken>, Option<ColorToken>, bool)> {
        tray.children()
            .iter()
            .map(|chip| {
                let WidgetNode::Card(card) = chip else {
                    panic!("expected a chip card");
                };
                let WidgetNode::Label(text) = &card.children[0] else {
                    panic!("expected the chip label");
                };
                (
                    card.style.background,
                    text.style.text_color,
                    card.background_color.is_none() && text.color.is_none(),
                )
            })
            .collect()
    }

    fn tray() -> WidgetNode<()> {
        status_tray::<()>("tray")
            .indicator(StatusIndicator::new("●", "Online").tone(Tone::Success))
            .indicator(
                StatusIndicator::new("!", "Sync")
                    .tone(Tone::Warning)
                    .key("sync"),
            )
            .indicator(StatusIndicator::new("i", "Idle"))
            .into()
    }

    #[test]
    fn chips_use_theme_tokens_instead_of_fixed_light_colours() {
        assert_eq!(
            chips(tray()),
            [
                (
                    Some(ColorToken::Success),
                    Some(ColorToken::SuccessForeground),
                    true
                ),
                (
                    Some(ColorToken::Warning),
                    Some(ColorToken::WarningForeground),
                    true
                ),
                (
                    Some(ColorToken::Secondary),
                    Some(ColorToken::SecondaryForeground),
                    true
                ),
            ]
        );
    }

    #[test]
    fn status_text_is_readable_in_every_pack_and_mode() {
        use acmeui_theme::{ThemeMode, packs};
        for &pack in packs::available_themes() {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let theme = packs::theme_by_name(pack, mode).unwrap();
                for tone in [Tone::Success, Tone::Warning, Tone::Danger, Tone::Info] {
                    let (fill, ink) = super::tone_tokens(tone);
                    let (fill, ink) = (fill.resolve(&theme), ink.resolve(&theme));
                    assert!(
                        theme.contrast(ink, fill) >= 4.5,
                        "{pack}/{mode:?}/{tone:?}: {}",
                        theme.contrast(ink, fill)
                    );
                    assert_eq!(ink, crate::resolve_tone(&theme, tone, true).fg);
                }
            }
        }
    }

    #[test]
    fn a_themes_own_status_foreground_wins_over_the_computed_one() {
        let mut theme = acmeui_theme::Theme::dark();
        let own = acmeui_theme::ThemeColor::rgb(255, 255, 0);
        theme.colors.danger_foreground = Some(own);
        assert_eq!(ColorToken::DangerForeground.resolve(&theme), own);
        assert_eq!(crate::resolve_tone(&theme, Tone::Danger, true).fg, own);
        assert_ne!(
            ColorToken::DangerForeground.resolve(&acmeui_theme::Theme::dark()),
            own,
            "without it, the computed contrast colour"
        );
    }

    /// ROADMAP 154: a vector icon is a decorative canvas in the chip's ink
    /// token before the label, the chip reads as its label alone, and an
    /// empty text icon adds no leading space.
    #[test]
    fn a_vector_icon_draws_in_the_chips_ink_before_the_label() {
        use acmeui_widgets::IconName::Success;
        let node: WidgetNode<()> = status_tray::<()>("tray")
            .indicator(
                StatusIndicator::new("●", "Online")
                    .tone(Tone::Success)
                    .vector_icon(Success),
            )
            .indicator(StatusIndicator::new("", "Idle"))
            .into();
        let WidgetNode::Card(chip) = &node.children()[0] else {
            panic!("expected a chip card");
        };
        let WidgetNode::Row(content) = &chip.children[0] else {
            panic!("expected the icon and label row");
        };
        let (_, ink) = tone_tokens(Tone::Success);
        let WidgetNode::Canvas(icon) = &content.children[0] else {
            panic!("expected the icon canvas");
        };
        assert!(icon.decorative);
        assert!(crate::foundations::icon::draws_icon(
            &content.children[0],
            Success
        ));
        // In both modes, so an ink that only matches Foreground in light
        // cannot pass.
        let mut differs = false;
        for theme in [acmeui_theme::Theme::light(), acmeui_theme::Theme::dark()] {
            let mut painter = acmeui_core::Painter::new();
            icon.paint_into(
                &mut painter,
                acmeui_core::Rect::new(0.0, 0.0, 12.0, 12.0),
                &theme,
            );
            let expected = acmeui_widgets::painter_bridge::theme_color(ink.resolve(&theme));
            differs |= ink.resolve(&theme) != ColorToken::Foreground.resolve(&theme);
            let drawn = painter.finish();
            assert!(!drawn.commands().is_empty());
            assert!(drawn.commands().iter().all(|c| match c {
                acmeui_core::DrawCommand::Mesh { color, .. } => *color == expected,
                acmeui_core::DrawCommand::Quad(q) =>
                    q.color == expected || q.border_color == expected,
                _ => true,
            }));
        }
        assert!(
            differs,
            "the chip ink must differ from Foreground in some mode"
        );
        let WidgetNode::Label(text) = &content.children[1] else {
            panic!("expected the chip label");
        };
        assert_eq!(text.text, "Online");
        assert_eq!(text.style.text_color, Some(ink));
        let WidgetNode::Card(idle) = &node.children()[1] else {
            panic!("expected a chip card");
        };
        assert!(matches!(&idle.children[0], WidgetNode::Label(l) if l.text == "Idle"));
    }

    /// ROADMAP 180: the tray size sets each indicator's text size and
    /// padding; Md keeps the caption size in 3 px.
    #[test]
    fn the_tray_size_sets_text_size_and_padding() {
        let caption = acmeui_theme::Theme::light().typography.caption;
        for (size, text, pad) in [
            (crate::ControlSize::Xs, caption - 2.0, 2.0),
            (crate::ControlSize::Sm, caption - 1.0, 2.0),
            (crate::ControlSize::Md, caption, 3.0),
            (crate::ControlSize::Lg, caption + 2.0, 4.0),
            (crate::ControlSize::Xl, caption + 4.0, 5.0),
        ] {
            let node: WidgetNode<TestMsg> = status_tray::<TestMsg>("tray")
                .indicator(StatusIndicator::new("", "Online"))
                .size(size)
                .into();
            let WidgetNode::Card(chip) = &node.children()[0] else {
                panic!("expected the indicator chip");
            };
            assert_eq!(chip.padding, acmeui_layout::Edges::all(pad), "{size:?}");
            let WidgetNode::Label(l) = &chip.children[0] else {
                panic!("expected the label");
            };
            assert_eq!(l.font_size, Some(text), "{size:?}");
        }
    }
}
