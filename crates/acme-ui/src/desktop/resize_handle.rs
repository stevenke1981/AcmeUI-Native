//! ResizeHandle — a draggable resize handle for split panes.

use crate::*;

/// Orientation of the resize handle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    /// Drags left-right (vertical divider).
    #[default]
    Horizontal,
    /// Drags up-down (horizontal divider).
    Vertical,
}

/// Builder for a ResizeHandle component.
pub struct ResizeHandleBuilder<M> {
    pub id: WidgetKey,
    pub orientation: Orientation,
    pub thickness: f32,
    pub on_drag: Option<M>,
}

/// Create a new ResizeHandle builder.
pub fn resize_handle<M: Clone + 'static>(
    id: impl Into<WidgetKey>,
    orientation: Orientation,
) -> ResizeHandleBuilder<M> {
    ResizeHandleBuilder {
        id: id.into(),
        orientation,
        thickness: 6.0,
        on_drag: None,
    }
}

impl<M: Clone + 'static> ResizeHandleBuilder<M> {
    /// Set the handle thickness in pixels.
    pub fn thickness(mut self, value: f32) -> Self {
        self.thickness = value;
        self
    }

    /// Set the message dispatched while dragging.
    pub fn on_drag(mut self, msg: M) -> Self {
        self.on_drag = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<ResizeHandleBuilder<M>> for WidgetNode<M> {
    fn from(b: ResizeHandleBuilder<M>) -> Self {
        match b.orientation {
            Orientation::Horizontal => {
                // Vertical divider: width = thickness, height stretches
                column::<M>()
                    .key(b.id)
                    .width(b.thickness)
                    .child(
                        card::<M>()
                            .variant(CardVariant::Muted)
                            .child(crate::dot_mark::grip_mark::<M>(true, b.thickness))
                            .build(),
                    )
                    .build()
            }
            Orientation::Vertical => {
                // Horizontal divider: height = thickness, width stretches
                column::<M>()
                    .key(b.id)
                    .height(b.thickness)
                    .child(
                        card::<M>()
                            .variant(CardVariant::Muted)
                            .child(crate::dot_mark::grip_mark::<M>(false, b.thickness))
                            .build(),
                    )
                    .build()
            }
        }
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
    fn resize_handle_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = resize_handle("rh", Orientation::Horizontal).into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert_eq!(layout.style.width, Length::px(6.0));
    }

    #[test]
    fn resize_handle_builder_defaults() {
        let rh = resize_handle::<TestMsg>("rh", Orientation::Vertical);
        assert_eq!(rh.orientation, Orientation::Vertical);
        assert!((rh.thickness - 6.0).abs() < f32::EPSILON);
        assert!(rh.on_drag.is_none());
    }

    #[test]
    fn resize_handle_field_setters_work() {
        #[derive(Clone, Debug, PartialEq)]
        enum Msg {
            Drag(f32),
        }

        let rh = resize_handle::<Msg>("rh", Orientation::Horizontal)
            .thickness(10.0)
            .on_drag(Msg::Drag(0.0));

        assert!((rh.thickness - 10.0).abs() < f32::EPSILON);
        assert_eq!(rh.on_drag, Some(Msg::Drag(0.0)));
    }

    /// ROADMAP 153: the handle draws a dot grip along its track instead of a
    /// "║" / "═" label.
    #[test]
    fn the_handle_draws_a_grip_along_its_track() {
        fn first_canvas<M>(n: &WidgetNode<M>) -> Option<&WidgetNode<M>> {
            match n {
                WidgetNode::Canvas(_) => Some(n),
                _ => n.children().iter().find_map(first_canvas),
            }
        }
        fn has_label<M>(n: &WidgetNode<M>) -> bool {
            matches!(n, WidgetNode::Label(_)) || n.children().iter().any(has_label)
        }
        for (orientation, vertical) in [
            (Orientation::Horizontal, true),
            (Orientation::Vertical, false),
        ] {
            let node: WidgetNode<TestMsg> = resize_handle("h", orientation).into();
            assert!(!has_label(&node));
            let grip = first_canvas(&node).expect("the grip");
            let (dots, _) = crate::dot_mark::grip_dots(grip, 6.0, 25.0)
                .or_else(|| crate::dot_mark::grip_dots(grip, 25.0, 6.0))
                .expect("grip dots");
            assert_eq!(dots.len(), 3);
            let along_y = dots.iter().all(|d| d.0 == dots[0].0);
            assert_eq!(along_y, vertical, "{vertical}");
        }
    }
}
