//! Filled area chart with a zero baseline and evenly spaced samples.

use super::{
    ChartPoint,
    plot::{fraction, plot},
};
use crate::WidgetNode;
use acme_core::{Point, Rect, WidgetKey};
use acme_widgets::{canvas, painter_bridge::theme_color};

/// Builder for an area chart widget.
pub struct AreaChartBuilder<M> {
    pub id: WidgetKey,
    pub height: f32,
    pub data: Vec<ChartPoint>,
    show_grid: bool,
    _phantom: std::marker::PhantomData<M>,
}

/// Create an area chart builder.
pub fn area_chart<M: Clone + 'static>(id: impl Into<WidgetKey>) -> AreaChartBuilder<M> {
    AreaChartBuilder {
        id: id.into(),
        height: 200.,
        data: vec![],
        show_grid: true,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> AreaChartBuilder<M> {
    /// Set the chart height.
    pub fn height(mut self, value: f32) -> Self {
        self.height = value;
        self
    }

    /// Show or hide the horizontal guides. Enabled by default.
    pub fn show_grid(mut self, show: bool) -> Self {
        self.show_grid = show;
        self
    }

    /// Add a data point.
    pub fn point(mut self, pt: ChartPoint) -> Self {
        self.data.push(pt);
        self
    }

    /// Paint finite samples in input order, filling between the trend and zero.
    pub fn build(self) -> WidgetNode<M> {
        let data: Vec<_> = self
            .data
            .into_iter()
            .filter(|p| p.value.is_finite())
            .collect();
        let details = data
            .iter()
            .map(|p| format!("{}: {}", p.label, p.value))
            .collect::<Vec<_>>()
            .join(", ");
        let label = if data.is_empty() {
            "AreaChart — no data".into()
        } else {
            format!("AreaChart — {details}")
        };
        let (min, max) = data.iter().fold((0_f32, 0_f32), |(min, max), p| {
            (min.min(p.value), max.max(p.value))
        });
        canvas()
            .key(format!("{}_chart", self.id.as_str()))
            .size(320., self.height)
            .accessible_label(label)
            .paint(move |p, rect, theme| {
                if !p.is_visible(rect) {
                    return;
                }
                let plot = plot(p, rect, theme, self.show_grid);
                let left = plot.origin.x.get();
                let width = plot.size.width.get();
                let y = |value| {
                    let ratio = if min == max {
                        0.
                    } else {
                        fraction(value, min, max)
                    };
                    plot.origin.y.get() + plot.size.height.get() * (1. - ratio)
                };
                let baseline = y(0.);
                p.line(
                    Point::new(left, baseline),
                    Point::new(left + width, baseline),
                    1.,
                    theme_color(theme.colors.border),
                );
                let ink = theme_color(theme.colors.primary);
                if let [sample] = &data[..] {
                    p.circle(Point::new(left + width * 0.5, y(sample.value)), 2., ink);
                    return;
                }
                let fill = theme_color(theme.colors.primary.with_alpha(0.3));
                let dx = width / data.len().saturating_sub(1).max(1) as f32;
                for (i, pair) in data.windows(2).enumerate() {
                    let x = left + dx * i as f32;
                    let (a, b) = (y(pair[0].value), y(pair[1].value));
                    // Painter has no polygon fill. Midpoint-sampled strips stay inside
                    // the plot, and cap tessellation for unusually wide canvases.
                    let strips = (dx.ceil() as usize).clamp(1, 1024);
                    let step = dx / strips as f32;
                    for j in 0..strips {
                        let edge = a + (b - a) * (j as f32 + 0.5) / strips as f32;
                        p.fill_rect(
                            Rect::new(
                                x + j as f32 * step,
                                baseline.min(edge),
                                step,
                                (baseline - edge).abs(),
                            ),
                            fill,
                        );
                    }
                    p.line(Point::new(x, a), Point::new(x + dx, b), 2., ink);
                }
            })
            .build()
    }
}
