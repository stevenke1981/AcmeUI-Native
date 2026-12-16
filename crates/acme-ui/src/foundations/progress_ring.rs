//! ProgressRing — circular/radial progress indicator.
//! Absorbs gpui-component's circular progress strength (complements linear progress).

use crate::WidgetNode;
use acmeui_core::{Point, WidgetKey};
use acmeui_widgets::painter_bridge::theme_color;
use acmeui_widgets::style::Styled;
use acmeui_widgets::{canvas, column, label_with_size, stack};

/// Builder for a circular progress ring.
pub struct ProgressRingBuilder<M> {
    pub id: WidgetKey,
    pub value: f32,
    pub size: f32,
    pub show_label: bool,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a progress ring builder.
pub fn progress_ring<M: Clone + 'static>(value: f32) -> ProgressRingBuilder<M> {
    ProgressRingBuilder {
        id: WidgetKey::from("progress_ring"),
        value: value.clamp(0.0, 100.0),
        size: 48.0,
        show_label: true,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> ProgressRingBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn size(mut self, value: f32) -> Self {
        self.size = value;
        self
    }

    pub fn show_label(mut self, value: bool) -> Self {
        self.show_label = value;
        self
    }
}

/// The percentage's font size for a ring `ring_size` across (ROADMAP 219).
fn label_size(ring_size: f32) -> f32 {
    (ring_size * 0.25).clamp(10.0, 24.0)
}

impl<M: Clone + 'static> From<ProgressRingBuilder<M>> for WidgetNode<M> {
    fn from(b: ProgressRingBuilder<M>) -> Self {
        let ratio = (b.value / 100.0).clamp(0.0, 1.0);
        let pct = (ratio * 100.0).round() as u32;
        let ring_size = b.size.max(8.0);
        let id_str = b.id.as_str().to_string();

        let ring_canvas = canvas::<M>()
            .key(format!("{id_str}_ring"))
            .size(ring_size, ring_size)
            .accessible_label(format!("Progress {pct}%"))
            .paint(move |painter, rect, theme| {
                let w = rect.size.width.get();
                let h = rect.size.height.get();
                let center =
                    Point::new(rect.origin.x.get() + w * 0.5, rect.origin.y.get() + h * 0.5);
                let outer_r = (w.min(h) * 0.5 - 2.0).max(2.0);
                let thickness = (outer_r * 0.22).clamp(2.0, 8.0);
                let arc_r = (outer_r - thickness * 0.5).max(1.0);

                // ROADMAP 219: the track is Border, as the slider's; Muted was
                // almost the page background in the light theme.
                painter.ring(center, outer_r, thickness, theme_color(theme.colors.border));
                if ratio > 0.0 {
                    painter.arc_segments(
                        center,
                        arc_r,
                        -std::f32::consts::FRAC_PI_2,
                        std::f32::consts::TAU * ratio,
                        thickness,
                        theme_color(theme.colors.primary),
                        32,
                    );
                }
            });

        let mut root = stack::<M>().key(b.id).size(ring_size, ring_size);
        root = root.child(ring_canvas);
        if b.show_label {
            // ROADMAP 219: the percentage is centred in the ring, in a
            // column of the ring's size (a stack places children at its
            // origin, so the label sat on the ring's top-left), and scales
            // with the ring so "100%" fits inside it.
            root = root.child(
                column::<M>()
                    .key(format!("{id_str}_label"))
                    .size(ring_size, ring_size)
                    .items_center()
                    .justify_center()
                    .child(label_with_size(format!("{pct}%"), label_size(ring_size))),
            );
        }
        root.build()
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
    fn progress_ring_produces_stack() {
        let node: WidgetNode<Msg> = progress_ring(50.0).into();
        assert!(matches!(node, WidgetNode::Stack(_)));
    }

    #[test]
    fn progress_ring_with_label() {
        let node: WidgetNode<Msg> = progress_ring(75.0).into();
        let WidgetNode::Stack(s) = &node else {
            panic!("expected Stack");
        };
        assert_eq!(s.children.len(), 2);
        assert!(matches!(s.children[0], WidgetNode::Canvas(_)));
        // ROADMAP 219: the percentage is centred in a column of the ring's
        // size, at a quarter of the ring's size.
        let WidgetNode::Column(c) = &s.children[1] else {
            panic!("expected the label column");
        };
        assert_eq!(
            c.key.as_ref().map(WidgetKey::as_str),
            Some("progress_ring_label")
        );
        assert_eq!((c.width, c.height), (Some(48.0), Some(48.0)));
        assert_eq!(c.style.align_items, Some(crate::AlignItems::Center));
        assert_eq!(c.style.justify_content, Some(crate::JustifyContent::Center));
        let [WidgetNode::Label(l)] = c.children.as_slice() else {
            panic!("expected the percentage label");
        };
        assert_eq!((l.text.as_str(), l.font_size), ("75%", Some(12.0)));
        assert_eq!(label_size(200.0), 24.0);
        assert_eq!(label_size(20.0), 10.0);
    }

    #[test]
    fn progress_ring_value_clamped() {
        let b = progress_ring::<Msg>(150.0);
        assert_eq!(b.value, 100.0);
    }

    #[test]
    fn progress_ring_no_label() {
        let node: WidgetNode<Msg> = progress_ring(50.0).show_label(false).into();
        let WidgetNode::Stack(s) = &node else {
            panic!("expected Stack");
        };
        assert_eq!(s.children.len(), 1);
        assert!(matches!(s.children[0], WidgetNode::Canvas(_)));
    }

    #[test]
    fn progress_ring_canvas_paints_track_and_arc_commands() {
        let node: WidgetNode<Msg> = progress_ring(60.0).into();
        let WidgetNode::Stack(s) = &node else {
            panic!("expected Stack");
        };
        let WidgetNode::Canvas(c) = &s.children[0] else {
            panic!("expected Canvas child");
        };
        for theme in [Theme::light(), Theme::dark()] {
            let mut painter = Painter::new();
            c.paint_into(&mut painter, Rect::new(0.0, 0.0, 48.0, 48.0), &theme);
            let scene = painter.finish();
            let [DrawCommand::Quad(track), DrawCommand::Mesh { color, .. }] = scene.commands()
            else {
                panic!("expected track and arc: {:?}", scene.commands());
            };
            // ROADMAP 219: the track is Border, the arc Primary.
            assert_eq!(track.border_color, theme_color(theme.colors.border));
            assert_eq!(*color, theme_color(theme.colors.primary));
        }
    }
}
