//! Cartesian plot surface shared by the area and scatter charts.
use acmeui_core::{Logical, Painter, Point, Rect, RectStyle};
use acmeui_theme::Theme;
use acmeui_widgets::painter_bridge::theme_color;

pub(super) fn plot(
    p: &mut Painter<'_>,
    rect: Rect<Logical>,
    theme: &Theme,
    // Gridlines, as fractions from the top of the plot (ROADMAP 144).
    grid: &[f32],
    // Vertical gridlines, as fractions from the left of the plot
    // (ROADMAP 157: scatter x ticks).
    columns: &[f32],
    // ROADMAP 143 / 144: with axis labels, a fixed inset on every side,
    // shared with the labels, so they line up whatever the theme spacing.
    inset: Option<f32>,
) -> Rect<Logical> {
    let border = theme_color(theme.colors.border);
    p.rect(
        rect,
        RectStyle::solid(theme_color(theme.colors.surface))
            .radius(theme.radii.md)
            .border(1., border),
    );
    let (w, h) = (rect.size.width.get(), rect.size.height.get());
    let pad = inset
        .unwrap_or(theme.spacing.px3)
        .min(w * 0.25)
        .min(h * 0.25);
    let inner = Rect::new(
        rect.origin.x.get() + pad,
        rect.origin.y.get() + pad,
        w - 2. * pad,
        h - 2. * pad,
    );
    {
        for &fraction in grid {
            let y = inner.origin.y.get() + inner.size.height.get() * fraction;
            p.line(
                Point::new(inner.origin.x.get(), y),
                Point::new(inner.origin.x.get() + inner.size.width.get(), y),
                1.,
                border,
            );
        }
        for &fraction in columns {
            let x = inner.origin.x.get() + inner.size.width.get() * fraction;
            p.line(
                Point::new(x, inner.origin.y.get()),
                Point::new(x, inner.origin.y.get() + inner.size.height.get()),
                1.,
                border,
            );
        }
    }
    inner
}

/// Use a double-width intermediate so opposite finite f32 extremes remain mappable.
/// The default gridlines: quarters.
pub(super) const QUARTERS: [f32; 3] = [0.25, 0.5, 0.75];

pub(super) fn fraction(value: f32, min: f32, max: f32) -> f32 {
    if min == max {
        return 0.5;
    }
    ((f64::from(value) - f64::from(min)) / (f64::from(max) - f64::from(min))) as f32
}
