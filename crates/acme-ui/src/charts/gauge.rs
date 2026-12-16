//! Gauge — immediate-mode semi-circular gauge rendered via [`WidgetNode::Canvas`].

use crate::WidgetNode;
use acmeui_core::{Point, WidgetKey};
use acmeui_widgets::style::Styled;
use acmeui_widgets::{canvas, column, label_with_size};

/// The dial's radius, track thickness and hub radius for a canvas `width`
/// wide (ROADMAP 218).
fn dial_geometry(width: f32) -> (f32, f32, f32) {
    let radius = (width * 0.42).max(6.0);
    let thickness = (radius * 0.22).clamp(3.0, 10.0);
    (radius, thickness, (thickness * 0.55).max(3.0))
}

/// The dial canvas's height: the arc, its half thickness above, the hub
/// below and a 2 px margin (ROADMAP 218).
fn dial_height(width: f32) -> f32 {
    let (radius, thickness, hub) = dial_geometry(width);
    (radius + thickness * 0.5 + hub + 2.0).ceil()
}
/// The value's font size (ROADMAP 218).
const VALUE_SIZE: f32 = 18.0;
use acmeui_widgets::painter_bridge::theme_color;

/// Builder for a gauge widget.
pub struct GaugeBuilder<M> {
    pub id: WidgetKey,
    pub value: f32,
    pub size: f32,
    pub label: String,
    pub max: f32,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a gauge builder.
pub fn gauge<M: Clone + 'static>(id: impl Into<WidgetKey>) -> GaugeBuilder<M> {
    GaugeBuilder {
        id: id.into(),
        value: 0.0,
        size: 120.0,
        label: String::new(),
        max: 100.0,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> GaugeBuilder<M> {
    /// Set the current value.
    pub fn value(mut self, v: f32) -> Self {
        self.value = v;
        self
    }

    /// Set the gauge diameter.
    pub fn size(mut self, v: f32) -> Self {
        self.size = v;
        self
    }

    /// Set the descriptive label.
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = l.into();
        self
    }

    /// Set the maximum value.
    pub fn max(mut self, m: f32) -> Self {
        self.max = m;
        self
    }

    /// Build the widget tree as a [`WidgetNode::Canvas`].
    pub fn build(self) -> WidgetNode<M> {
        let id_prefix = self.id.as_str().to_string();
        let ratio = (self.value / self.max.max(1.0)).clamp(0.0, 1.0);
        let pct = (ratio * 100.0).round() as u32;
        let size = self.size.max(32.0);
        let accessible = if self.label.is_empty() {
            format!("Gauge {pct}%")
        } else {
            format!("{}: {pct}%", self.label)
        };

        // ROADMAP 218: the dial is a half disc, so its canvas is only as
        // tall as the arc (`dial_height`), and the value and label are drawn
        // below it. The canvas was square, leaving a third of it empty, and
        // the value and label were only in the accessible name.
        let dial = canvas::<M>()
            .key(format!("{id_prefix}_gauge"))
            .size(size, dial_height(size))
            .accessible_label(accessible)
            .paint(move |painter, rect, theme| {
                let w = rect.size.width.get();
                let h = rect.size.height.get();
                let (radius, thickness, hub) = dial_geometry(w);
                // The hub sits on the bottom edge; `dial_height` leaves room
                // for the arc above it.
                let center =
                    Point::new(rect.origin.x.get() + w * 0.5, rect.origin.y.get() + h - hub);

                // Background semi-circular track (left PI -> top 1.5*PI -> right 2*PI).
                // ROADMAP 219: Border, as the slider's track; Muted was almost
                // the page background in the light theme.
                painter.arc_segments(
                    center,
                    radius,
                    std::f32::consts::PI,
                    std::f32::consts::PI,
                    thickness,
                    theme_color(theme.colors.border),
                    24,
                );

                // Active value arc
                if ratio > 0.0 {
                    painter.arc_segments(
                        center,
                        radius,
                        std::f32::consts::PI,
                        std::f32::consts::PI * ratio,
                        thickness,
                        theme_color(theme.colors.primary),
                        24,
                    );
                }

                // Needle pointing toward current angle
                let angle = std::f32::consts::PI + std::f32::consts::PI * ratio;
                let needle_len = (radius - thickness * 0.6).max(3.0);
                let tip = Point::new(
                    center.x.get() + needle_len * angle.cos(),
                    center.y.get() + needle_len * angle.sin(),
                );
                painter.line(center, tip, 2.0, theme_color(theme.colors.foreground));
                painter.circle(center, hub, theme_color(theme.colors.primary));
            })
            .build();
        let mut chart = column::<M>()
            .key(format!("{id_prefix}_chart"))
            // As wide as the dial, so a stretching parent does not move it.
            .w(crate::Length::Px(size))
            .gap(2.0)
            .items_center()
            .child(dial)
            .child(label_with_size(format!("{pct}%"), VALUE_SIZE));
        if !self.label.is_empty() {
            chart = chart.child(
                acmeui_widgets::label_builder::<M>(&self.label)
                    .text_color(acmeui_widgets::style::ColorToken::MutedForeground)
                    .build(),
            );
        }
        chart.build()
    }
}

impl<M: Clone + 'static> From<GaugeBuilder<M>> for WidgetNode<M> {
    fn from(b: GaugeBuilder<M>) -> Self {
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

    /// ROADMAP 218: the dial fills its short canvas: the arc and hub stay
    /// inside it, and the arc's top is within 3 px of the top edge.
    #[test]
    fn the_dial_fits_its_canvas() {
        for size in [64.0_f32, 120.0, 200.0] {
            let node: WidgetNode<Msg> = gauge("g").size(size).value(50.0).into();
            let WidgetNode::Canvas(c) = &node.children()[0] else {
                panic!("expected the dial Canvas");
            };
            let h = c.height.unwrap();
            let mut painter = Painter::new();
            c.paint_into(&mut painter, Rect::new(0.0, 0.0, size, h), &Theme::light());
            let scene = painter.finish();
            let ys: Vec<f32> = scene
                .commands()
                .iter()
                .flat_map(|cmd| match cmd {
                    DrawCommand::Mesh { triangles, .. } => {
                        triangles.iter().flatten().map(|p| p.y.get()).collect()
                    }
                    _ => vec![],
                })
                .collect();
            let (top, bottom) = ys
                .iter()
                .fold((f32::MAX, f32::MIN), |(lo, hi), y| (lo.min(*y), hi.max(*y)));
            assert!(
                top >= -0.01 && bottom <= h + 0.01,
                "{size}: {top}..{bottom} in 0..{h}"
            );
            assert!(top <= 3.0, "{size}: the arc starts {top} px down");
        }
    }

    #[test]
    fn gauge_emits_canvas_and_draws_arc_and_needle() {
        let node: WidgetNode<Msg> = gauge("load")
            .size(120.0)
            .max(100.0)
            .value(72.0)
            .label("CPU")
            .into();

        let WidgetNode::Canvas(c) = &node.children()[0] else {
            panic!("expected the dial Canvas");
        };
        assert_eq!(c.id.as_ref().map(WidgetKey::as_str), Some("load_gauge"));
        assert_eq!(c.accessible_label.as_deref(), Some("CPU: 72%"));

        let theme = Theme::dark();
        let mut painter = Painter::new();
        c.paint_into(&mut painter, Rect::new(0.0, 0.0, 120.0, 63.0), &theme);
        let scene = painter.finish();
        let [
            DrawCommand::Mesh { color: track, .. },
            DrawCommand::Mesh { color: arc, .. },
            DrawCommand::Mesh { .. },
            DrawCommand::Quad(_),
        ] = scene.commands()
        else {
            panic!(
                "expected track, arc, needle and hub: {:?}",
                scene.commands()
            );
        };
        // ROADMAP 219: the track is Border, the arc Primary.
        assert_eq!(*track, theme_color(theme.colors.border));
        assert_eq!(*arc, theme_color(theme.colors.primary));
    }
}
