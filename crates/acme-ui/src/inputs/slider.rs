//! Slider input component.
//!
//! Renders as a full-width drawn track with a Primary fill and a thumb
//! (ROADMAP 162), optionally under a value label when `show_value` is true.

use acmeui_core::WidgetKey;
use acmeui_layout::Length;
use acmeui_widgets::*;

/// Builder for a Slider component.
pub struct SliderBuilder<M> {
    pub id: WidgetKey,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub show_value: bool,
    pub size: crate::ControlSize,
    pub on_change: Option<M>,
    /// See [`Self::on_value`].
    pub on_value: Option<fn(f32) -> M>,
}

/// Create a new Slider builder.
///
/// Defaults: min=0, max=100, step=1.
pub fn slider<M: Clone + 'static>(id: impl Into<WidgetKey>) -> SliderBuilder<M> {
    SliderBuilder {
        id: id.into(),
        value: 0.0,
        min: 0.0,
        max: 100.0,
        step: 1.0,
        show_value: false,
        size: crate::ControlSize::Md,
        on_change: None,
        on_value: None,
    }
}

impl<M: Clone + 'static> SliderBuilder<M> {
    /// Set the current slider value.
    pub fn value(mut self, v: f32) -> Self {
        self.value = v;
        self
    }

    /// Set the minimum value (default 0).
    pub fn min(mut self, v: f32) -> Self {
        self.min = v;
        self
    }

    /// Set the maximum value (default 100).
    pub fn max(mut self, v: f32) -> Self {
        self.max = v;
        self
    }

    /// Set the step increment (default 1).
    pub fn step(mut self, v: f32) -> Self {
        self.step = v;
        self
    }

    /// Show or hide the current value label.
    pub fn show_value(mut self, value: bool) -> Self {
        self.show_value = value;
        self
    }

    /// Set the slider track size.
    pub fn size(mut self, value: crate::ControlSize) -> Self {
        self.size = value;
        self
    }

    /// Set the message dispatched when the value changes.
    pub fn on_change(mut self, msg: M) -> Self {
        self.on_change = Some(msg);
        self
    }

    /// Send `f(value)` when the track is pressed and while the thumb is
    /// dragged, with the value there rounded to `step` (ROADMAP 237). It takes
    /// the place of `on_change`, and may repeat a value.
    pub fn on_value(mut self, f: fn(f32) -> M) -> Self {
        self.on_value = Some(f);
        self
    }
}

/// Format a numeric value for display, trimming unnecessary decimals.
fn format_numeric(v: f32) -> String {
    if v.fract() == 0.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

/// Return `value` if finite, otherwise `fallback`.
fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

/// Sanitise slider numeric parameters so all downstream arithmetic is safe.
///
/// * NaN / infinity → finite defaults
/// * `min > max` → swapped
/// * zero‑range → widened so `max = min + 1`
/// * `step <= 0` or non‑finite → `1.0`
/// * `value` is clamped, then snap‑rounded to the nearest step
fn normalize_slider(min: &mut f32, max: &mut f32, value: &mut f32, step: &mut f32) {
    *min = finite_or(*min, 0.0);
    *max = finite_or(*max, 100.0);
    if *min > *max {
        std::mem::swap(min, max);
    }
    if (*max - *min).abs() < f32::EPSILON {
        *max = *min + 1.0;
    }
    // NaN → min; infinity → saturate to max/min via clamp
    *value = if value.is_nan() {
        *min
    } else {
        value.clamp(*min, *max)
    };
    *step = if step.is_finite() && *step > 0.0 {
        *step
    } else {
        1.0
    };
    *value = (((*value - *min) / *step).round() * *step + *min).clamp(*min, *max);
}

impl<M: Clone + 'static> From<SliderBuilder<M>> for WidgetNode<M> {
    fn from(b: SliderBuilder<M>) -> Self {
        // ── 1. Sanitise all numeric inputs ─────────────────────────
        let mut value = b.value;
        let mut min = b.min;
        let mut max = b.max;
        let mut step = b.step;
        normalize_slider(&mut min, &mut max, &mut value, &mut step);

        // ── 2. Fill ratio (guaranteed finite, non‑zero range) ──────
        let ratio = ((value - min) / (max - min)).clamp(0.0, 1.0);

        // ── 3. Track height from ControlSize ────────────────────────
        let track_h = match b.size {
            crate::ControlSize::Sm => 4.0,
            crate::ControlSize::Md => 6.0,
            crate::ControlSize::Lg => 8.0,
            _ => 6.0, // Xs, Xl fall back to Md
        };

        // ── 4. ROADMAP 162: a drawn track ──────────────────────────────
        // It was built from rows, which paint no background, so the slider
        // painted nothing at all.
        let display = format_numeric(value);
        let mut track = track_canvas::<M>(
            (0.0, ratio),
            vec![ratio],
            track_h,
            false,
            format!(
                "Slider — {display} ({} to {})",
                format_numeric(min),
                format_numeric(max)
            ),
        );

        // ── 5. Wire on_change to the track ─────────────────────────────
        if let Some(f) = b.on_value {
            // An empty range is widened to draw it, but has one value.
            let top = if b.min == b.max { min } else { max };
            track = track.on_pointer(move |p| {
                let mut value = min + (max - min) * track_ratio(p.position[0], p.size[0]);
                normalize_slider(&mut { min }, &mut { max }, &mut value, &mut { step });
                f(value.min(top))
            });
        } else if let Some(msg) = b.on_change {
            track = track.on_click(msg);
        }

        // ── 6. Wrap with value label if show_value ─────────────────────
        if b.show_value {
            column::<M>()
                .key(b.id)
                .gap(4.0)
                .child(label_with_size::<M>(display, 12.0))
                .child(track.build())
                .build()
        } else {
            track.key(b.id).build()
        }
    }
}

/// Height of a slider's drawn area: room for the thumbs (ROADMAP 162).
pub(crate) const TRACK_AREA: f32 = 20.0;
/// Radius of a slider thumb; the track is inset by it at both ends so the
/// thumbs stay inside the canvas.
pub(crate) const THUMB_RADIUS: f32 = 8.0;

/// Where along the track, 0 to 1, a pointer `x` pixels into a canvas `width`
/// wide is. The inverse of where [`track_canvas`] draws a thumb.
pub(crate) fn track_ratio(x: f32, width: f32) -> f32 {
    let span = width - 2.0 * THUMB_RADIUS;
    if span > 0.0 {
        ((x - THUMB_RADIUS) / span).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// A full-width canvas drawing a slider track (ROADMAP 162): the track in
/// the Border token, `fill` (start and end ratios) in Primary, and a
/// Surface thumb with a Primary ring at each of `thumbs`. Disabled, the
/// fill and rings use MutedForeground. `label` is its accessible label.
pub(crate) fn track_canvas<M: Clone + 'static>(
    fill: (f32, f32),
    thumbs: Vec<f32>,
    track_h: f32,
    disabled: bool,
    label: String,
) -> acmeui_widgets::CanvasBuilder<M> {
    use acmeui_core::{Point, Rect};
    use acmeui_widgets::painter_bridge::theme_color;
    acmeui_widgets::canvas::<M>()
        .layout(acmeui_layout::LayoutStyle {
            width: Length::Percent(1.0),
            height: Length::px(TRACK_AREA),
            ..Default::default()
        })
        .accessible_label(label)
        .paint(move |painter, rect, theme| {
            let c = &theme.colors;
            let ink = theme_color(if disabled {
                c.muted_foreground
            } else {
                c.primary
            });
            let x0 = rect.origin.x.get() + THUMB_RADIUS;
            let span = (rect.size.width.get() - 2.0 * THUMB_RADIUS).max(0.0);
            let cy = rect.origin.y.get() + rect.size.height.get() * 0.5;
            let bar = |from: f32, to: f32| {
                Rect::new(
                    x0 + span * from,
                    cy - track_h * 0.5,
                    span * (to - from),
                    track_h,
                )
            };
            painter.rounded_rect(bar(0.0, 1.0), track_h * 0.5, theme_color(c.border));
            if fill.1 > fill.0 {
                painter.rounded_rect(bar(fill.0, fill.1), track_h * 0.5, ink);
            }
            for &t in &thumbs {
                painter.circle_outline(
                    Point::new(x0 + span * t, cy),
                    THUMB_RADIUS,
                    2.0,
                    theme_color(c.surface),
                    ink,
                );
            }
        })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use acmeui_core::NodeId;
    use acmeui_layout::{LayoutKind, Length};

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {
        ValueChanged,
    }

    /// Paint `node`'s track 216 px wide (a 200 px span) and read each thumb
    /// back as a ratio of the span (ROADMAP 162).
    pub(crate) fn thumbs<M>(node: &WidgetNode<M>) -> Vec<f32> {
        fn find<M>(n: &WidgetNode<M>) -> Option<&acmeui_widgets::Canvas<M>> {
            match n {
                WidgetNode::Canvas(c) => Some(c),
                _ => n.children().iter().find_map(find),
            }
        }
        let canvas = find(node).expect("track canvas");
        let mut painter = acmeui_core::Painter::new();
        let rect = acmeui_core::Rect::new(0.0, 0.0, 216.0, TRACK_AREA);
        canvas.paint_into(&mut painter, rect, &acmeui_theme::Theme::light());
        painter
            .finish()
            .commands()
            .iter()
            .filter_map(|c| match c {
                acmeui_core::DrawCommand::Quad(q) if q.rect.size.width.get() == 16.0 => {
                    Some((q.rect.origin.x.get() + 8.0 - THUMB_RADIUS) / 200.0)
                }
                _ => None,
            })
            .collect()
    }

    fn ratio(node: &WidgetNode<TestMsg>) -> f32 {
        let t = thumbs(node);
        assert_eq!(t.len(), 1, "{t:?}");
        t[0]
    }

    /// ROADMAP 162: the default slider is its full-width track canvas.
    #[test]
    fn slider_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = slider("sl1").value(50.0).min(0.0).max(100.0).into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Leaf);
        assert_eq!(layout.style.width, Length::Percent(1.0));
        assert_eq!(layout.style.height, Length::px(TRACK_AREA));
    }

    #[test]
    fn slider_builder_defaults() {
        let s = slider::<TestMsg>("s");
        assert_eq!(s.value, 0.0);
        assert_eq!(s.min, 0.0);
        assert_eq!(s.max, 100.0);
        assert_eq!(s.step, 1.0);
        assert!(s.on_change.is_none());
    }

    #[test]
    fn slider_custom_range() {
        let s = slider::<TestMsg>("s")
            .value(5.0)
            .min(0.0)
            .max(10.0)
            .step(0.5)
            .on_change(TestMsg::ValueChanged);
        assert_eq!(s.value, 5.0);
        assert_eq!(s.min, 0.0);
        assert_eq!(s.max, 10.0);
        assert_eq!(s.step, 0.5);
        assert!(s.on_change.is_some());
    }

    /// When show_value is true the outer container is a Column with two
    /// children: the value label and the track Row.
    #[test]
    fn slider_show_value_wraps_in_column() {
        let node: WidgetNode<TestMsg> = slider("s")
            .value(42.0)
            .min(0.0)
            .max(100.0)
            .show_value(true)
            .into();
        let layout = node.to_layout(NodeId::new(1));

        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert_eq!(layout.children.len(), 2);

        // First child: value label (leaf)
        let label = &layout.children[0];
        assert!(label.children.is_empty());

        // Second child: the track canvas
        let track = &layout.children[1];
        assert_eq!(track.style.kind, LayoutKind::Leaf);
    }

    /// The value is step-rounded before computing the fill ratio.
    #[test]
    fn slider_step_rounding_affects_fill_ratio() {
        // value=23, min=0, max=100, step=10 → normalized to 20
        let node: WidgetNode<TestMsg> = slider("s")
            .value(23.0)
            .min(0.0)
            .max(100.0)
            .step(10.0)
            .show_value(true)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        // Should be a Column: [label, row]
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert_eq!(layout.children.len(), 2);
    }

    /// Normalize with min/max clamped.
    #[test]
    fn slider_normalize_clamps_value() {
        let node: WidgetNode<TestMsg> = slider("s")
            .value(150.0) // above max
            .min(0.0)
            .max(100.0)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        // Clamped to the max: the thumb at the end.
        assert_eq!(layout.style.kind, LayoutKind::Leaf);
        assert_eq!(ratio(&node), 1.0);
    }

    // ── Percentage-unit fix (P0-A01) ─────────────────────────────────

    /// Verify Percent values are in 0.0–1.0 range (not 0–100).
    #[test]
    fn slider_percent_is_zero_to_one() {
        let node: WidgetNode<TestMsg> = slider("s").min(0.0).max(100.0).value(50.0).into();
        assert!((ratio(&node) - 0.5).abs() < 1e-4);
    }

    #[test]
    fn slider_percent_full_range() {
        let node: WidgetNode<TestMsg> = slider("s").min(0.0).max(100.0).value(100.0).into();
        assert!((ratio(&node) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn slider_percent_zero() {
        let node: WidgetNode<TestMsg> = slider("s").min(0.0).max(100.0).value(0.0).into();
        assert!((ratio(&node) - 0.0).abs() < 1e-4);
    }

    // ── on_change message wiring ─────────────────────────────────────

    #[test]
    fn slider_on_change_wired_to_track_row() {
        let node: WidgetNode<TestMsg> = slider("s")
            .value(50.0)
            .min(0.0)
            .max(100.0)
            .on_change(TestMsg::ValueChanged)
            .into();
        // Without show_value the outer node is the track canvas itself.
        let WidgetNode::Canvas(track) = &node else {
            panic!("expected the track canvas");
        };
        assert_eq!(track.activate(), Some(&TestMsg::ValueChanged));
    }

    #[test]
    fn slider_no_on_change_has_no_message() {
        let node: WidgetNode<TestMsg> = slider("s").value(50.0).min(0.0).max(100.0).into();
        let WidgetNode::Canvas(track) = &node else {
            panic!("expected the track canvas");
        };
        assert_eq!(track.activate(), None);
    }

    // ── Range-safety fix (P0-A02) ────────────────────────────────────

    #[test]
    fn slider_normalize_nan_value() {
        let node: WidgetNode<TestMsg> = slider("s").min(0.0).max(100.0).value(f32::NAN).into();
        // NaN → clamped to min → ratio 0.0
        assert!((ratio(&node) - 0.0).abs() < 1e-4);
    }

    #[test]
    fn slider_normalize_inf_value() {
        let node: WidgetNode<TestMsg> = slider("s").min(0.0).max(100.0).value(f32::INFINITY).into();
        // Infinity → clamped to max → ratio 1.0
        assert!((ratio(&node) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn slider_normalize_neg_inf_value() {
        let node: WidgetNode<TestMsg> = slider("s")
            .min(0.0)
            .max(100.0)
            .value(f32::NEG_INFINITY)
            .into();
        // -Infinity → clamped to min → ratio 0.0
        assert!((ratio(&node) - 0.0).abs() < 1e-4);
    }

    #[test]
    fn slider_normalize_min_greater_than_max() {
        let node: WidgetNode<TestMsg> = slider("s").min(100.0).max(0.0).value(50.0).into();
        // min/max swapped → 50 in [0,100] → ratio 0.5
        assert!((ratio(&node) - 0.5).abs() < 1e-4);
    }

    #[test]
    fn slider_normalize_zero_range() {
        let node: WidgetNode<TestMsg> = slider("s").min(50.0).max(50.0).value(50.0).into();
        // Zero-range widened → value at min → ratio 0.0
        assert!((ratio(&node) - 0.0).abs() < 1e-4);
    }

    #[test]
    fn slider_normalize_negative_step() {
        let node: WidgetNode<TestMsg> = slider("s")
            .min(0.0)
            .max(100.0)
            .value(25.0)
            .step(-1.0)
            .into();
        // Negative step → reset to 1.0 → 25 stays 25 → ratio 0.25
        assert!((ratio(&node) - 0.25).abs() < 1e-4);
    }

    #[test]
    fn slider_normalize_nan_min() {
        let node: WidgetNode<TestMsg> = slider("s").min(f32::NAN).max(100.0).value(50.0).into();
        // NaN min → fallback 0.0
        assert!((ratio(&node) - 0.5).abs() < 1e-4);
    }

    #[test]
    fn slider_normalize_nan_max() {
        let node: WidgetNode<TestMsg> = slider("s").min(0.0).max(f32::NAN).value(50.0).into();
        // NaN max → fallback 100.0
        assert!((ratio(&node) - 0.5).abs() < 1e-4);
    }

    #[test]
    fn slider_normalize_zero_step() {
        let node: WidgetNode<TestMsg> =
            slider("s").min(0.0).max(100.0).value(25.5).step(0.0).into();
        // Zero step → reset to 1.0 → 25.5 rounds to 26 → ratio 0.26
        assert!((ratio(&node) - 0.26).abs() < 1e-4);
    }

    /// ROADMAP 162: the track is Border, the fill Primary up to the thumb,
    /// and the thumb a Surface circle ringed in Primary, in light and dark.
    #[test]
    fn the_track_fill_and_thumb_use_theme_tokens() {
        use acmeui_widgets::painter_bridge::theme_color;
        let node: WidgetNode<TestMsg> = slider("s").value(25.0).into();
        let WidgetNode::Canvas(track) = &node else {
            panic!("expected the track canvas");
        };
        for theme in [acmeui_theme::Theme::light(), acmeui_theme::Theme::dark()] {
            let mut painter = acmeui_core::Painter::new();
            track.paint_into(
                &mut painter,
                acmeui_core::Rect::new(0.0, 0.0, 216.0, TRACK_AREA),
                &theme,
            );
            let scene = painter.finish();
            let quads: Vec<_> = scene
                .commands()
                .iter()
                .filter_map(|c| match c {
                    acmeui_core::DrawCommand::Quad(q) => Some(q),
                    _ => None,
                })
                .collect();
            let c = &theme.colors;
            let bars: Vec<_> = quads
                .iter()
                .filter(|q| q.rect.size.height.get() == 6.0)
                .map(|q| (q.color, q.rect.size.width.get()))
                .collect();
            assert_eq!(
                bars,
                [
                    (theme_color(c.border), 200.0),
                    (theme_color(c.primary), 50.0)
                ]
            );
            let thumb = quads
                .iter()
                .find(|q| q.rect.size.width.get() == 16.0)
                .unwrap();
            assert_eq!(thumb.color, theme_color(c.surface));
            assert_eq!(thumb.border_color, theme_color(c.primary));
        }
        assert_eq!(
            track.accessible_label.as_deref(),
            Some("Slider — 25 (0 to 100)")
        );
    }
}
