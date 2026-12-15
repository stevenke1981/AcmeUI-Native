//! Shared slice weights, legend semantics and clockwise sector geometry.
use acmeui_core::{Logical, Painter, Point, Rect};
use acmeui_theme::ThemeColor;
use acmeui_widgets::{WidgetNode, column, label_with_size, painter_bridge::theme_color, row};
use std::f64::consts::TAU;

fn weight(value: f32) -> f64 {
    if value.is_finite() && value > 0. {
        f64::from(value)
    } else {
        0.
    }
}

pub(super) struct Sector {
    start: f64,
    end: f64,
    color: ThemeColor,
}

pub(super) struct Slices<M> {
    pub legend: WidgetNode<M>,
    pub sectors: Vec<Sector>,
    pub total_text: String,
}

pub(super) fn slices<'a, M: Clone + 'static>(
    id: &str,
    data: impl Iterator<Item = (&'a str, f32, ThemeColor)> + Clone,
) -> Slices<M> {
    let total: f64 = data.clone().map(|(_, v, _)| weight(v)).sum();
    let mut legend = column().key(format!("{id}_legend")).gap(2.);
    let mut sectors = Vec::new();
    let mut sum = 0.;
    for (label, value, color) in data {
        let w = weight(value);
        let pct = if total > 0. {
            (100. * w / total).round() as u32
        } else {
            0
        };
        if w > 0. {
            let start = sum / total * TAU;
            sum += w;
            sectors.push(Sector {
                start,
                end: sum / total * TAU,
                color,
            });
        }
        legend = legend.child(
            acmeui_widgets::style::Styled::items_center(row())
                .gap(4.)
                // ROADMAP 155: a drawn 10 px swatch in the slice colour, not a
                // "■" label (a glyph the golden font lacks).
                .child(
                    acmeui_widgets::canvas::<M>()
                        .size(10., 10.)
                        .paint(move |painter, rect, _| painter.fill_rect(rect, theme_color(color)))
                        .decorative()
                        .build(),
                )
                .child(label_with_size(format!("{label} — {value} ({pct}%)"), 12.)),
        );
    }
    Slices {
        legend: legend.build(),
        sectors,
        // Preserve f32 display precision for common decimal values. The f64
        // accumulator still normalizes weights when their sum exceeds f32::MAX.
        total_text: if total <= f64::from(f32::MAX) {
            (total as f32).to_string()
        } else {
            format!("{total:.6e}")
        },
    }
}

pub(super) fn draw_sectors(
    p: &mut Painter<'_>,
    rect: Rect<Logical>,
    sectors: &[Sector],
    thickness: Option<f32>,
) {
    if sectors.is_empty() || !p.is_visible(rect) {
        return;
    }
    let r = rect.size.width.get().min(rect.size.height.get()) * 0.5;
    let center = Point::<Logical>::new(
        rect.origin.x.get() + rect.size.width.get() * 0.5,
        rect.origin.y.get() + rect.size.height.get() * 0.5,
    );
    if r <= 0. || thickness.is_some_and(|t| !t.is_finite() || t <= 0.) {
        return;
    }
    let inner = thickness.map_or(0., |t| (r - t).max(0.));
    // Inscribe chords with at most 0.125 logical pixel sagitta at ordinary
    // sizes. Bound work for extreme radii and preserve narrow slices.
    let max_angle = (2. * (1. - 0.125 / f64::from(r)).clamp(-1., 1.).acos()).min(TAU / 8.);
    for sector in sectors {
        let sweep = sector.end - sector.start;
        let steps = ((sweep / max_angle).ceil() as usize).clamp(1, 512);
        let rim = |angle: f64, radius: f32| {
            let (sin, cos) = angle.sin_cos();
            Point::new(
                center.x.get() + radius * sin as f32,
                center.y.get() - radius * cos as f32,
            )
        };
        let mut triangles = Vec::with_capacity(steps * if inner > 0. { 2 } else { 1 });
        let (mut outer_a, mut inner_a) = (rim(sector.start, r), rim(sector.start, inner));
        for i in 1..=steps {
            let angle = if i == steps {
                sector.end
            } else {
                sector.start + sweep * i as f64 / steps as f64
            };
            let outer_b = rim(angle, r);
            triangles.push([inner_a, outer_a, outer_b]);
            if inner > 0. {
                let inner_b = rim(angle, inner);
                triangles.push([inner_a, outer_b, inner_b]);
                inner_a = inner_b;
            }
            outer_a = outer_b;
        }
        p.fill_triangles(&triangles, theme_color(sector.color));
    }
}
