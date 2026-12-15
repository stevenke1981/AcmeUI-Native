//! Clockwise pie chart with a text legend and decorative slice swatches.

use super::radial::{draw_sectors, slices};
use crate::WidgetNode;
use acmeui_core::WidgetKey;
use acmeui_theme::ThemeColor;
use acmeui_widgets::{canvas, column};

/// A single pie slice descriptor.
#[derive(Clone, Debug)]
pub struct PieSlice {
    pub label: String,
    pub value: f32,
    pub color: ThemeColor,
}

impl PieSlice {
    pub fn new(label: impl Into<String>, value: f32, color: ThemeColor) -> Self {
        Self {
            label: label.into(),
            value,
            color,
        }
    }
}

/// Builder for a pie chart widget.
pub struct PieChartBuilder<M> {
    pub id: WidgetKey,
    pub size: f32,
    pub slices: Vec<PieSlice>,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a pie chart builder.
pub fn pie_chart<M: Clone + 'static>(id: impl Into<WidgetKey>) -> PieChartBuilder<M> {
    PieChartBuilder {
        id: id.into(),
        size: 180.0,
        slices: vec![],
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> PieChartBuilder<M> {
    /// Set the chart diameter.
    pub fn size(mut self, value: f32) -> Self {
        self.size = value;
        self
    }

    /// Add a pie slice.
    pub fn slice(mut self, s: PieSlice) -> Self {
        self.slices.push(s);
        self
    }

    /// Paint finite positive slices from noon clockwise. Other values remain in
    /// the legend with zero weight.
    pub fn build(self) -> WidgetNode<M> {
        let id = self.id.as_str();
        let data = slices(
            id,
            self.slices
                .iter()
                .map(|s| (s.label.as_str(), s.value, s.color)),
        );
        let label = if data.sectors.is_empty() {
            "PieChart — no data".into()
        } else {
            format!(
                "PieChart — {} slices, total {}",
                data.sectors.len(),
                data.total_text
            )
        };
        column()
            .key(format!("{id}_chart"))
            .gap(4.)
            .child(
                canvas()
                    .key(format!("{id}_plot"))
                    .size(self.size, self.size)
                    .accessible_label(label)
                    .paint(move |p, rect, _| draw_sectors(p, rect, &data.sectors, None)),
            )
            .child(data.legend)
            .build()
    }
}
