//! Drawn dots and rings (ROADMAP 146) for radio indicators, carousel page
//! dots and timeline bullets, in place of the "●" / "○" text glyphs that
//! most UI fonts lack.

use crate::WidgetNode;
use crate::style::ColorToken;

/// What a [`dot_mark`] draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DotFill {
    /// An empty ring: an unselected radio, another carousel page.
    #[cfg_attr(not(any(feature = "inputs", feature = "browser")), allow(dead_code))]
    Ring,
    /// A ring around a centre dot: a selected radio.
    #[cfg_attr(not(feature = "inputs"), allow(dead_code))]
    RingDot,
    /// A solid disc: the current carousel page, a timeline bullet.
    Solid,
}

/// A decorative `size` x `size` canvas drawing `fill` in `token`, resolved
/// at paint time so it follows the theme.
pub(crate) fn dot_mark<M: Clone + 'static>(
    fill: DotFill,
    size: f32,
    token: ColorToken,
) -> WidgetNode<M> {
    acmeui_widgets::canvas::<M>()
        .size(size, size)
        .paint(move |painter, rect, theme| {
            let ink = acmeui_widgets::painter_bridge::theme_color(token.resolve(theme));
            let side = rect.size.width.get().min(rect.size.height.get());
            let radius = side * 0.5;
            let centre = acmeui_core::Point::new(
                rect.origin.x.get() + rect.size.width.get() * 0.5,
                rect.origin.y.get() + rect.size.height.get() * 0.5,
            );
            // A 2 px ring at 16 px, never thinner than 1.5 px.
            let stroke = (side / 8.0).max(1.5);
            match fill {
                DotFill::Ring => painter.ring(centre, radius, stroke, ink),
                DotFill::RingDot => {
                    painter.ring(centre, radius, stroke, ink);
                    painter.circle(centre, radius * 0.45, ink);
                }
                DotFill::Solid => painter.circle(centre, radius, ink),
            }
        })
        .decorative()
        .build()
}

/// Test support: what a decorative [`dot_mark`] draws and its ink in the
/// light theme, read back from its paint.
#[cfg(test)]
pub(crate) fn dot_fill<M>(node: &WidgetNode<M>) -> Option<(DotFill, acmeui_core::Color)> {
    use acmeui_core::DrawCommand;
    let WidgetNode::Canvas(canvas) = node else {
        return None;
    };
    if !canvas.decorative {
        return None;
    }
    let mut painter = acmeui_core::Painter::new();
    let rect = acmeui_core::Rect::new(0.0, 0.0, 16.0, 16.0);
    canvas.paint_into(&mut painter, rect, &acmeui_theme::Theme::light());
    let drawn = painter.finish();
    let quads: Vec<_> = drawn
        .commands()
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Quad(q) => Some(*q),
            _ => None,
        })
        .collect();
    let ring = |q: &acmeui_core::QuadPrimitive| q.color.a == 0.0 && q.border_width > 0.0;
    match quads.as_slice() {
        [q] if ring(q) => Some((DotFill::Ring, q.border_color)),
        [q] if q.rect.size.width.get() >= 15.9 => Some((DotFill::Solid, q.color)),
        [r, d] if ring(r) && d.color == r.border_color && d.rect.size.width.get() < 8.0 => {
            Some((DotFill::RingDot, d.color))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_widgets::painter_bridge::theme_color;

    #[test]
    fn each_fill_reads_back_with_its_ink() {
        let light = acmeui_theme::Theme::light();
        for (fill, token) in [
            (DotFill::Ring, ColorToken::MutedForeground),
            (DotFill::RingDot, ColorToken::Primary),
            (DotFill::Solid, ColorToken::Foreground),
        ] {
            let node = dot_mark::<()>(fill, 16.0, token);
            let ink = theme_color(token.resolve(&light));
            assert_eq!(dot_fill(&node), Some((fill, ink)), "{fill:?}");
        }
    }

    /// The inks the marks use keep 3:1 against surfaces and backgrounds in
    /// every theme (WCAG 1.4.11 non-text contrast).
    #[test]
    fn mark_inks_keep_three_to_one_in_every_theme() {
        use acmeui_theme::{ThemeMode, contrast_ratio, packs};
        for name in packs::available_themes() {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let theme = packs::theme_by_name(name, mode).unwrap();
                for token in [
                    ColorToken::MutedForeground,
                    ColorToken::Primary,
                    ColorToken::Foreground,
                ] {
                    for under in [theme.colors.surface, theme.colors.background] {
                        let ratio = contrast_ratio(token.resolve(&theme), under);
                        assert!(ratio >= 3.0, "{name} {mode:?} {token:?}: {ratio:.2}");
                    }
                }
            }
        }
    }
}
