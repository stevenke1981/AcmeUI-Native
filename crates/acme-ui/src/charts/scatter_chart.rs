//! Scatter plot with numeric axes, optional guides, and scaled circular markers.

use super::plot::{QUARTERS, fraction, plot};
use super::series::{
    AXIS_INSET, Decorations, Domain, XLabels, axis_value, decorate, nice_ticks, tick_fractions,
};
use crate::WidgetNode;
use acmeui_core::{Point, WidgetKey};
use acmeui_widgets::{canvas, painter_bridge::theme_color};

/// A single data point in the scatter chart.
#[derive(Clone, Debug)]
pub struct ScatterPoint {
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub size: f32,
}

impl ScatterPoint {
    /// Create a new scatter data point.
    pub fn new(label: impl Into<String>, x: f32, y: f32) -> Self {
        Self {
            label: label.into(),
            x,
            y,
            size: 1.0,
        }
    }

    /// Set the visual size (marker scale).
    pub fn size(mut self, value: f32) -> Self {
        self.size = value.max(0.5);
        self
    }
}

/// Builder for a scatter chart widget.
pub struct ScatterChartBuilder<M> {
    pub id: WidgetKey,
    pub points: Vec<ScatterPoint>,
    pub width: f32,
    pub height: f32,
    pub show_grid: bool,
    /// The x and y ranges around the plot (ROADMAP 143).
    pub axis_labels: bool,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a scatter chart builder.
pub fn scatter_chart<M: Clone + 'static>(id: impl Into<WidgetKey>) -> ScatterChartBuilder<M> {
    ScatterChartBuilder {
        id: id.into(),
        points: vec![],
        width: 300.0,
        height: 200.0,
        show_grid: true,
        axis_labels: false,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> ScatterChartBuilder<M> {
    /// Add a data point.
    pub fn point(mut self, entry: ScatterPoint) -> Self {
        self.points.push(entry);
        self
    }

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

    /// Show/hide grid lines.
    pub fn show_grid(mut self, value: bool) -> Self {
        self.show_grid = value;
        self
    }

    /// Show the y range beside the plot and the x range under it, the min
    /// at the plot's left edge and the max at its right (ROADMAP 143). The
    /// chart then builds a column keyed by the chart id around its canvas,
    /// which keeps its `{id}_scatter` key.
    ///
    /// Since ROADMAP 144 the y axis has ticks of 1, 2 or 5 times a power
    /// of ten, each labelled on its own gridline, and both ranges widen to
    /// the nearest ticks. Since ROADMAP 157 the x axis has such ticks too,
    /// each labelled under its own vertical gridline; where they are closer
    /// than their text, only the ends are labelled.
    pub fn axis_labels(mut self, show: bool) -> Self {
        self.axis_labels = show;
        self
    }

    /// Build the scatter chart widget.
    pub fn build(self) -> WidgetNode<M> {
        let points: Vec<_> = self
            .points
            .into_iter()
            .filter(|p| p.x.is_finite() && p.y.is_finite())
            .collect();
        let label = if points.is_empty() {
            "Scatter — no data".into()
        } else {
            let coordinates = points
                .iter()
                .map(|p| format!("{}: ({}, {})", p.label, p.x, p.y))
                .collect::<Vec<_>>()
                .join(", ");
            format!("Scatter — {} points: {coordinates}", points.len())
        };
        let mut x_range = (f32::INFINITY, f32::NEG_INFINITY);
        let mut y_range = x_range;
        for p in &points {
            x_range = (x_range.0.min(p.x), x_range.1.max(p.x));
            y_range = (y_range.0.min(p.y), y_range.1.max(p.y));
        }
        let aligned = self.axis_labels && !points.is_empty();
        // ROADMAP 144: with axis labels, both ranges snap to ticks and the
        // gridlines follow the y ticks.
        let mut y_ticks = Vec::new();
        // ROADMAP 157: the x ticks, left to right.
        let mut x_ticks = Vec::new();
        if aligned {
            let (y, ticks) = nice_ticks(Domain {
                min: y_range.0,
                max: y_range.1,
            });
            let (x, mut xs) = nice_ticks(Domain {
                min: x_range.0,
                max: x_range.1,
            });
            xs.reverse();
            (x_range, y_range, y_ticks, x_ticks) = ((x.min, x.max), (y.min, y.max), ticks, xs);
        }
        // Vertical gridlines on the x ticks, with axis labels.
        let columns: Vec<f32> = if self.show_grid && aligned && x_range.0 < x_range.1 {
            x_ticks
                .iter()
                .map(|&t| fraction(t, x_range.0, x_range.1))
                .collect()
        } else {
            Vec::new()
        };
        let grid: Vec<f32> = match (self.show_grid, aligned) {
            (false, _) => Vec::new(),
            (true, true) => tick_fractions(
                Domain {
                    min: y_range.0,
                    max: y_range.1,
                },
                &y_ticks,
            ),
            (true, false) => QUARTERS.to_vec(),
        };
        let decorations = if points.is_empty() {
            // Nothing to label: no "inf" ranges.
            Decorations {
                axis_labels: false,
                legend: false,
                values: Vec::new(),
                x: XLabels::Slots(Vec::new()),
                entries: Vec::new(),
            }
        } else {
            Decorations {
                axis_labels: aligned,
                legend: false,
                values: y_ticks,
                x: if x_range.0 == x_range.1 {
                    XLabels::Slots(vec![axis_value(x_range.0)])
                } else {
                    XLabels::Ticks(x_ticks.iter().map(|&t| axis_value(t)).collect())
                },
                entries: Vec::new(),
            }
        };
        let (id, width, height) = (self.id.as_str().to_string(), self.width, self.height);
        let plot_canvas = canvas()
            .key(format!("{}_scatter", self.id.as_str()))
            .size(self.width, self.height)
            .accessible_label(label)
            .paint(move |p, rect, theme| {
                if !p.is_visible(rect) {
                    return;
                }
                let plot = plot(
                    p,
                    rect,
                    theme,
                    &grid,
                    &columns,
                    aligned.then_some(AXIS_INSET),
                );
                let max_radius = (plot.origin.x.get() - rect.origin.x.get())
                    .min(plot.origin.y.get() - rect.origin.y.get());
                let ink = theme_color(theme.colors.primary);
                for point in &points {
                    let x = plot.origin.x.get()
                        + plot.size.width.get() * fraction(point.x, x_range.0, x_range.1);
                    let y = plot.origin.y.get()
                        + plot.size.height.get() * (1. - fraction(point.y, y_range.0, y_range.1));
                    let radius = (3. * point.size.max(0.5)).min(max_radius);
                    let center = Point::new(x, y);
                    if (1.5..2.).contains(&point.size) {
                        p.circle_outline(
                            center,
                            radius,
                            1.5,
                            theme_color(theme.colors.surface),
                            ink,
                        );
                    } else {
                        p.circle(center, radius, ink);
                    }
                }
            })
            .build();
        decorate(&id, plot_canvas, width, height, decorations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::NodeId;
    use acmeui_layout::{LayoutEngine, WidgetLayoutContext};

    fn test_context() -> WidgetLayoutContext {
        WidgetLayoutContext {
            body_font_size: 16.0,
            body_line_height: 22.0,
            label_font_size: 14.0,
            control_height: 32.0,
            scale_factor: 1.0,
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn scatter_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = scatter_chart("sc").build();
        let ctx = test_context();
        let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
        let snapshot = LayoutEngine::new()
            .compute(&layout, (800.0, 600.0))
            .unwrap();
        let rect = snapshot.get(NodeId::new(1)).unwrap();
        assert!(rect.height > 0.0, "scatter height should be > 0");
    }

    #[test]
    fn scatter_with_points() {
        let node: WidgetNode<TestMsg> = scatter_chart("sc")
            .point(ScatterPoint::new("A", 10.0, 20.0))
            .point(ScatterPoint::new("B", 30.0, 15.0).size(2.0))
            .build();
        let WidgetNode::Canvas(c) = node else {
            panic!("expected Canvas")
        };
        assert!(c.accessible_label.unwrap().contains("2 points"));
    }

    #[test]
    fn scatter_empty_exposes_no_data() {
        let node: WidgetNode<TestMsg> = scatter_chart("sc").build();
        let WidgetNode::Canvas(c) = node else {
            panic!("expected Canvas")
        };
        assert_eq!(c.accessible_label.as_deref(), Some("Scatter — no data"));
    }

    #[test]
    fn scatter_builder_defaults() {
        let s = scatter_chart::<TestMsg>("sc");
        assert!(s.points.is_empty());
        assert!(s.show_grid);
        assert!((s.width - 300.0).abs() < f32::EPSILON);
        assert!((s.height - 200.0).abs() < f32::EPSILON);
    }

    #[test]
    fn scatter_point_size_capped() {
        let p = ScatterPoint::new("x", 1.0, 2.0).size(0.0);
        assert!((p.size - 0.5).abs() < f32::EPSILON);
    }
}
