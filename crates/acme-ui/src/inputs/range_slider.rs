//! RangeSlider input component — dual-handle slider for selecting a range.
//!
//! Renders as a Column with:
//! - a drawn full-width track with a fill between two thumbs (ROADMAP 162)
//! - optional labels showing "low_value - high_value"

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

/// Builder for a RangeSlider component.
pub struct RangeSliderBuilder<M> {
    pub id: WidgetKey,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub low_value: f64,
    pub high_value: f64,
    pub disabled: bool,
    pub size: crate::ControlSize,
    pub show_labels: bool,
    pub on_change: Option<M>,
    /// See [`Self::on_value`].
    pub on_value: Option<fn(f64, f64) -> M>,
}

/// Create a new RangeSlider builder.
///
/// Defaults: min=0, max=100, step=1, low_value=25, high_value=75.
pub fn range_slider<M: Clone + 'static>(id: impl Into<WidgetKey>) -> RangeSliderBuilder<M> {
    RangeSliderBuilder {
        id: id.into(),
        min: 0.0,
        max: 100.0,
        step: 1.0,
        low_value: 25.0,
        high_value: 75.0,
        disabled: false,
        size: crate::ControlSize::Md,
        show_labels: false,
        on_change: None,
        on_value: None,
    }
}

impl<M: Clone + 'static> RangeSliderBuilder<M> {
    /// Set the minimum value (default 0).
    pub fn min(mut self, v: f64) -> Self {
        self.min = v;
        self
    }

    /// Set the maximum value (default 100).
    pub fn max(mut self, v: f64) -> Self {
        self.max = v;
        self
    }

    /// Set the step increment (default 1).
    pub fn step(mut self, v: f64) -> Self {
        self.step = v;
        self
    }

    /// Set the low (left) handle value.
    pub fn low_value(mut self, v: f64) -> Self {
        self.low_value = v;
        self
    }

    /// Set the high (right) handle value.
    pub fn high_value(mut self, v: f64) -> Self {
        self.high_value = v;
        self
    }

    /// Set whether the slider is disabled.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// Set the slider track size.
    pub fn size(mut self, value: crate::ControlSize) -> Self {
        self.size = value;
        self
    }

    /// Show or hide the min/max/current value labels.
    pub fn show_labels(mut self, value: bool) -> Self {
        self.show_labels = value;
        self
    }

    /// Set the message dispatched when the range changes.
    pub fn on_change(mut self, msg: M) -> Self {
        self.on_change = Some(msg);
        self
    }

    /// Send `f(low, high)` when the track is pressed and while a thumb is
    /// dragged (ROADMAP 237). The thumb nearest the press moves, rounded to
    /// `step`, up to the other one, and stays the one that moves until the
    /// button is released. It takes the place of `on_change`, and may
    /// repeat a value.
    pub fn on_value(mut self, f: fn(f64, f64) -> M) -> Self {
        self.on_value = Some(f);
        self
    }
}

impl<M: Clone + 'static> From<RangeSliderBuilder<M>> for WidgetNode<M> {
    fn from(b: RangeSliderBuilder<M>) -> Self {
        // ROADMAP 162: a drawn track with a Primary fill between two thumbs
        // placed by `min` and `max`. It was built from cards holding empty
        // labels, which drew nothing, and min, max and disabled were unused.
        let (mut min, mut max) = (b.min, b.max);
        if !(max - min).is_finite() {
            (min, max) = (0.0, 100.0);
        }
        if min > max {
            std::mem::swap(&mut min, &mut max);
        }
        let clamp = |v: f64| {
            if v.is_finite() {
                v.clamp(min, max)
            } else {
                min
            }
        };
        let (mut low, mut high) = (clamp(b.low_value), clamp(b.high_value));
        if low > high {
            std::mem::swap(&mut low, &mut high);
        }
        let ratio = |v: f64| {
            if max > min {
                ((v - min) / (max - min)) as f32
            } else {
                0.0
            }
        };
        let track_h = match b.size {
            crate::ControlSize::Xs | crate::ControlSize::Sm => 4.0,
            crate::ControlSize::Lg | crate::ControlSize::Xl => 8.0,
            crate::ControlSize::Md => 6.0,
        };
        let mut track = crate::inputs::slider::track_canvas::<M>(
            (ratio(low), ratio(high)),
            vec![ratio(low), ratio(high)],
            track_h,
            b.disabled,
            format!("Range — {low} to {high} ({min} to {max})"),
        );
        if let Some(f) = b.on_value.filter(|_| !b.disabled) {
            let step = if b.step.is_finite() && b.step > 0.0 {
                b.step
            } else {
                1.0
            };
            track = track.on_pointer(move |p| {
                let at = |x: f32| {
                    let ratio = crate::inputs::slider::track_ratio(x, p.size[0]);
                    min + (max - min) * f64::from(ratio)
                };
                // `low` and `high` are those of the press during its whole
                // drag, so the press alone decides which thumb moves. Two
                // thumbs in one place part towards the pointer.
                let (now, start) = (at(p.position[0]), at(p.start[0]));
                let moves_high = if low == high {
                    now > low
                } else {
                    (start - high).abs() < (start - low).abs()
                };
                let snapped = (((now - min) / step).round() * step + min).clamp(min, max);
                if moves_high {
                    f(low, snapped.max(low))
                } else {
                    f(snapped.min(high), high)
                }
            });
        } else if let Some(msg) = b.on_change.filter(|_| !b.disabled) {
            track = track.on_click(msg);
        }
        let track = track.build();

        let mut col = column::<M>().key(b.id).gap(4.0).child(track);

        // Optional labels showing "low - high"
        if b.show_labels {
            let label_text = format!("{low} - {high}");
            col = col.child(label::<M>(label_text));
        }

        col.build()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::NodeId;
    use acmeui_layout::{LayoutKind, Length};

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {
        RangeChanged,
    }

    #[test]
    fn range_slider_builder_defaults() {
        let rs = range_slider::<TestMsg>("rs");
        assert_eq!(rs.min, 0.0);
        assert_eq!(rs.max, 100.0);
        assert_eq!(rs.step, 1.0);
        assert_eq!(rs.low_value, 25.0);
        assert_eq!(rs.high_value, 75.0);
        assert!(!rs.disabled);
        assert!(!rs.show_labels);
        assert!(rs.on_change.is_none());
    }

    #[test]
    fn range_slider_custom_values() {
        let rs = range_slider::<TestMsg>("rs")
            .min(0.0)
            .max(50.0)
            .step(0.5)
            .low_value(10.0)
            .high_value(40.0)
            .show_labels(true)
            .on_change(TestMsg::RangeChanged);
        assert_eq!(rs.min, 0.0);
        assert_eq!(rs.max, 50.0);
        assert_eq!(rs.step, 0.5);
        assert_eq!(rs.low_value, 10.0);
        assert_eq!(rs.high_value, 40.0);
        assert!(rs.show_labels);
        assert!(rs.on_change.is_some());
    }

    #[test]
    fn range_slider_produces_column_with_track_and_labels() {
        let node: WidgetNode<TestMsg> = range_slider("rs")
            .low_value(20.0)
            .high_value(80.0)
            .show_labels(true)
            .into();
        let WidgetNode::Column(c) = &node else {
            panic!("expected Column variant");
        };
        // Track stack + label row = 2 children
        assert_eq!(c.children.len(), 2);
        // First child is the track canvas (ROADMAP 162)
        assert!(matches!(&c.children[0], WidgetNode::Canvas(_)));
        // Second child is a Label (the value text)
        let WidgetNode::Label(l) = &c.children[1] else {
            panic!("expected Label for value display");
        };
        assert_eq!(l.text, "20 - 80");
    }

    #[test]
    fn range_slider_hides_labels_when_disabled() {
        let node: WidgetNode<TestMsg> = range_slider("rs")
            .low_value(10.0)
            .high_value(90.0)
            .show_labels(false)
            .into();
        let WidgetNode::Column(c) = &node else {
            panic!("expected Column variant");
        };
        // Only the track stack, no label
        assert_eq!(c.children.len(), 1);
    }

    #[test]
    fn range_slider_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = range_slider("rs")
            .low_value(10.0)
            .high_value(90.0)
            .show_labels(true)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        // Stack child (track) + label leaf = 2 children
        assert_eq!(layout.children.len(), 2);
        // The track is a full-width canvas leaf.
        assert_eq!(layout.children[0].style.kind, LayoutKind::Leaf);
        assert_eq!(layout.children[0].style.width, Length::Percent(1.0));
        // Label has non-zero min_height
        assert_ne!(layout.children[1].style.min_height, Length::px(0.0));
    }

    /// ROADMAP 162: the thumbs sit at the low and high values within
    /// min..max (clamped and ordered), and the track sends `on_change`
    /// unless disabled, when its fill and rings are muted.
    #[test]
    fn the_thumbs_follow_the_range_and_disabled_mutes_the_track() {
        use crate::inputs::slider::tests::thumbs;
        let node: WidgetNode<TestMsg> = range_slider("rs")
            .min(0.0)
            .max(200.0)
            .low_value(50.0)
            .high_value(150.0)
            .on_change(TestMsg::RangeChanged)
            .into();
        assert_eq!(thumbs(&node), [0.25, 0.75]);
        let WidgetNode::Column(c) = &node else {
            panic!("expected Column");
        };
        let WidgetNode::Canvas(track) = &c.children[0] else {
            panic!("expected the track canvas");
        };
        assert_eq!(track.activate(), Some(&TestMsg::RangeChanged));
        assert_eq!(
            track.accessible_label.as_deref(),
            Some("Range — 50 to 150 (0 to 200)")
        );
        // Out of range and reversed values are clamped and ordered.
        let odd: WidgetNode<TestMsg> = range_slider("rs")
            .min(100.0)
            .max(0.0)
            .low_value(500.0)
            .high_value(-5.0)
            .show_labels(true)
            .into();
        assert_eq!(thumbs(&odd), [0.0, 1.0]);
        assert!(matches!(&odd.children()[1], WidgetNode::Label(l) if l.text == "0 - 100"));
        // Disabled: no message, and the fill uses MutedForeground.
        let off: WidgetNode<TestMsg> = range_slider("rs")
            .on_change(TestMsg::RangeChanged)
            .disabled(true)
            .into();
        let WidgetNode::Canvas(track) = &off.children()[0] else {
            panic!("expected the track canvas");
        };
        assert_eq!(track.activate(), None);
        let theme = acmeui_theme::Theme::light();
        let mut painter = acmeui_core::Painter::new();
        track.paint_into(
            &mut painter,
            acmeui_core::Rect::new(0.0, 0.0, 216.0, 20.0),
            &theme,
        );
        use acmeui_widgets::painter_bridge::theme_color;
        let fills: Vec<_> = painter
            .finish()
            .commands()
            .iter()
            .filter_map(|c| match c {
                acmeui_core::DrawCommand::Quad(q) if q.rect.size.height.get() == 6.0 => {
                    Some(q.color)
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            fills,
            [
                theme_color(theme.colors.border),
                theme_color(theme.colors.muted_foreground)
            ]
        );
    }
}
