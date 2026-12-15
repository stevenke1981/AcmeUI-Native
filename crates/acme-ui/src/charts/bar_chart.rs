//! BarChart — immediate-mode bar chart rendered via [`WidgetNode::Canvas`].
//!
//! Data (ROADMAP 134): labelled [`BarEntry`]s, named [`ChartSeries`] over
//! [`categories`](BarChartBuilder::categories), or both; the entries form the
//! first series. One series colours each bar in turn (primary, success, info,
//! warning, danger); several series group their bars by category and colour
//! them by series. Bars grow from zero, so a negative value hangs below it, and
//! a non-finite value draws no bar. The scale runs to
//! [`max_value`](BarChartBuilder::max_value) unless
//! [`value_range`](BarChartBuilder::value_range) fixes it.

use super::series::{
    AXIS_INSET, ChartSeries, Decorations, Domain, LegendEntry, XLabels, decorate, nice_ticks,
    resolve, series_color, series_legend, summary, tick_fractions,
};
use crate::WidgetNode;
use acmeui_core::{Point, Rect, RectStyle, WidgetKey};
use acmeui_widgets::canvas;
use acmeui_widgets::painter_bridge::theme_color;

/// A single bar entry in the chart.
#[derive(Clone, Debug)]
pub struct BarEntry {
    pub label: String,
    pub value: f32,
}

impl BarEntry {
    pub fn new(label: impl Into<String>, value: f32) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }
}

/// Builder for a bar chart widget.
pub struct BarChartBuilder<M> {
    pub id: WidgetKey,
    pub width: f32,
    pub height: f32,
    pub bars: Vec<BarEntry>,
    pub max_value: f32,
    /// Category labels (ROADMAP 134).
    pub categories: Vec<String>,
    /// Named series, drawn after the bars' series (ROADMAP 134).
    pub series: Vec<ChartSeries>,
    /// A fixed `(min, max)` scale; `None` runs from zero, or the lowest
    /// negative value, to `max_value` (ROADMAP 134).
    pub value_range: Option<(f32, f32)>,
    /// Value-axis and category labels around the plot (ROADMAP 138).
    pub axis_labels: bool,
    /// A legend under the plot (ROADMAP 138).
    pub legend: bool,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a bar chart builder.
pub fn bar_chart<M: Clone + 'static>(id: impl Into<WidgetKey>) -> BarChartBuilder<M> {
    BarChartBuilder {
        id: id.into(),
        width: 320.0,
        height: 200.0,
        bars: vec![],
        max_value: 100.0,
        categories: vec![],
        series: vec![],
        value_range: None,
        axis_labels: false,
        legend: false,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> BarChartBuilder<M> {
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

    /// Add a bar entry.
    pub fn bar(mut self, entry: BarEntry) -> Self {
        self.bars.push(entry);
        self
    }

    /// Add bar entries in order.
    pub fn bars(mut self, entries: impl IntoIterator<Item = BarEntry>) -> Self {
        self.bars.extend(entries);
        self
    }

    /// Set the category labels; they default to the bars' labels.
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

    /// Set the maximum value for scaling.
    pub fn max_value(mut self, value: f32) -> Self {
        self.max_value = value;
        self
    }

    /// Build the widget tree: a [`WidgetNode::Canvas`] drawing proportional
    /// bars, or a column around it when axis labels or a legend are on
    /// (ROADMAP 138). A one-series legend names each category in its colour;
    /// a several-series legend names each series.
    pub fn build(self) -> WidgetNode<M> {
        let id_prefix = self.id.as_str().to_string();
        let entries = self.bars.into_iter().map(|b| (b.label, b.value)).collect();
        let (categories, series) = resolve(entries, self.categories, self.series);
        let count = categories.len();
        let fitted = Domain::fit(
            series.iter().flat_map(|s| s.values.iter().copied()),
            Some(self.max_value),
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
        let width = self.width.max(40.0);
        let height = self.height.max(40.0);
        let accessible = summary("Bar chart", "bar", count, &series);
        let (axis_labels, show_legend) = (self.axis_labels, self.legend);
        let aligned = axis_labels;
        let legend = if series.len() == 1 {
            categories
                .iter()
                .enumerate()
                .map(|(i, name)| LegendEntry {
                    color: i,
                    name: name.clone(),
                })
                .collect()
        } else {
            series_legend(&series)
        };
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
                let bg = theme_color(theme.colors.surface);
                let border = theme_color(theme.colors.border);
                painter.rect(
                    rect,
                    RectStyle::solid(bg)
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

                // ROADMAP 144: with axis labels, a gridline per tick.
                if aligned {
                    for &fraction in &grid {
                        let gy = top + inner_h * fraction;
                        painter.line(
                            Point::new(left, gy),
                            Point::new(left + inner_w, gy),
                            1.0,
                            theme_color(theme.colors.border.with_alpha(0.45)),
                        );
                    }
                }

                // Baseline axis, at zero.
                let zero = bottom - domain.ratio(0.0) * inner_h;
                painter.line(
                    Point::new(left, zero),
                    Point::new(left + inner_w, zero),
                    1.0,
                    border,
                );

                if count == 0 || series.is_empty() {
                    return;
                }

                let groups = series.len();
                let slot_w = inner_w / count as f32;
                let gap = (slot_w * 0.25).min(theme.spacing.px2);
                let group_w = (slot_w - gap).max(2.0);
                let bar_w = (group_w / groups as f32).max(1.0);

                for i in 0..count {
                    let group_x = left + i as f32 * slot_w + (slot_w - group_w) * 0.5;
                    for (j, s) in series.iter().enumerate() {
                        let Some(&value) = s.values.get(i).filter(|v| v.is_finite()) else {
                            continue;
                        };
                        let end = bottom - domain.ratio(value) * inner_h;
                        let mut bar_h = (end - zero).abs();
                        if value != 0.0 {
                            bar_h = bar_h.max(2.0);
                        }
                        if bar_h <= 0.0 {
                            continue;
                        }
                        let by = if value >= 0.0 { zero - bar_h } else { zero };
                        let bx = if groups == 1 {
                            left + i as f32 * slot_w + (slot_w - bar_w) * 0.5
                        } else {
                            group_x + j as f32 * bar_w
                        };
                        let fill =
                            theme_color(series_color(theme, if groups == 1 { i } else { j }));
                        painter.rounded_rect(
                            Rect::new(bx, by, bar_w, bar_h),
                            theme.radii.sm.min(bar_w * 0.5),
                            fill,
                        );
                    }
                }
            })
            .build();
        decorate(&id_prefix, plot, width, height, decorations)
    }
}

impl<M: Clone + 'static> From<BarChartBuilder<M>> for WidgetNode<M> {
    fn from(b: BarChartBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::{DrawCommand, Painter};
    use acmeui_theme::Theme;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn bar_chart_emits_canvas_and_draws_bars() {
        let node: WidgetNode<Msg> = bar_chart("sales")
            .height(160.0)
            .max_value(100.0)
            .bar(BarEntry::new("Q1", 40.0))
            .bar(BarEntry::new("Q2", 80.0))
            .bar(BarEntry::new("Q3", 60.0))
            .into();

        let WidgetNode::Canvas(c) = &node else {
            panic!("expected Canvas");
        };
        assert_eq!(c.id.as_ref().map(WidgetKey::as_str), Some("sales_chart"));

        let theme = Theme::dark();
        let mut painter = Painter::new();
        c.paint_into(&mut painter, Rect::new(0.0, 0.0, 320.0, 160.0), &theme);
        let scene = painter.finish();
        let quads = scene
            .commands()
            .iter()
            .filter(|cmd| matches!(cmd, DrawCommand::Quad(_)))
            .count();
        // Surface bg + baseline + 3 bars = >= 5 quads
        assert!(quads >= 5, "expected at least 5 quads, got {quads}");
    }
}
