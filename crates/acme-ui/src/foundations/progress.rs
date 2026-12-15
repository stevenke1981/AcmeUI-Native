//! Progress component — a track bar with a proportional fill indicator.
//!
//! Renders a horizontal track (Row) with a fill `Card` whose width is proportional
//! to `value` / 100. A spacer occupies the remaining width. Optionally shows a
//! percentage label.

use crate::WidgetNode;

/// Builder for a progress bar widget.
pub struct ProgressBuilder<M> {
    pub value: f32, // 0.0 – 100.0
    pub size: crate::ControlSize,
    pub show_label: bool,
    pub animated: bool,
    pub tone: crate::Tone,
    /// Total visual width of the track in pixels.
    /// The fill width = `track_width * (value / 100.0)`.
    pub track_width: f32,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a progress bar builder.
pub fn progress<M>(value: f32) -> ProgressBuilder<M> {
    ProgressBuilder {
        value: value.clamp(0.0, 100.0),
        size: crate::ControlSize::Md,
        show_label: false,
        animated: false,
        tone: crate::Tone::Primary,
        track_width: 200.0,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> ProgressBuilder<M> {
    /// Set the track size (controls height).
    pub fn size(mut self, value: crate::ControlSize) -> Self {
        self.size = value;
        self
    }

    /// Show or hide the percentage label.
    pub fn show_label(mut self, value: bool) -> Self {
        self.show_label = value;
        self
    }

    /// Enable or disable stripe animation.
    pub fn animated(mut self, value: bool) -> Self {
        self.animated = value;
        self
    }

    /// Set the tone (affects fill color).
    pub fn tone(mut self, value: crate::Tone) -> Self {
        self.tone = value;
        self
    }

    /// Set the total track width in pixels (default 200.0).
    /// The fill width = `track_width * (value / 100.0)`.
    pub fn track_width(mut self, value: f32) -> Self {
        self.track_width = value;
        self
    }

    /// Build the progress bar widget.
    ///
    /// Returns a `Row` containing:
    /// - A fill `Card` with width = `track_width * (value / 100.0)`
    /// - An empty spacer `Column` for the remaining width
    /// - Optionally a percentage `Label`
    pub fn build(self) -> WidgetNode<M> {
        let track_px: f32 = match self.size {
            crate::ControlSize::Xs => 22.0,
            crate::ControlSize::Sm => 28.0,
            crate::ControlSize::Md => 34.0,
            crate::ControlSize::Lg => 40.0,
            crate::ControlSize::Xl => 48.0,
        };
        let track_height = (track_px * 0.5_f32).max(8.0_f32);
        let fill_ratio = (self.value / 100.0).clamp(0.0, 1.0);

        // ROADMAP 172: a drawn track: Border, filled to the value in the
        // tone's colour. It was a row of a card and an empty column, which
        // paint nothing, so only the label showed; `tone` was never applied.
        let fill_token = crate::tone_tokens(self.tone).bg;
        let track = acmeui_widgets::canvas::<M>()
            .size(self.track_width, track_height)
            .paint(move |painter, rect, theme| {
                let ink = |token: crate::style::ColorToken| {
                    acmeui_widgets::painter_bridge::theme_color(token.resolve(theme))
                };
                let radius = rect.size.height.get() * 0.5;
                painter.rounded_rect(rect, radius, ink(crate::style::ColorToken::Border));
                // A zero-width fill paints nothing: the painter drops it.
                let fill = acmeui_core::Rect::new(
                    rect.origin.x.get(),
                    rect.origin.y.get(),
                    rect.size.width.get() * fill_ratio,
                    rect.size.height.get(),
                );
                painter.rounded_rect(fill, radius, ink(fill_token));
            })
            .accessible_label(format!("Progress {:.0}%", self.value))
            .build();

        use crate::style::Styled;
        let mut row = crate::row().gap(8.0).items_center().child(track);
        if self.show_label {
            row = row.child(crate::label(format!("{:.0}%", self.value)));
        }
        row.build()
    }
}

impl<M: Clone + 'static> From<ProgressBuilder<M>> for WidgetNode<M> {
    fn from(b: ProgressBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    /// The drawn track (ROADMAP 172), and its fill as (width, colour) in
    /// the light theme on a `width` x 20 rect.
    fn track(node: &WidgetNode<TestMsg>) -> &acmeui_widgets::Canvas<TestMsg> {
        let WidgetNode::Row(r) = node else {
            panic!("expected Row");
        };
        let WidgetNode::Canvas(track) = &r.children[0] else {
            panic!("expected the track canvas");
        };
        track
    }

    fn bars(node: &WidgetNode<TestMsg>) -> Vec<(f32, acmeui_core::Color)> {
        let track = track(node);
        let mut painter = acmeui_core::Painter::new();
        let width = track.width.unwrap();
        track.paint_into(
            &mut painter,
            acmeui_core::Rect::new(0.0, 0.0, width, 20.0),
            &acmeui_theme::Theme::light(),
        );
        painter
            .finish()
            .commands()
            .iter()
            .filter_map(|c| match c {
                acmeui_core::DrawCommand::Quad(q) => Some((q.rect.size.width.get(), q.color)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn progress_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = progress(50.0).build();
        assert_eq!(
            track(&node).width,
            Some(200.0),
            "track width should be 200px"
        );
        assert_eq!(track(&node).height, Some(17.0), "Md track is 17px tall");
    }

    #[test]
    fn progress_fill_width_proportional_to_value() {
        let light = acmeui_theme::Theme::light();
        let ink = |c| acmeui_widgets::painter_bridge::theme_color(c);
        let node_75: WidgetNode<TestMsg> = progress(75.0).build();
        assert_eq!(
            bars(&node_75),
            [
                (200.0, ink(light.colors.border)),
                (150.0, ink(light.colors.primary))
            ]
        );
        let node_25: WidgetNode<TestMsg> = progress(25.0).track_width(400.0).build();
        assert_eq!(bars(&node_25)[1].0, 100.0, "25% of 400px should be 100px");
    }

    #[test]
    fn progress_zero_value_has_zero_fill() {
        let node: WidgetNode<TestMsg> = progress(0.0).build();
        assert_eq!(bars(&node).len(), 1, "0% draws the track alone");
    }

    #[test]
    fn progress_full_value_fills_the_track() {
        let node: WidgetNode<TestMsg> = progress(100.0).build();
        assert_eq!(bars(&node)[1].0, 200.0);
    }

    #[test]
    fn progress_displays_label() {
        let node: WidgetNode<TestMsg> = progress(75.0).show_label(true).build();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row variant");
        };
        assert_eq!(r.children.len(), 2, "should have track + label");
        let WidgetNode::Label(lbl) = &r.children[1] else {
            panic!("expected Label as second child");
        };
        assert_eq!(lbl.text, "75%");
        assert_eq!(
            track(&node).accessible_label.as_deref(),
            Some("Progress 75%")
        );
    }

    /// ROADMAP 172: the fill takes the tone's colour.
    #[test]
    fn progress_fill_follows_tone() {
        let light = acmeui_theme::Theme::light();
        let ink = |c| acmeui_widgets::painter_bridge::theme_color(c);
        for (tone, color) in [
            (crate::Tone::Success, light.colors.success),
            (crate::Tone::Warning, light.colors.warning),
            (crate::Tone::Danger, light.colors.danger),
        ] {
            let node: WidgetNode<TestMsg> = progress(50.0).tone(tone).build();
            assert_eq!(bars(&node)[1].1, ink(color), "{tone:?}");
        }
    }

    #[test]
    fn progress_default_value_is_clamped() {
        let b = progress::<TestMsg>(150.0);
        assert_eq!(b.value, 100.0);
        let b2 = progress::<TestMsg>(-10.0);
        assert_eq!(b2.value, 0.0);
    }

    #[test]
    fn progress_from_trait() {
        let node: WidgetNode<TestMsg> = progress(50.0).into();
        let WidgetNode::Row(_) = &node else {
            panic!("expected Row variant");
        };
    }

    #[test]
    fn progress_custom_track_width() {
        let node: WidgetNode<TestMsg> = progress(50.0).track_width(400.0).build();
        assert_eq!(track(&node).width, Some(400.0));
    }

    #[test]
    fn progress_all_sizes_build() {
        for size in &[
            crate::ControlSize::Xs,
            crate::ControlSize::Sm,
            crate::ControlSize::Md,
            crate::ControlSize::Lg,
            crate::ControlSize::Xl,
        ] {
            let node: WidgetNode<TestMsg> = progress(50.0).size(*size).build();
            let WidgetNode::Row(_) = &node else {
                panic!("expected Row variant for size {size:?}");
            };
        }
    }
}
