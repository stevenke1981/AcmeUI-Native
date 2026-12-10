//! Shared slice weights, legend semantics and clockwise sector geometry.
use acme_core::{Logical, Painter, Point, Rect};
use acme_theme::ThemeColor;
use acme_widgets::{
    WidgetNode, column, label_builder, label_with_size, painter_bridge::theme_color, row,
};
use std::f64::consts::{PI, TAU};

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

pub(super) fn slices<'a, M>(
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
            row()
                .gap(4.)
                .child(
                    label_builder("■")
                        .font_size(12.)
                        .color(color)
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
    let center = Point::new(
        rect.origin.x.get() + rect.size.width.get() * 0.5,
        rect.origin.y.get() + rect.size.height.get() * 0.5,
    );
    if r <= 0. || thickness.is_some_and(|t| !t.is_finite() || t <= 0.) {
        return;
    }
    if let [single] = sectors {
        let ink = theme_color(single.color);
        if let Some(t) = thickness {
            p.ring(center, r, t, ink);
        } else {
            p.circle(center, r, ink);
        }
        return;
    }
    // Bound scan conversion even for very large logical diameters.
    let rows = ((2. * r).ceil() as usize).clamp(1, 1024);
    let dy = 2. * r / rows as f32;
    for sector in sectors {
        let ink = theme_color(sector.color);
        // A sector of at most half a turn is the intersection of two radial
        // half-planes and the disc. Split a reflex sector into two convex ones.
        let split = (sector.start + PI).min(sector.end);
        for (from, to) in [(sector.start, split), (split, sector.end)] {
            if from >= to {
                continue;
            }
            let ray = |angle: f64| (angle.sin(), -angle.cos()); // noon, clockwise
            let (ex, ey) = ray(to);
            let edges = [ray(from), (-ex, -ey)];
            for i in 0..rows {
                let top = i as f32 * dy - r;
                let y = f64::from(top + dy * 0.5);
                let extent = (f64::from(r).powi(2) - y * y).max(0.).sqrt();
                if let Some((left, right)) = sector_span(y, extent, edges) {
                    let span = Rect::new(
                        center.x.get() + left as f32,
                        center.y.get() + top,
                        (right - left) as f32,
                        dy,
                    );
                    if !p.is_visible(span) {
                        continue;
                    }
                    if let Some(t) = thickness {
                        // Clip a true ring to the sector. Rounded arc-segment caps
                        // would spill across the radial edges of narrow slices.
                        p.with_clip(span, |p| p.ring(center, r, t, ink));
                    } else {
                        p.fill_rect(span, ink);
                    }
                }
            }
        }
    }
}

/// Intersect a horizontal chord of the disc with the sector's two half-planes.
fn sector_span(y: f64, extent: f64, edges: [(f64, f64); 2]) -> Option<(f64, f64)> {
    let (mut left, mut right) = (-extent, extent);
    for (vx, vy) in edges {
        // Keep x where cross(ray, (x,y)) >= 0.
        if vy.abs() < 1e-12 {
            if vx * y < 0. {
                return None;
            }
        } else if vy > 0. {
            right = right.min(vx * y / vy);
        } else {
            left = left.max(vx * y / vy);
        }
    }
    (right > left).then_some((left, right))
}
