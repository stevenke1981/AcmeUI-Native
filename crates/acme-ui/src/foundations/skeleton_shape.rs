//! SkeletonShape — loading placeholder with shape variants (circle/text/rect).
//! Absorbs gpui-component's skeleton variant strength.

use crate::WidgetNode;
use crate::style::Styled;
use acmeui_core::WidgetKey;

/// Skeleton shape variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SkeletonShape {
    #[default]
    Text,
    Circle,
    Rect,
    Rounded,
}

/// Builder for a skeleton shape.
pub struct SkeletonShapeBuilder<M> {
    pub id: WidgetKey,
    pub shape: SkeletonShape,
    pub width: f32,
    pub height: f32,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a skeleton shape builder.
pub fn skeleton_shape<M: Clone + 'static>() -> SkeletonShapeBuilder<M> {
    SkeletonShapeBuilder {
        id: WidgetKey::from("skeleton_shape"),
        shape: SkeletonShape::default(),
        width: 100.0,
        height: 16.0,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> SkeletonShapeBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn shape(mut self, value: SkeletonShape) -> Self {
        self.shape = value;
        self
    }

    pub fn width(mut self, value: f32) -> Self {
        self.width = value;
        self
    }

    pub fn height(mut self, value: f32) -> Self {
        self.height = value;
        self
    }

    /// Convenience for a circle of the given diameter.
    pub fn circle(mut self, diameter: f32) -> Self {
        self.shape = SkeletonShape::Circle;
        self.width = diameter;
        self.height = diameter;
        self
    }
}

impl<M: Clone + 'static> From<SkeletonShapeBuilder<M>> for WidgetNode<M> {
    fn from(b: SkeletonShapeBuilder<M>) -> Self {
        let variant = match b.shape {
            SkeletonShape::Rounded | SkeletonShape::Circle => acmeui_widgets::CardVariant::Elevated,
            _ => acmeui_widgets::CardVariant::Muted,
        };
        // The width and height used to be dropped, so the card laid out
        // at zero size and painted nothing.
        let radius = match b.shape {
            SkeletonShape::Circle => b.width.min(b.height) / 2.0,
            SkeletonShape::Rounded => 8.0,
            SkeletonShape::Text => 4.0,
            SkeletonShape::Rect => 0.0,
        };
        crate::card::<M>()
            .key(b.id)
            .variant(variant)
            .border_radius(radius)
            .w(acmeui_layout::Length::px(b.width))
            .h(acmeui_layout::Length::px(b.height))
            .build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn skeleton_shape_produces_card() {
        let node: WidgetNode<Msg> = skeleton_shape().into();
        assert!(matches!(node, WidgetNode::Card(_)));
    }

    #[test]
    fn skeleton_shape_circle() {
        let b = skeleton_shape::<Msg>().circle(40.0);
        assert_eq!(b.shape, SkeletonShape::Circle);
        assert_eq!(b.width, 40.0);
        assert_eq!(b.height, 40.0);
    }

    #[test]
    fn skeleton_shape_default_text() {
        let b = skeleton_shape::<Msg>();
        assert_eq!(b.shape, SkeletonShape::Text);
    }

    /// ROADMAP 115: the card takes the builder's size and shape radius.
    #[test]
    fn the_card_lays_out_at_the_builder_size_and_radius() {
        let ctx = acmeui_layout::WidgetLayoutContext {
            body_font_size: 16.0,
            body_line_height: 22.0,
            label_font_size: 14.0,
            control_height: 32.0,
            scale_factor: 1.0,
        };
        let mut fonts = acmeui_text::FontSystem::new();
        for (builder, size, radius) in [
            (
                skeleton_shape::<Msg>().width(160.0).height(16.0),
                (160.0, 16.0),
                4.0,
            ),
            (skeleton_shape::<Msg>().circle(40.0), (40.0, 40.0), 20.0),
            (
                skeleton_shape::<Msg>()
                    .shape(SkeletonShape::Rect)
                    .width(80.0)
                    .height(30.0),
                (80.0, 30.0),
                0.0,
            ),
        ] {
            let node: WidgetNode<Msg> = builder.into();
            let WidgetNode::Card(card) = &node else {
                panic!("expected Card");
            };
            assert_eq!(card.border_radius, Some(radius));
            let layout = node.to_layout_with_context(acmeui_core::NodeId::new(1), &ctx);
            let snapshot = acmeui_layout::LayoutEngine::new()
                .compute_with_text(&layout, (800.0, 600.0), &mut fonts, 1.0)
                .unwrap();
            let r = snapshot.get(layout.id).unwrap();
            assert_eq!((r.width, r.height), size);
        }
    }
}
