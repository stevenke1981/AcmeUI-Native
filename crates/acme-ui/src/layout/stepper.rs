//! Stepper component — a horizontal row of step labels with connectors.

use crate::WidgetNode;

/// Builder for a stepper.
pub struct StepperBuilder<M> {
    pub steps: Vec<String>,
    pub active_step: usize,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a stepper builder.
pub fn stepper<M: Clone + 'static>() -> StepperBuilder<M> {
    StepperBuilder {
        steps: vec![],
        active_step: 0,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone> StepperBuilder<M> {
    /// Add a step label.
    pub fn step(mut self, label: impl Into<String>) -> Self {
        self.steps.push(label.into());
        self
    }

    /// Set the active step index.
    pub fn active(mut self, index: usize) -> Self {
        self.active_step = index;
        self
    }

    /// Build the widget node tree.
    pub fn build(self) -> WidgetNode<M>
    where
        M: 'static,
    {
        // ROADMAP 150: centred, so the chevron sits level with the labels.
        let mut row = crate::style::Styled::items_center(crate::row::<M>().gap(8.0));
        for (i, step_label) in self.steps.iter().enumerate() {
            if i > 0 {
                row = row.child(crate::separator::<M>());
            }
            // ROADMAP 126: the active step reports current, and its arrow is
            // drawn only; it read "▶ Pay". ROADMAP 150: the arrow is the
            // ChevronRight icon, not a "▶" glyph.
            if i == self.active_step {
                use crate::style::{AccessCurrent, Styled};
                row = row
                    .child(
                        crate::foundations::icon::icon::<M>(acmeui_widgets::IconName::ChevronRight)
                            .build(),
                    )
                    .child(
                        crate::label_builder::<M>(step_label.clone())
                            .access_current(AccessCurrent::Step)
                            .build(),
                    );
            } else {
                row = row.child(crate::label::<M>(step_label.clone()));
            }
        }
        row.build()
    }
}

impl<M: Clone + 'static> From<StepperBuilder<M>> for WidgetNode<M> {
    fn from(b: StepperBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WidgetNode;
    use acmeui_core::NodeId;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn stepper_has_non_zero_layout_rect() {
        let node: WidgetNode<Msg> = stepper::<Msg>()
            .step("Step 1")
            .step("Step 2")
            .step("Step 3")
            .active(1)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        // Row: step1 + sep + arrow + step2 + sep + step3 = 6 children
        assert_eq!(layout.children.len(), 6);
    }

    /// ROADMAP 126: the active step reports current; its arrow is drawn only.
    #[test]
    fn the_active_step_reports_current() {
        use crate::style::AccessCurrent;
        let node: WidgetNode<Msg> = stepper::<Msg>().step("Cart").step("Pay").active(1).into();
        let children = node.children();
        assert!(crate::foundations::icon::is_icon(
            &children[2],
            acmeui_widgets::IconName::ChevronRight
        ));
        let WidgetNode::Label(pay) = &children[3] else {
            panic!("expected the active step");
        };
        assert_eq!(pay.text, "Pay");
        assert_eq!(
            pay.style.access.as_ref().and_then(|a| a.current),
            Some(AccessCurrent::Step)
        );
        assert!(
            children[0].access_state().is_none(),
            "other steps report nothing"
        );
    }

    #[test]
    fn stepper_single_step() {
        let node: WidgetNode<Msg> = stepper::<Msg>().step("Only").into();
        let layout = node.to_layout(NodeId::new(1));
        // The only step is active: arrow + step.
        assert_eq!(layout.children.len(), 2);
    }

    #[test]
    fn stepper_builds_row() {
        let node: WidgetNode<Msg> = stepper::<Msg>().step("A").step("B").build();
        assert!(matches!(node, WidgetNode::Row(_)));
    }

    /// ROADMAP 150: the row centres its children, so the drawn chevron sits
    /// level with the step labels.
    #[test]
    fn the_row_centres_the_chevron_with_the_labels() {
        let node: WidgetNode<Msg> = stepper::<Msg>().step("Cart").step("Pay").active(1).into();
        let WidgetNode::Row(row) = &node else {
            panic!("expected a row");
        };
        assert_eq!(row.style.align_items, Some(crate::AlignItems::Center));
    }
}
