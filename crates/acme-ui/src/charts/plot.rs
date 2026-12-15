//! Cartesian plot surface shared by the area and scatter charts.
use acmeui_core::{Logical, Painter, Point, Rect, RectStyle};
use acmeui_theme::Theme;
use acmeui_widgets::painter_bridge::theme_color;

pub(super) fn plot(
    p: &mut Painter<'_>,
    rect: Rect<Logical>,
    theme: &Theme,
    grid: bool,
    // ROADMAP 143: with axis labels, a fixed side inset shared with the
    // label row below, so the labels line up whatever the theme spacing.
    inset_x: Option<f32>,
) -> Rect<Logical> {
    let border = theme_color(theme.colors.border);
    p.rect(
        rect,
        RectStyle::solid(theme_color(theme.colors.surface))
            .radius(theme.radii.md)
            .border(1., border),
    );
    let (w, h) = (rect.size.width.get(), rect.size.height.get());
    let pad = theme.spacing.px3.min(w * 0.25).min(h * 0.25);
    let pad_x = inset_x.map_or(pad, |inset| inset.min(w * 0.25));
    let inner = Rect::new(
        rect.origin.x.get() + pad_x,
        rect.origin.y.get() + pad,
        w - 2. * pad_x,
        h - 2. * pad,
    );
    if grid {
        for fraction in [0.25, 0.5, 0.75] {
            let y = inner.origin.y.get() + inner.size.height.get() * fraction;
            p.line(
                Point::new(inner.origin.x.get(), y),
                Point::new(inner.origin.x.get() + inner.size.width.get(), y),
                1.,
                border,
            );
        }
    }
    inner
}

/// Use a double-width intermediate so opposite finite f32 extremes remain mappable.
pub(super) fn fraction(value: f32, min: f32, max: f32) -> f32 {
    if min == max {
        return 0.5;
    }
    ((f64::from(value) - f64::from(min)) / (f64::from(max) - f64::from(min))) as f32
}
