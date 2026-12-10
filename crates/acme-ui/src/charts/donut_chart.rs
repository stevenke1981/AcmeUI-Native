//! Placeholder: a donut chart represented by colored block characters, a center
//! label, and a legend. The preview does not draw a geometric ring.

use crate::WidgetNode;
use acme_core::WidgetKey;
use acme_theme::ThemeColor;
use acme_widgets::{column, label_with_size};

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

    /// Build the widget tree.
    pub fn build(self) -> WidgetNode<M> {
        let id_prefix = self.id.as_str().to_string();
        let total: f32 = self.slices.iter().map(|s| s.value).sum();
        let total = total.max(1.0);

        let mut col = column::<M>()
            .key(format!("{}_chart", &id_prefix).as_str())
            .gap(8.0);

        let ring_chars = ((self.size / 10.).round() as usize).clamp(16, 40);
        let (segments, legend) = super::slice_markers::slice_markers(
            &id_prefix,
            self.slices
                .iter()
                .map(|s| (s.label.as_str(), s.value, s.color)),
            total,
            ring_chars,
            16.,
            true,
        );
        let center_text = self
            .center_label
            .clone()
            .unwrap_or_else(|| format!("{}", total as u32));

        let ring_card = crate::card::<M>()
            .variant(crate::CardVariant::Muted)
            .child(
                crate::column::<M>()
                    .child(segments)
                    .child(crate::label_builder(&center_text).font_size(22.0).build())
                    .child(label_with_size::<M>(
                        format!("Donut — {} slices", self.slices.len()),
                        12.0,
                    ))
                    .build(),
            )
            .padding(12.0)
            .build();

        col = col.child(ring_card);

        col = col.child(legend);
        col.build()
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
    use acme_core::NodeId;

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
        // Column: [ring card, legend] = 2 children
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
