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
        // ROADMAP 202: a muted chevron joins each pair of steps, and the
        // active step is in the primary token with the steps after it muted.
        // The chevron marked only the active step, and the separators between
        // steps had no width in a row, so "Cart › Pay Done" read unevenly.
        use crate::style::{AccessCurrent, ColorToken, Styled};
        for (i, step_label) in self.steps.iter().enumerate() {
            if i > 0 {
                row = row.child(crate::foundations::icon::token_icon::<M>(
                    acmeui_widgets::IconName::ChevronRight,
                    CHEVRON_SIZE,
                    ColorToken::MutedForeground,
                ));
            }
            // ROADMAP 126: the active step reports current.
            let step = crate::label_builder::<M>(step_label.clone());
            row = row.child(match i.cmp(&self.active_step) {
                std::cmp::Ordering::Less => step.build(),
                std::cmp::Ordering::Equal => step
                    .text_color(ColorToken::Primary)
                    .access_current(AccessCurrent::Step)
                    .build(),
                std::cmp::Ordering::Greater => step.text_color(ColorToken::MutedForeground).build(),
            });
        }
        row.build()
    }
}

/// The chevron between steps (ROADMAP 202).
const CHEVRON_SIZE: f32 = 14.0;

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
        // ROADMAP 202: step1 + chevron + step2 + chevron + step3 = 5 children
        assert_eq!(layout.children.len(), 5);
    }

    /// ROADMAP 126: the active step reports current. ROADMAP 202: a chevron
    /// joins each pair of steps.
    #[test]
    fn the_active_step_reports_current() {
        use crate::style::AccessCurrent;
        let node: WidgetNode<Msg> = stepper::<Msg>().step("Cart").step("Pay").active(1).into();
        let children = node.children();
        assert!(crate::foundations::icon::is_icon(
            &children[1],
            acmeui_widgets::IconName::ChevronRight
        ));
        let WidgetNode::Label(pay) = &children[2] else {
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
        // ROADMAP 202: one step and no chevron.
        assert_eq!(layout.children.len(), 1);
    }

    #[test]
    fn stepper_builds_row() {
        let node: WidgetNode<Msg> = stepper::<Msg>().step("A").step("B").build();
        assert!(matches!(node, WidgetNode::Row(_)));
    }

    /// ROADMAP 202: steps before the active one are plain, the active one is
    /// primary and the later ones muted; a muted chevron joins each pair.
    #[test]
    fn steps_are_joined_by_chevrons_and_coloured_by_progress() {
        use crate::style::ColorToken;
        let node: WidgetNode<Msg> = stepper::<Msg>()
            .step("Cart")
            .step("Pay")
            .step("Ship")
            .step("Done")
            .active(1)
            .into();
        let children = node.children();
        let inks: Vec<_> = children
            .iter()
            .step_by(2)
            .map(|n| match n {
                WidgetNode::Label(l) => (l.text.as_str(), l.style.text_color),
                other => panic!("expected a step, got {other:?}"),
            })
            .collect();
        assert_eq!(
            inks,
            [
                ("Cart", None),
                ("Pay", Some(ColorToken::Primary)),
                ("Ship", Some(ColorToken::MutedForeground)),
                ("Done", Some(ColorToken::MutedForeground)),
            ]
        );
        for chevron in children.iter().skip(1).step_by(2) {
            assert!(crate::foundations::icon::is_icon(
                chevron,
                acmeui_widgets::IconName::ChevronRight
            ));
        }
        assert_eq!(children.len(), 7);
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
