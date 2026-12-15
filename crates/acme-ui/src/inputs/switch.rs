//! Switch toggle component.
//!
//! Renders as a Row with a toggle track (Card) containing a thumb (Card),
//! and a label. When checked the thumb slides to the right and the track
//! uses an accent variant.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

/// Builder for a Switch toggle component.
pub struct SwitchBuilder<M> {
    pub id: WidgetKey,
    pub label: String,
    pub checked: bool,
    pub disabled: bool,
    pub size: crate::ControlSize,
    pub on_click: Option<M>,
}

/// Create a new Switch builder.
pub fn switch<M: Clone + 'static>(id: impl Into<WidgetKey>, checked: bool) -> SwitchBuilder<M> {
    SwitchBuilder {
        id: id.into(),
        label: String::new(),
        checked,
        disabled: false,
        size: crate::ControlSize::Md,
        on_click: None,
    }
}

impl<M: Clone + 'static> SwitchBuilder<M> {
    /// Set the label text next to the switch.
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = value.into();
        self
    }

    /// Set whether the switch is disabled.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// Set the switch size (affects track/thumb dimensions).
    pub fn size(mut self, value: crate::ControlSize) -> Self {
        self.size = value;
        self
    }

    /// Set the message dispatched when the switch is toggled.
    pub fn on_click(mut self, msg: M) -> Self {
        self.on_click = Some(msg);
        self
    }
}

/// The switch track (ROADMAP 160).
/// The track size for a control size (ROADMAP 171); Md is 36 x 20.
fn track_size(size: crate::ControlSize) -> (f32, f32) {
    match size {
        crate::ControlSize::Xs => (24.0, 14.0),
        crate::ControlSize::Sm => (28.0, 16.0),
        crate::ControlSize::Md => (36.0, 20.0),
        crate::ControlSize::Lg => (44.0, 24.0),
        crate::ControlSize::Xl => (52.0, 28.0),
    }
}
/// Space between the thumb and the track edge.
const THUMB_INSET: f32 = 2.0;

impl<M: Clone + 'static> From<SwitchBuilder<M>> for WidgetNode<M> {
    fn from(b: SwitchBuilder<M>) -> Self {
        // ROADMAP 160: a drawn 36 x 20 pill. On, a Primary track with a
        // PrimaryForeground thumb on the right; off, a MutedForeground track
        // with a Surface thumb on the left. The cards it was built from
        // painted a thin bar: the thumb's empty label had no width.
        let checked = b.checked;
        let track = acmeui_widgets::canvas::<M>()
            // ROADMAP 171: the pill follows `size`; Md stays 36 x 20.
            .size(track_size(b.size).0, track_size(b.size).1)
            .paint(move |painter, rect, theme| {
                let c = &theme.colors;
                let (track, thumb) = if checked {
                    (c.primary, c.primary_foreground)
                } else {
                    (c.muted_foreground, c.surface)
                };
                let theme_color = acmeui_widgets::painter_bridge::theme_color;
                let height = rect.size.height.get();
                painter.rounded_rect(rect, height * 0.5, theme_color(track));
                let radius = height * 0.5 - THUMB_INSET;
                let x = if checked {
                    rect.origin.x.get() + rect.size.width.get() - height * 0.5
                } else {
                    rect.origin.x.get() + height * 0.5
                };
                painter.circle(
                    acmeui_core::Point::new(x, rect.origin.y.get() + height * 0.5),
                    radius,
                    theme_color(thumb),
                );
            })
            .decorative()
            .build();

        // ROADMAP 160: like checkbox (ROADMAP 139), the row reports the check
        // box role (there is no switch role yet), its name and on state, and
        // sends `on_click` unless disabled; it was stored but never sent.
        use crate::style::{AccessRole, Styled};
        let mut text = label::<M>(b.label.clone());
        if let WidgetNode::Label(ref mut l) = text {
            l.decorative = true;
        }
        let mut switch = row::<M>()
            .key(b.id)
            .gap(8.0)
            .items_center()
            .access_role(AccessRole::CheckBox)
            .access_name(b.label)
            .access_checked(b.checked)
            .child(track)
            .child(text);
        if let Some(msg) = b.on_click.filter(|_| !b.disabled) {
            switch = switch.on_click(msg);
        }
        switch.build()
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
    enum TestMsg {}

    #[test]
    fn switch_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = switch("sw", true).label("Toggle me").into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Row);
        assert!(!layout.children.is_empty());
        // Second child is the label
        let label_leaf = &layout.children[1];
        assert!(label_leaf.children.is_empty());
        assert_ne!(label_leaf.style.min_height, Length::px(0.0));
    }

    #[test]
    fn switch_builder_defaults() {
        let s = switch::<TestMsg>("sw", false);
        assert!(!s.checked);
        assert!(!s.disabled);
        assert!(s.on_click.is_none());
    }

    /// ROADMAP 160: a switch reports its name and on state, and sends its
    /// `on_click` unless disabled.
    #[test]
    fn the_switch_reports_its_state_and_sends_its_message_unless_disabled() {
        use crate::style::AccessRole;
        #[derive(Clone, Debug, PartialEq)]
        struct Flip;
        for checked in [false, true] {
            let node: WidgetNode<Flip> = switch("sw", checked).label("Wi-Fi").on_click(Flip).into();
            let state = node.access_state().expect("state");
            assert_eq!(state.role, Some(AccessRole::CheckBox));
            assert_eq!(state.name.as_deref(), Some("Wi-Fi"));
            assert_eq!(state.checked, Some(checked));
            let WidgetNode::Row(row) = &node else {
                panic!("expected Row");
            };
            assert_eq!(row.style.align_items, Some(crate::AlignItems::Center));
            assert_eq!(row.activation_message(), Some(&Flip));
            // The visible label is not read a second time.
            assert!(matches!(&row.children[1], WidgetNode::Label(l) if l.decorative));
        }
        let off: WidgetNode<Flip> = switch("sw", true).on_click(Flip).disabled(true).into();
        let WidgetNode::Row(row) = &off else {
            panic!("expected Row");
        };
        assert_eq!(row.activation_message(), None);
    }

    /// ROADMAP 160: the track is a pill in Primary when on and
    /// MutedForeground when off, and the thumb sits at the matching end.
    #[test]
    fn the_track_and_thumb_follow_the_state_in_both_themes() {
        use acmeui_core::{DrawCommand, Painter, Rect};
        use acmeui_widgets::painter_bridge::theme_color;
        for theme in [acmeui_theme::Theme::light(), acmeui_theme::Theme::dark()] {
            for checked in [false, true] {
                let node: WidgetNode<TestMsg> = switch("sw", checked).label("Wi-Fi").into();
                let WidgetNode::Canvas(canvas) = &node.children()[0] else {
                    panic!("expected the track canvas");
                };
                assert!(canvas.decorative);
                let mut painter = Painter::new();
                canvas.paint_into(&mut painter, Rect::new(0.0, 0.0, 36.0, 20.0), &theme);
                let scene = painter.finish();
                let c = &theme.colors;
                let (track, thumb) = if checked {
                    (c.primary, c.primary_foreground)
                } else {
                    (c.muted_foreground, c.surface)
                };
                let quads: Vec<_> = scene
                    .commands()
                    .iter()
                    .filter_map(|cmd| match cmd {
                        DrawCommand::Quad(q) => Some(q),
                        _ => None,
                    })
                    .collect();
                // The track spans the canvas with a half-height radius.
                assert!(quads.iter().any(|q| q.color == theme_color(track)
                    && q.rect.size.width.get() == 36.0
                    && q.radius == 10.0));
                // The thumb is an 8 px circle centred 10 px from its end.
                let centre = if checked { 26.0 } else { 10.0 };
                assert!(
                    quads.iter().any(|q| q.color == theme_color(thumb)
                        && (q.rect.origin.x.get() + q.rect.size.width.get() * 0.5 - centre).abs()
                            < 0.01
                        && (q.rect.size.width.get() - 16.0).abs() < 0.01),
                    "checked={checked}: {quads:?}"
                );
            }
        }
    }

    /// ROADMAP 171: the drawn pill follows `size`, with Md at 36 x 20.
    #[test]
    fn the_track_follows_size() {
        for (size, dims) in [
            (crate::ControlSize::Xs, (24.0, 14.0)),
            (crate::ControlSize::Sm, (28.0, 16.0)),
            (crate::ControlSize::Md, (36.0, 20.0)),
            (crate::ControlSize::Lg, (44.0, 24.0)),
            (crate::ControlSize::Xl, (52.0, 28.0)),
        ] {
            let node: WidgetNode<TestMsg> = switch("s", false).size(size).into();
            let track = node
                .children()
                .iter()
                .find_map(|c| match c {
                    WidgetNode::Canvas(t) => Some(t),
                    _ => None,
                })
                .expect("the drawn track");
            assert_eq!(
                (track.width, track.height),
                (Some(dims.0), Some(dims.1)),
                "{size:?}"
            );
        }
    }
}
