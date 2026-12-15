//! Drawn dots and rings (ROADMAP 146) for radio indicators, carousel page
//! dots, timeline bullets and status indicators, and stars (ROADMAP 147)
//! for ratings, in place of "●" / "○" / "★" / "☆" text glyphs and colour
//! emoji that most UI fonts lack.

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

/// The dot diameter of a grip `cross` pixels thick: one pixel inside the
/// track, between 1.5 and 3 px.
#[cfg(any(feature = "desktop", feature = "layout"))]
fn grip_dot(cross: f32) -> f32 {
    (cross - 1.0).clamp(1.5, 3.0)
}

/// A decorative grip for a `thickness`-px resize track (ROADMAP 153): three
/// MutedForeground dots along the track, stacked when `vertical`, each one
/// diameter apart. It replaced "║" / "═" / "⋮" / "⋯" labels, glyphs the
/// golden font lacks, that also overflowed 4–6 px tracks.
#[cfg(any(feature = "desktop", feature = "layout"))]
pub(crate) fn grip_mark<M: Clone + 'static>(vertical: bool, thickness: f32) -> WidgetNode<M> {
    let length = grip_dot(thickness) * 5.0;
    let (width, height) = if vertical {
        (thickness, length)
    } else {
        (length, thickness)
    };
    acmeui_widgets::canvas::<M>()
        .size(width, height)
        .paint(move |painter, rect, theme| {
            let ink = acmeui_widgets::painter_bridge::theme_color(
                ColorToken::MutedForeground.resolve(theme),
            );
            let (w, h) = (rect.size.width.get(), rect.size.height.get());
            let d = grip_dot(if vertical { w } else { h });
            let (cx, cy) = (rect.origin.x.get() + w * 0.5, rect.origin.y.get() + h * 0.5);
            for step in [-2.0, 0.0, 2.0] {
                let offset = step * d;
                let centre = if vertical {
                    acmeui_core::Point::new(cx, cy + offset)
                } else {
                    acmeui_core::Point::new(cx + offset, cy)
                };
                painter.circle(centre, d * 0.5, ink);
            }
        })
        .decorative()
        .build()
}

/// Test support: the dot centres a decorative [`grip_mark`] paints in a
/// `width` x `height` rect, and their light-theme ink.
#[cfg(all(test, any(feature = "desktop", feature = "layout")))]
pub(crate) fn grip_dots<M>(
    node: &WidgetNode<M>,
    width: f32,
    height: f32,
) -> Option<(Vec<(f32, f32)>, acmeui_core::Color)> {
    use acmeui_core::DrawCommand;
    let WidgetNode::Canvas(canvas) = node else {
        return None;
    };
    if !canvas.decorative {
        return None;
    }
    let mut painter = acmeui_core::Painter::new();
    let rect = acmeui_core::Rect::new(0.0, 0.0, width, height);
    canvas.paint_into(&mut painter, rect, &acmeui_theme::Theme::light());
    let drawn = painter.finish();
    let mut ink = None;
    let mut centres = Vec::new();
    for command in drawn.commands() {
        let DrawCommand::Quad(q) = command else {
            return None;
        };
        if *ink.get_or_insert(q.color) != q.color {
            return None;
        }
        centres.push((
            q.rect.origin.x.get() + q.rect.size.width.get() * 0.5,
            q.rect.origin.y.get() + q.rect.size.height.get() * 0.5,
        ));
    }
    Some((centres, ink?))
}

/// The ten points of a five-pointed star filling `rect`'s square, its
/// outer points on the square's inscribed circle, the first at the top.
#[cfg(feature = "inputs")]
pub(crate) fn star_points(
    rect: acmeui_core::Rect<acmeui_core::Logical>,
) -> [acmeui_core::Point<acmeui_core::Logical>; 10] {
    let side = rect.size.width.get().min(rect.size.height.get());
    let (cx, cy) = (
        rect.origin.x.get() + rect.size.width.get() * 0.5,
        rect.origin.y.get() + rect.size.height.get() * 0.5,
    );
    let outer = side * 0.5;
    let inner = outer * 0.45;
    std::array::from_fn(|i| {
        let radius = if i % 2 == 0 { outer } else { inner };
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        acmeui_core::Point::new(cx + radius * angle.cos(), cy + radius * angle.sin())
    })
}

/// Paint a star in `rect`: solid when `filled`, else its outline.
#[cfg(feature = "inputs")]
pub(crate) fn paint_star(
    painter: &mut acmeui_core::Painter<'_>,
    rect: acmeui_core::Rect<acmeui_core::Logical>,
    filled: bool,
    ink: acmeui_core::Color,
) {
    let points = star_points(rect);
    if filled {
        // The star is star-shaped about its centre: a fan from the centre
        // covers it.
        let c = acmeui_core::Point::new(
            rect.origin.x.get() + rect.size.width.get() * 0.5,
            rect.origin.y.get() + rect.size.height.get() * 0.5,
        );
        let triangles: Vec<_> = (0..10)
            .map(|i| [c, points[i], points[(i + 1) % 10]])
            .collect();
        painter.fill_triangles(&triangles, ink);
    } else {
        let side = rect.size.width.get().min(rect.size.height.get());
        painter.polygon_outline(&points, (side / 12.0).max(1.25), ink);
    }
}

/// A decorative `size` x `size` star (ROADMAP 147): solid when `filled`, an
/// outline otherwise, in `token` resolved at paint time.
#[cfg(feature = "inputs")]
pub(crate) fn star_mark<M: Clone + 'static>(
    filled: bool,
    size: f32,
    token: ColorToken,
) -> WidgetNode<M> {
    acmeui_widgets::canvas::<M>()
        .size(size, size)
        .paint(move |painter, rect, theme| {
            let ink = acmeui_widgets::painter_bridge::theme_color(token.resolve(theme));
            paint_star(painter, rect, filled, ink);
        })
        .decorative()
        .build()
}

/// Test support: whether a decorative [`star_mark`] is filled, and its ink
/// in the light theme, by comparing its paint with [`paint_star`].
#[cfg(all(test, feature = "inputs"))]
pub(crate) fn star_fill<M>(node: &WidgetNode<M>) -> Option<(bool, acmeui_core::Color)> {
    let WidgetNode::Canvas(canvas) = node else {
        return None;
    };
    if !canvas.decorative {
        return None;
    }
    let rect = acmeui_core::Rect::new(0.0, 0.0, 16.0, 16.0);
    let mut painter = acmeui_core::Painter::new();
    canvas.paint_into(&mut painter, rect, &acmeui_theme::Theme::light());
    let drawn = painter.finish();
    let ink = drawn.commands().iter().find_map(|c| match c {
        acmeui_core::DrawCommand::Mesh { color, .. } => Some(*color),
        _ => None,
    })?;
    [true, false].into_iter().find_map(|filled| {
        let mut reference = acmeui_core::Painter::new();
        paint_star(&mut reference, rect, filled, ink);
        (reference.finish().commands() == drawn.commands()).then_some((filled, ink))
    })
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

    /// ROADMAP 147: a star's points alternate between the inscribed circle
    /// and 0.45 of it, the first straight up, all inside the square.
    #[cfg(feature = "inputs")]
    #[test]
    fn star_points_alternate_radii_inside_the_square() {
        let rect = acmeui_core::Rect::new(10.0, 20.0, 16.0, 16.0);
        let points = star_points(rect);
        let (cx, cy) = (18.0_f32, 28.0_f32);
        for (i, p) in points.iter().enumerate() {
            let (x, y) = (p.x.get(), p.y.get());
            let r = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
            let want = if i % 2 == 0 { 8.0 } else { 3.6 };
            assert!((r - want).abs() < 1e-3, "point {i}: {r}");
            assert!((10.0..=26.0).contains(&x) && (20.0..=36.0).contains(&y));
        }
        assert!((points[0].x.get() - cx).abs() < 1e-4 && (points[0].y.get() - 20.0).abs() < 1e-4);
        for filled in [true, false] {
            let node = star_mark::<()>(filled, 16.0, ColorToken::Warning);
            let ink = theme_color(ColorToken::Warning.resolve(&acmeui_theme::Theme::light()));
            assert_eq!(star_fill(&node), Some((filled, ink)));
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
                    // ROADMAP 147: rating stars and status indicators.
                    ColorToken::Warning,
                    ColorToken::Success,
                    ColorToken::Danger,
                ] {
                    for under in [theme.colors.surface, theme.colors.background] {
                        let ratio = contrast_ratio(token.resolve(&theme), under);
                        assert!(ratio >= 3.0, "{name} {mode:?} {token:?}: {ratio:.2}");
                    }
                }
            }
        }
    }

    /// ROADMAP 153: a grip paints three muted dots along its track, centred
    /// across it, inside the rect, for thin and thick tracks.
    #[cfg(any(feature = "desktop", feature = "layout"))]
    #[test]
    fn grips_paint_three_muted_dots_along_the_track() {
        let muted = theme_color(ColorToken::MutedForeground.resolve(&acmeui_theme::Theme::light()));
        for thickness in [4.0_f32, 6.0, 12.0] {
            let d = grip_dot(thickness);
            let long = 5.0 * d;
            let vertical = grip_mark::<()>(true, thickness);
            let (dots, ink) = grip_dots(&vertical, thickness, long).expect("vertical grip");
            assert_eq!(ink, muted);
            let expected: Vec<(f32, f32)> = [-2.0, 0.0, 2.0]
                .iter()
                .map(|s| (thickness / 2.0, long / 2.0 + s * d))
                .collect();
            assert_eq!(dots, expected, "{thickness}");
            assert!(d < thickness && d * 5.0 <= long);
            let horizontal = grip_mark::<()>(false, thickness);
            let (dots, _) = grip_dots(&horizontal, long, thickness).expect("horizontal grip");
            let expected: Vec<(f32, f32)> = [-2.0, 0.0, 2.0]
                .iter()
                .map(|s| (long / 2.0 + s * d, thickness / 2.0))
                .collect();
            assert_eq!(dots, expected, "{thickness}");
        }
    }
}
