//! LineChart — immediate-mode line chart rendered via [`WidgetNode::Canvas`].
//!
//! Data (ROADMAP 134): labelled [`ChartPoint`]s, named [`ChartSeries`] over
//! [`categories`](LineChartBuilder::categories), or both; the points form the
//! first series. Each series takes the next palette colour (primary, success,
//! info, warning, danger). Negative values fall below a zero line, a
//! non-finite value breaks the line, and
//! [`value_range`](LineChartBuilder::value_range) fixes the scale.

use super::series::{
    AXIS_INSET, ChartSeries, Decorations, Domain, XLabels, decorate, nice_ticks, resolve,
    series_color, series_legend, summary, tick_fractions,
};
use crate::WidgetNode;
use acmeui_core::{Point, RectStyle, WidgetKey};
use acmeui_widgets::canvas;
use acmeui_widgets::painter_bridge::theme_color;

/// A single data point on the line chart.
#[derive(Clone, Debug)]
pub struct ChartPoint {
    pub label: String,
    pub value: f32,
}

impl ChartPoint {
    pub fn new(label: impl Into<String>, value: f32) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }
}

/// Builder for a line chart widget.
pub struct LineChartBuilder<M> {
    pub id: WidgetKey,
    pub width: f32,
    pub height: f32,
    pub data: Vec<ChartPoint>,
    pub show_dots: bool,
    /// Category labels along the x axis (ROADMAP 134).
    pub categories: Vec<String>,
    /// Named series, drawn after the points' series (ROADMAP 134).
    pub series: Vec<ChartSeries>,
    /// A fixed `(min, max)` scale; `None` fits the data (ROADMAP 134).
    pub value_range: Option<(f32, f32)>,
    /// Value-axis and category labels around the plot (ROADMAP 138).
    pub axis_labels: bool,
    /// A legend under the plot (ROADMAP 138).
    pub legend: bool,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a line chart builder.
pub fn line_chart<M: Clone + 'static>(id: impl Into<WidgetKey>) -> LineChartBuilder<M> {
    LineChartBuilder {
        id: id.into(),
        width: 320.0,
        height: 200.0,
        data: vec![],
        show_dots: true,
        categories: vec![],
        series: vec![],
        value_range: None,
        axis_labels: false,
        legend: false,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> LineChartBuilder<M> {
    /// Set the chart width.
    pub fn width(mut self, value: f32) -> Self {
        self.width = value;
        self
    }

    /// Set the chart height.
    pub fn height(mut self, value: f32) -> Self {
        self.height = value;
        self
    }

    /// Add a data point.
    pub fn point(mut self, pt: ChartPoint) -> Self {
        self.data.push(pt);
        self
    }

    /// Add data points in order.
    pub fn points(mut self, points: impl IntoIterator<Item = ChartPoint>) -> Self {
        self.data.extend(points);
        self
    }

    /// Set the category labels; they default to the points' labels.
    pub fn categories(mut self, labels: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.categories = labels.into_iter().map(Into::into).collect();
        self
    }

    /// Add a named series, one value per category.
    pub fn series(mut self, series: ChartSeries) -> Self {
        self.series.push(series);
        self
    }

    /// Fix the scale to `min..max`; an empty or non-finite range is ignored.
    pub fn value_range(mut self, min: f32, max: f32) -> Self {
        self.value_range = Some((min, max));
        self
    }

    /// Show the value range beside the plot and the category labels under
    /// it (ROADMAP 138). The chart then builds a column around its canvas,
    /// keyed by the chart id; the canvas keeps its `{id}_chart` key.
    ///
    /// Since ROADMAP 144 the value axis has ticks of 1, 2 or 5 times a power
    /// of ten, each labelled on its own gridline, and the range widens to
    /// the nearest ticks; a range set with `value_range` is kept as given.
    pub fn axis_labels(mut self, show: bool) -> Self {
        self.axis_labels = show;
        self
    }

    /// Show a legend under the plot (ROADMAP 138); see [`Self::axis_labels`]
    /// for the resulting tree.
    pub fn legend(mut self, show: bool) -> Self {
        self.legend = show;
        self
    }

    /// Toggle dot rendering.
    pub fn show_dots(mut self, show: bool) -> Self {
        self.show_dots = show;
        self
    }

    /// Build the widget tree: a [`WidgetNode::Canvas`], or a column around it
    /// when axis labels or a legend are on (ROADMAP 138).
    pub fn build(self) -> WidgetNode<M> {
        let id_prefix = self.id.as_str().to_string();
        let entries = self.data.into_iter().map(|p| (p.label, p.value)).collect();
        let (categories, series) = resolve(entries, self.categories, self.series);
        let count = categories.len();
        let fitted = Domain::fit(
            series.iter().flat_map(|s| s.values.iter().copied()),
            None,
            self.value_range,
        );
        // ROADMAP 144: with axis labels, a range snapped to ticks, unless the
        // caller fixed the range.
        let (domain, ticks) = if self.axis_labels && self.value_range.is_none() {
            nice_ticks(fitted)
        } else {
            (fitted, vec![fitted.max, fitted.min])
        };
        let grid = tick_fractions(domain, &ticks);
        let show_dots = self.show_dots;
        let width = self.width.max(40.0);
        let height = self.height.max(40.0);
        let accessible = summary("Line chart", "point", count, &series);
        let (axis_labels, show_legend) = (self.axis_labels, self.legend);
        // With category labels, points sit at the centres of equal slots so
        // each label is under its point.
        let aligned = axis_labels;
        let legend = series_legend(&series);
        let decorations = Decorations {
            axis_labels,
            legend: show_legend,
            values: ticks,
            x: XLabels::Slots(categories.clone()),
            entries: legend,
        };

        let plot = canvas::<M>()
            .key(format!("{id_prefix}_chart"))
            .size(width, height)
            .accessible_label(accessible)
            .paint(move |painter, rect, theme| {
                let surface = theme_color(theme.colors.surface);
                let border = theme_color(theme.colors.border);
                painter.rect(
                    rect,
                    RectStyle::solid(surface)
                        .radius(theme.radii.md)
                        .border(1.0, border),
                );

                let pad = theme.spacing.px3;
                let pad_x = if aligned { AXIS_INSET } else { pad };
                let pad_y = if aligned { AXIS_INSET } else { pad };
                let inner_w = (rect.size.width.get() - pad_x * 2.0).max(1.0);
                let inner_h = (rect.size.height.get() - pad_y * 2.0).max(1.0);
                let left = rect.origin.x.get() + pad_x;
                let top = rect.origin.y.get() + pad_y;
                let bottom = top + inner_h;

                // Y and X axis lines + mid gridline
                painter.line(Point::new(left, top), Point::new(left, bottom), 1.0, border);
                painter.line(
                    Point::new(left, bottom),
                    Point::new(left + inner_w, bottom),
                    1.0,
                    border,
                );
                // A mid gridline, or with axis labels one per tick
                // (ROADMAP 144).
                let guides: &[f32] = if aligned { &grid } else { &[0.5] };
                for &fraction in guides {
                    let gy = top + inner_h * fraction;
                    painter.line(
                        Point::new(left, gy),
                        Point::new(left + inner_w, gy),
                        1.0,
                        theme_color(theme.colors.border.with_alpha(0.45)),
                    );
                }

                if domain.min < 0.0 {
                    let zero = bottom - domain.ratio(0.0) * inner_h;
                    painter.line(
                        Point::new(left, zero),
                        Point::new(left + inner_w, zero),
                        1.0,
                        border,
                    );
                }

                if count == 0 {
                    return;
                }
                let denom = (count - 1).max(1) as f32;
                let x = |i: usize| {
                    if aligned {
                        left + (i as f32 + 0.5) / count as f32 * inner_w
                    } else if count == 1 {
                        left + inner_w * 0.5
                    } else {
                        left + (i as f32 / denom) * inner_w
                    }
                };

                for (index, s) in series.iter().enumerate() {
                    let color = theme_color(series_color(theme, index));
                    // Runs of finite values; a missing value breaks the line.
                    let mut runs: Vec<Vec<Point<acmeui_core::Logical>>> = vec![vec![]];
                    for (i, &value) in s.values.iter().enumerate() {
                        if value.is_finite() {
                            let y = bottom - domain.ratio(value) * inner_h;
                            runs.last_mut().expect("a run").push(Point::new(x(i), y));
                        } else if !runs.last().expect("a run").is_empty() {
                            runs.push(vec![]);
                        }
                    }
                    for run in &runs {
                        if run.len() >= 2 {
                            painter.polyline(run, 2.0, color);
                        } else if let [only] = run.as_slice()
                            && !show_dots
                        {
                            // A lone value still shows without dots.
                            painter.circle(*only, 2.0, color);
                        }
                    }
                    if show_dots {
                        for &pt in runs.iter().flatten() {
                            painter.circle(pt, 4.0, color);
                            painter.circle(pt, 2.0, surface);
                        }
                    }
                }
            })
            .build();
        decorate(&id_prefix, plot, width, height, decorations)
    }
}

impl<M: Clone + 'static> From<LineChartBuilder<M>> for WidgetNode<M> {
    fn from(b: LineChartBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::{DrawCommand, Painter, Rect};
    use acmeui_theme::Theme;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn line_chart_emits_canvas_and_draws_axes_polyline_and_dots() {
        let node: WidgetNode<Msg> = line_chart("latency")
            .height(180.0)
            .point(ChartPoint::new("Mon", 20.0))
            .point(ChartPoint::new("Tue", 60.0))
            .point(ChartPoint::new("Wed", 45.0))
            .show_dots(true)
            .into();

        let WidgetNode::Canvas(c) = &node else {
            panic!("expected Canvas");
        };
        assert_eq!(c.id.as_ref().map(WidgetKey::as_str), Some("latency_chart"));

        let theme = Theme::dark();
        let mut painter = Painter::new();
        c.paint_into(&mut painter, Rect::new(0.0, 0.0, 320.0, 180.0), &theme);
        let scene = painter.finish();
        let quads = scene
            .commands()
            .iter()
            .filter(|cmd| matches!(cmd, DrawCommand::Quad(_)))
            .count();
        // Background, three axes/guides, and paired circles for three dots.
        assert_eq!(quads, 10);
        assert!(matches!(scene.commands()[4], DrawCommand::Mesh { .. }));
    }
}
