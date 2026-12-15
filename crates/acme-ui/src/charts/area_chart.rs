//! Filled area chart with a zero baseline and evenly spaced samples.

use super::{
    ChartPoint,
    plot::{QUARTERS, fraction, plot},
    series::{AXIS_INSET, Decorations, Domain, XLabels, decorate, nice_ticks, tick_fractions},
};
use crate::WidgetNode;
use acmeui_core::{Point, WidgetKey};
use acmeui_widgets::{canvas, painter_bridge::theme_color};

/// Builder for an area chart widget.
pub struct AreaChartBuilder<M> {
    pub id: WidgetKey,
    pub height: f32,
    pub data: Vec<ChartPoint>,
    /// Value-range and category labels around the plot (ROADMAP 143).
    pub axis_labels: bool,
    show_grid: bool,
    _phantom: std::marker::PhantomData<M>,
}

/// Create an area chart builder.
pub fn area_chart<M: Clone + 'static>(id: impl Into<WidgetKey>) -> AreaChartBuilder<M> {
    AreaChartBuilder {
        id: id.into(),
        height: 200.,
        data: vec![],
        axis_labels: false,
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

    /// Show the value range beside the plot and each point's label under
    /// it (ROADMAP 143). The chart then builds a column keyed by the chart
    /// id around its canvas, which keeps its `{id}_chart` key, and the
    /// points sit at the centres of equal slots under their labels.
    ///
    /// Since ROADMAP 144 the value axis has ticks of 1, 2 or 5 times a power
    /// of ten, each labelled on its own gridline, and the range widens to
    /// the nearest ticks.
    pub fn axis_labels(mut self, show: bool) -> Self {
        self.axis_labels = show;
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
        let aligned = self.axis_labels;
        // ROADMAP 144: with axis labels, a range snapped to ticks and a
        // gridline per tick.
        let (Domain { min, max }, ticks) = if aligned {
            nice_ticks(Domain { min, max })
        } else {
            (Domain { min, max }, vec![max, min])
        };
        let grid: Vec<f32> = match (self.show_grid, aligned) {
            (false, _) => Vec::new(),
            (true, true) => tick_fractions(Domain { min, max }, &ticks),
            (true, false) => QUARTERS.to_vec(),
        };
        let decorations = Decorations {
            axis_labels: aligned,
            legend: false,
            values: if data.is_empty() { Vec::new() } else { ticks },
            x: XLabels::Slots(data.iter().map(|p| p.label.clone()).collect()),
            entries: Vec::new(),
        };
        let id = self.id.as_str().to_string();
        let height = self.height;
        let plot_canvas = canvas()
            .key(format!("{}_chart", self.id.as_str()))
            .size(320., self.height)
            .accessible_label(label)
            .paint(move |p, rect, theme| {
                if !p.is_visible(rect) {
                    return;
                }
                let plot = plot(p, rect, theme, &grid, &[], aligned.then_some(AXIS_INSET));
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
                let count = data.len();
                let dx = width / count.saturating_sub(1).max(1) as f32;
                let x = |i: usize| {
                    if aligned {
                        left + (i as f32 + 0.5) / count as f32 * width
                    } else {
                        left + dx * i as f32
                    }
                };
                let trend: Vec<_> = data
                    .iter()
                    .enumerate()
                    .map(|(i, pt)| Point::new(x(i), y(pt.value)))
                    .collect();
                // One trapezoid per interval. Split at zero if its sloped edge
                // crosses the baseline, so neither triangle fills the wrong side.
                let mut triangles = Vec::new();
                for pair in trend.windows(2) {
                    let (a, b) = (pair[0], pair[1]);
                    let base_a = Point::new(a.x.get(), baseline);
                    let base_b = Point::new(b.x.get(), baseline);
                    let (ay, by) = (a.y.get() - baseline, b.y.get() - baseline);
                    if (ay < 0. && by > 0.) || (ay > 0. && by < 0.) {
                        let cross = Point::new(
                            a.x.get() + (b.x.get() - a.x.get()) * (ay / (ay - by)),
                            baseline,
                        );
                        triangles.extend([[a, base_a, cross], [cross, base_b, b]]);
                    } else {
                        if ay != 0. {
                            triangles.push([a, base_a, b]);
                        }
                        if by != 0. {
                            triangles.push([base_a, base_b, b]);
                        }
                    }
                    if triangles.len() >= 32_768 {
                        p.fill_triangles(&triangles, fill);
                        triangles.clear();
                    }
                }
                p.fill_triangles(&triangles, fill);
                p.polyline(&trend, 2., ink);
            })
            .build();
        decorate(&id, plot_canvas, 320., height, decorations)
    }
}
