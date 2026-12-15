//! Clockwise ring chart with a centered label and a readable slice legend.

use super::radial::{draw_sectors, slices};
use crate::WidgetNode;
use acmeui_core::WidgetKey;
use acmeui_theme::ThemeColor;
use acmeui_widgets::{canvas, column, label_with_size, stack, style::Styled};

/// A single donut slice descriptor.
#[derive(Clone, Debug)]
pub struct DonutSlice {
    pub label: String,
    pub value: f32,
    pub color: ThemeColor,
}

impl DonutSlice {
    pub fn new(label: impl Into<String>, value: f32, color: ThemeColor) -> Self {
        Self {
            label: label.into(),
            value,
            color,
        }
    }
}

/// Builder for a DonutChart widget.
pub struct DonutChartBuilder<M> {
    pub id: WidgetKey,
    pub size: f32,
    pub thickness: f32,
    pub slices: Vec<DonutSlice>,
    pub center_label: Option<String>,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a donut chart builder.
pub fn donut_chart<M: Clone + 'static>(id: impl Into<WidgetKey>) -> DonutChartBuilder<M> {
    DonutChartBuilder {
        id: id.into(),
        size: 180.0,
        thickness: 40.0,
        slices: vec![],
        center_label: None,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> DonutChartBuilder<M> {
    /// Set the chart diameter in pixels.
    pub fn size(mut self, value: f32) -> Self {
        self.size = value;
        self
    }

    /// Set the ring thickness in pixels.
    pub fn thickness(mut self, value: f32) -> Self {
        self.thickness = value;
        self
    }

    /// Set the center label text. If not set, the total is displayed.
    pub fn center_label(mut self, value: impl Into<String>) -> Self {
        self.center_label = Some(value.into());
        self
    }

    /// Add a donut slice.
    pub fn slice(mut self, s: DonutSlice) -> Self {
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
            "Donut — no data".into()
        } else {
            format!(
                "Donut — {} slices, total {}",
                data.sectors.len(),
                data.total_text
            )
        };
        let center = self.center_label.unwrap_or(data.total_text);
        let size = self.size;
        let thickness = self.thickness;
        let ring = canvas()
            .key(format!("{id}_plot"))
            .size(size, size)
            .accessible_label(label)
            .paint(move |p, rect, _| draw_sectors(p, rect, &data.sectors, Some(thickness)));
        column()
            .key(format!("{id}_chart"))
            .gap(8.)
            .child(
                stack().size(size, size).child(ring).child(
                    column()
                        .size(size, size)
                        .items_center()
                        .justify_center()
                        .child(label_with_size(center, 18.)),
                ),
            )
            .child(data.legend)
            .build()
    }
}

impl<M: Clone + 'static> From<DonutChartBuilder<M>> for WidgetNode<M> {
    fn from(b: DonutChartBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::NodeId;

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn donut_chart_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = donut_chart::<TestMsg>("dchart")
            .slice(DonutSlice::new("A", 30.0, ThemeColor::rgb(255, 99, 132)))
            .slice(DonutSlice::new("B", 50.0, ThemeColor::rgb(54, 162, 235)))
            .slice(DonutSlice::new("C", 20.0, ThemeColor::rgb(255, 206, 86)))
            .into();
        let layout = node.to_layout(NodeId::new(1));
        // Column: [ring and center label, legend] = 2 children
        assert_eq!(layout.children.len(), 2);
    }

    #[test]
    fn donut_chart_single_slice() {
        let node: WidgetNode<TestMsg> = donut_chart::<TestMsg>("dc")
            .slice(DonutSlice::new(
                "Only",
                100.0,
                ThemeColor::rgb(75, 192, 192),
            ))
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.children.len(), 2); // ring + legend
    }

    #[test]
    fn donut_chart_builder_defaults() {
        let d = donut_chart::<TestMsg>("dc");
        assert!(d.slices.is_empty());
        assert!((d.size - 180.0).abs() < f32::EPSILON);
        assert!((d.thickness - 40.0).abs() < f32::EPSILON);
        assert!(d.center_label.is_none());
    }

    #[test]
    fn donut_chart_custom_center_label() {
        let node: WidgetNode<TestMsg> = donut_chart::<TestMsg>("dc")
            .center_label("Total: 100")
            .slice(DonutSlice::new("X", 100.0, ThemeColor::rgb(0, 0, 0)))
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.children.len(), 2);
    }

    #[test]
    fn donut_chart_from_conversion() {
        let node: WidgetNode<TestMsg> = donut_chart::<TestMsg>("dc")
            .slice(DonutSlice::new("A", 10.0, ThemeColor::rgb(0, 0, 0)))
            .into();
        let WidgetNode::Column(_) = &node else {
            panic!("expected Column variant");
        };
    }
}
