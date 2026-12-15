//! Icon component: a Lucide vector icon on a canvas (ROADMAP 131).

use crate::WidgetNode;

/// Named icon identifiers, defined in acmeui-widgets (ROADMAP 131).
pub use acmeui_widgets::IconName;

/// Builder for an icon widget.
pub struct IconBuilder<M> {
    pub name: IconName,
    pub size: f32,
    pub color: Option<acmeui_theme::ThemeColor>,
    _phantom: std::marker::PhantomData<M>,
}

/// Create an icon builder.
pub fn icon<M>(name: IconName) -> IconBuilder<M> {
    IconBuilder {
        name,
        size: 16.0,
        color: None,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> IconBuilder<M> {
    /// Set the icon size in pixels.
    pub fn size(mut self, px: f32) -> Self {
        self.size = px;
        self
    }

    /// Set a fixed icon colour. Unset, the icon follows the theme's
    /// foreground.
    pub fn color(mut self, color: acmeui_theme::ThemeColor) -> Self {
        self.color = Some(color);
        self
    }

    /// Build the icon widget: a `size` x `size` canvas that draws the icon
    /// from the default [`acmeui_widgets::IconSet`]. It is decorative, so
    /// assistive technology reads the text beside it, as with Lucide's
    /// `aria-hidden` icons.
    pub fn build(self) -> WidgetNode<M> {
        let (name, color) = (self.name, self.color);
        acmeui_widgets::canvas::<M>()
            .size(self.size, self.size)
            .paint(move |painter, rect, theme| {
                let ink =
                    color.unwrap_or_else(|| crate::style::ColorToken::Foreground.resolve(theme));
                acmeui_widgets::paint_icon(
                    painter,
                    name,
                    rect,
                    acmeui_widgets::painter_bridge::theme_color(ink),
                );
            })
            .decorative()
            .build()
    }
}

/// A status icon (ROADMAP 140): a Lucide icon in `token`, named `name` for
/// assistive technology because the status it shows (success, error, ...)
/// is not in the text beside it. It replaces "✓", "⚠", "✕" and "ℹ" text,
/// and keeps its size in a narrow row.
pub(crate) fn status_icon<M>(
    name: IconName,
    token: crate::style::ColorToken,
    accessible_name: &str,
    size: f32,
) -> WidgetNode<M> {
    let mut node = acmeui_widgets::canvas::<M>()
        .size(size, size)
        .paint(move |painter, rect, theme| {
            acmeui_widgets::paint_icon(
                painter,
                name,
                rect,
                acmeui_widgets::painter_bridge::theme_color(token.resolve(theme)),
            );
        })
        .accessible_label(accessible_name)
        .build();
    if let WidgetNode::Canvas(ref mut canvas) = node {
        canvas.layout.flex_shrink = 0.0;
    }
    node
}

/// The accessible name of a [`status_icon`], for tests.
#[cfg(test)]
pub(crate) fn status_icon_name<M>(node: &WidgetNode<M>) -> Option<&str> {
    match node {
        WidgetNode::Canvas(c) if !c.decorative => c.accessible_label.as_deref(),
        _ => None,
    }
}

/// Size of [`selection_mark`]: 16 px, the icon size for 14 px text.
#[cfg(any(feature = "inputs", feature = "mobile"))]
pub(crate) const SELECTION_MARK_SIZE: f32 = 16.0;

/// A passive selection mark (ROADMAP 137): a decorative check icon when
/// `on`, or an empty box of the same size, so the text beside it stays
/// aligned. It replaces "☑ / ☐", "◉ / ○" and "✓" text prefixes.
#[cfg(any(feature = "inputs", feature = "mobile"))]
pub(crate) fn selection_mark<M: Clone + 'static>(on: bool) -> WidgetNode<M> {
    if on {
        icon(IconName::Check).size(SELECTION_MARK_SIZE).build()
    } else {
        acmeui_widgets::stack::<M>()
            .size(SELECTION_MARK_SIZE, SELECTION_MARK_SIZE)
            .build()
    }
}

/// A passive option row (ROADMAP 137): its [`selection_mark`] beside the
/// plain label text.
#[cfg(feature = "inputs")]
pub(crate) fn marked_label<M: Clone + 'static>(on: bool, text: impl Into<String>) -> WidgetNode<M> {
    use crate::style::Styled;
    crate::row::<M>()
        .gap(6.0)
        .items_center()
        .child(selection_mark::<M>(on))
        .child(crate::label(text))
        .build()
}

/// An option card's description (ROADMAP 198): secondary text in the muted
/// foreground token.
#[cfg(feature = "inputs")]
pub(crate) fn option_description<M: Clone + 'static>(text: impl Into<String>) -> WidgetNode<M> {
    use crate::style::Styled;
    crate::label_builder::<M>(text)
        .text_color(crate::style::ColorToken::MutedForeground)
        .build()
}

/// A decorative `size` x `size` icon in a theme token (ROADMAP 131), for
/// components whose ink follows their own state.
pub(crate) fn token_icon<M>(
    name: IconName,
    size: f32,
    token: crate::style::ColorToken,
) -> WidgetNode<M> {
    acmeui_widgets::canvas::<M>()
        .size(size, size)
        .paint(move |painter, rect, theme| {
            acmeui_widgets::paint_icon(
                painter,
                name,
                rect,
                acmeui_widgets::painter_bridge::theme_color(token.resolve(theme)),
            );
        })
        .decorative()
        .build()
}

/// Test support: whether `node` is a decorative icon that draws `name`.
#[cfg(test)]
pub(crate) fn is_icon<M>(node: &WidgetNode<M>, name: IconName) -> bool {
    matches!(node, WidgetNode::Canvas(c) if c.decorative) && draws_icon(node, name)
}

/// Whether `node` is a canvas that paints `name`, decorative or named.
#[cfg(test)]
pub(crate) fn draws_icon<M>(node: &WidgetNode<M>, name: IconName) -> bool {
    let WidgetNode::Canvas(canvas) = node else {
        return false;
    };
    let rect = acmeui_core::Rect::new(0.0, 0.0, 24.0, 24.0);
    let mut painter = acmeui_core::Painter::new();
    canvas.paint_into(&mut painter, rect, &acmeui_theme::Theme::light());
    let drawn = painter.finish();
    // A ring (circle icons) is a transparent quad with a border in the ink.
    let ink = drawn.commands().iter().find_map(|command| match command {
        acmeui_core::DrawCommand::Quad(q) if q.border_width > 0.0 && q.color.a == 0.0 => {
            Some(q.border_color)
        }
        acmeui_core::DrawCommand::Quad(q) => Some(q.color),
        acmeui_core::DrawCommand::Mesh { color, .. } => Some(*color),
        _ => None,
    });
    let Some(ink) = ink else {
        return false;
    };
    let mut reference = acmeui_core::Painter::new();
    acmeui_widgets::paint_icon(&mut reference, name, rect, ink);
    drawn.commands() == reference.finish().commands()
}

impl<M: Clone + 'static> From<IconBuilder<M>> for WidgetNode<M> {
    fn from(b: IconBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    use acmeui_core::NodeId;
    use acmeui_layout::{LayoutEngine, WidgetLayoutContext};

    /// ROADMAP 137: a passive selection mark is a decorative check when on
    /// and an empty box of the same size when off; the label beside it
    /// carries no glyph.
    #[cfg(feature = "inputs")]
    #[test]
    fn selection_marks_are_a_check_or_an_equal_blank() {
        let on: WidgetNode<()> = selection_mark(true);
        assert!(is_icon(&on, IconName::Check));
        assert!(matches!(&on, WidgetNode::Canvas(c) if c.decorative));
        let off: WidgetNode<()> = selection_mark(false);
        assert!(matches!(&off, WidgetNode::Stack(_)));
        assert!(off.children().is_empty());
        for (node, on) in [
            (marked_label::<()>(true, "Email"), true),
            (marked_label::<()>(false, "Email"), false),
        ] {
            let WidgetNode::Row(row) = &node else {
                panic!("a row")
            };
            assert_eq!(row.children.len(), 2);
            assert_eq!(is_icon(&row.children[0], IconName::Check), on);
            assert!(matches!(&row.children[1], WidgetNode::Label(l) if l.text == "Email"));
        }
        // Both marks take the same 16 px box, so labels line up.
        let size = |n: &WidgetNode<()>| {
            let l = n.to_layout(NodeId::new(1));
            (l.style.width, l.style.height)
        };
        assert_eq!(size(&selection_mark(true)), size(&selection_mark(false)));
    }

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

    /// ROADMAP 140: status icons sit on surface or background, so their ink
    /// tokens keep 3:1 (WCAG non-text contrast) there in every theme. The
    /// banner's soft backgrounds do not, so its icons use the text colour.
    #[test]
    fn status_icon_inks_keep_three_to_one_on_cards_in_every_theme() {
        use crate::style::ColorToken;
        use acmeui_theme::{ThemeMode, contrast_ratio, packs};
        for theme_name in packs::available_themes() {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let theme = packs::theme_by_name(theme_name, mode).unwrap();
                for token in [
                    ColorToken::Success,
                    ColorToken::Warning,
                    ColorToken::Danger,
                    ColorToken::Info,
                    ColorToken::Primary,
                    ColorToken::Foreground,
                ] {
                    let ink = token.resolve(&theme);
                    for surface in [theme.colors.surface, theme.colors.background] {
                        let ratio = contrast_ratio(ink, surface);
                        assert!(ratio >= 3.0, "{theme_name} {mode:?} {token:?}: {ratio:.2}");
                    }
                }
                for soft in [
                    theme.colors.success_soft,
                    theme.colors.warning_soft,
                    theme.colors.danger_soft,
                    theme.colors.info_soft,
                ] {
                    let ratio = contrast_ratio(theme.colors.foreground, soft);
                    assert!(ratio >= 3.0, "{theme_name} {mode:?} banner: {ratio:.2}");
                }
            }
        }
    }

    #[test]
    fn icon_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = icon(IconName::Check).size(24.0).build();
        let ctx = test_context();
        let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
        let mut fonts = acmeui_text::FontSystem::new();
        let snapshot = LayoutEngine::new()
            .compute_with_text(&layout, (800.0, 600.0), &mut fonts, 1.0)
            .unwrap();
        let rect = snapshot.get(NodeId::new(1)).unwrap();
        assert!(rect.width > 0.0, "icon width should be > 0");
        assert!(rect.height > 0.0, "icon height should be > 0");
    }

    fn painted(
        node: &WidgetNode<TestMsg>,
        theme: &acmeui_theme::Theme,
    ) -> Vec<acmeui_core::DrawCommand> {
        let WidgetNode::Canvas(canvas) = node else {
            panic!("expected a canvas");
        };
        let mut painter = acmeui_core::Painter::new();
        canvas.paint_into(
            &mut painter,
            acmeui_core::Rect::new(10.0, 20.0, 24.0, 24.0),
            theme,
        );
        painter.finish().commands().to_vec()
    }

    fn colors(commands: &[acmeui_core::DrawCommand]) -> Vec<acmeui_core::Color> {
        commands
            .iter()
            .filter_map(|command| match command {
                acmeui_core::DrawCommand::Quad(q) => Some(q.color),
                acmeui_core::DrawCommand::Mesh { color, .. } => Some(*color),
                _ => None,
            })
            .collect()
    }

    /// ROADMAP 131: an icon is a vector drawing in the theme's foreground,
    /// inside its square, and a fixed colour overrides the theme.
    #[test]
    fn icon_draws_lucide_strokes_in_the_foreground() {
        use acmeui_widgets::painter_bridge::theme_color;
        for theme in [acmeui_theme::Theme::light(), acmeui_theme::Theme::dark()] {
            let node: WidgetNode<TestMsg> = icon(IconName::Check).size(24.0).build();
            let commands = painted(&node, &theme);
            let inks = colors(&commands);
            assert!(!inks.is_empty(), "the check mark paints");
            assert!(
                inks.iter()
                    .all(|c| *c == theme_color(theme.colors.foreground))
            );
            let fixed = theme.colors.danger;
            let node: WidgetNode<TestMsg> = icon(IconName::Check).color(fixed).build();
            assert!(
                colors(&painted(&node, &theme))
                    .iter()
                    .all(|c| *c == theme_color(fixed))
            );
        }
    }
}
