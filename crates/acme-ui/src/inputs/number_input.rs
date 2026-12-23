//! NumberInput component.
//!
//! Renders as a Row with the clamped value label and Minus and Plus icon
//! buttons named "Decrease" and "Increase", 4 px apart (ROADMAP 163).

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

use super::value::send;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Format an `f64` value as a clean display string — whole numbers omit the
/// decimal part, fractional values show up to two decimal places.
fn display_value(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.2}")
    }
}

/// Drop binary rounding noise nine digits below `step`, so that 0.1 + 0.2
/// gives 0.3. Values too large to hold such digits stay as they are.
fn tidy(v: f64, step: f64) -> f64 {
    let scale = 10f64.powf(9.0 - step.log10().floor()).max(1.0);
    let scaled = v * scale;
    if scale.is_finite() && scaled.abs() < 9e15 {
        scaled.round() / scale
    } else {
        v
    }
}

// ---------------------------------------------------------------------------
// Builder
// ---------------------------------------------------------------------------

/// Builder for a NumberInput component.
pub struct NumberInputBuilder<M> {
    pub id: WidgetKey,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub disabled: bool,
    pub size: crate::ControlSize,
    pub on_change: Option<M>,
    /// See [`Self::on_value`].
    pub on_value: Option<fn(f64) -> M>,
}

/// Create a new NumberInput builder.
///
/// Defaults: value=0, min=0, max=100, step=1.
pub fn number_input<M: Clone + 'static>(id: impl Into<WidgetKey>) -> NumberInputBuilder<M> {
    NumberInputBuilder {
        id: id.into(),
        value: 0.0,
        min: 0.0,
        max: 100.0,
        step: 1.0,
        disabled: false,
        size: crate::ControlSize::Md,
        on_change: None,
        on_value: None,
    }
}

impl<M: Clone + 'static> NumberInputBuilder<M> {
    /// Set the current numeric value.
    pub fn value(mut self, v: f64) -> Self {
        self.value = v;
        self
    }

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

    /// Set whether the input is disabled.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// Set the control size (default `Md`).
    pub fn size(mut self, value: crate::ControlSize) -> Self {
        self.size = value;
        self
    }

    /// Set the message dispatched when the value changes.
    pub fn on_change(mut self, msg: M) -> Self {
        self.on_change = Some(msg);
        self
    }

    /// Send `f(value)` when a stepper is clicked, with the value one `step`
    /// away, within `min` and `max` (ROADMAP 237). It takes the place of
    /// `on_change`.
    pub fn on_value(mut self, f: fn(f64) -> M) -> Self {
        self.on_value = Some(f);
        self
    }
}

impl<M: Clone + 'static> From<NumberInputBuilder<M>> for WidgetNode<M> {
    fn from(b: NumberInputBuilder<M>) -> Self {
        // ROADMAP 163: `min` and `max` are ordered (non-finite: 0 to 100) and
        // the value is shown clamped to them. The steppers are Minus and Plus
        // icon buttons that keep their names; each is disabled at its bound,
        // and both when the input is disabled. They were "−" / "+" text
        // buttons, and min, max and disabled were never applied.
        use crate::style::Styled;
        let (mut min, mut max) = (b.min, b.max);
        if !(min.is_finite() && max.is_finite()) {
            (min, max) = (0.0, 100.0);
        }
        if min > max {
            std::mem::swap(&mut min, &mut max);
        }
        let value = if b.value.is_finite() {
            b.value.clamp(min, max)
        } else {
            min
        };
        // ROADMAP 171: the steppers follow `size`.
        let button_size = crate::inputs::icon_button::control_size_to_button_size(b.size);
        let dec_key = format!("{}-dec", b.id.as_str());
        let inc_key = format!("{}-inc", b.id.as_str());
        let value_text = display_value(value);
        let value_label = crate::label_builder::<M>(value_text)
            .text_align(crate::style::TextAlign::Center)
            .min_w(crate::Length::px(32.0))
            .build();

        // ROADMAP 237: the steppers send the next value; they sent nothing.
        let step = if b.step.is_finite() && b.step > 0.0 {
            b.step
        } else {
            1.0
        };
        let message = |next: f64| {
            let next = tidy(next, step).clamp(min, max);
            b.on_value.map(|f| f(next)).or(b.on_change.clone())
        };

        row::<M>()
            .key(b.id)
            .gap(4.0)
            .items_center()
            .child(value_label)
            .child(send(
                button::<M>(dec_key.as_str(), "")
                    .leading_icon(IconName::Minus)
                    .with_accessible_name("Decrease")
                    .size(button_size)
                    .disabled(b.disabled || value <= min),
                message(value - step),
            ))
            .child(send(
                button::<M>(inc_key.as_str(), "")
                    .leading_icon(IconName::Plus)
                    .with_accessible_name("Increase")
                    .size(button_size)
                    .disabled(b.disabled || value >= max),
                message(value + step),
            ))
            .build()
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
        Changed,
    }

    #[test]
    fn number_input_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = number_input("ni1").value(42.0).min(0.0).max(100.0).into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Row);
        // Three children: value label, decrement button, increment button
        assert_eq!(layout.children.len(), 3);
        // Label child has non-zero min_height
        let label_leaf = &layout.children[0];
        assert!(label_leaf.children.is_empty());
        assert_ne!(label_leaf.style.min_height, Length::px(0.0));
        // Button leaves have non-zero height
        for i in 1..=2 {
            assert_ne!(layout.children[i].style.height, Length::px(0.0));
        }
    }

    #[test]
    fn number_input_builder_defaults() {
        let n = number_input::<TestMsg>("n");
        assert_eq!(n.value, 0.0);
        assert_eq!(n.min, 0.0);
        assert_eq!(n.max, 100.0);
        assert_eq!(n.step, 1.0);
        assert!(!n.disabled);
        assert!(n.on_change.is_none());
    }

    #[test]
    fn number_input_structure() {
        let node: WidgetNode<TestMsg> = number_input("n")
            .value(50.0)
            .min(0.0)
            .max(200.0)
            .step(5.0)
            .into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row");
        };
        assert_eq!(container.children.len(), 3);
        // First child is the value label
        let WidgetNode::Label(lbl) = &container.children[0] else {
            panic!("expected Label");
        };
        assert_eq!(lbl.text, "50");
        // ROADMAP 163: Minus and Plus icon buttons, not "−" / "+" text.
        let WidgetNode::Button(dec) = &container.children[1] else {
            panic!("expected Button (dec)");
        };
        assert_eq!(dec.label, "");
        assert_eq!(dec.leading_icon, Some(IconName::Minus));
        assert_eq!(dec.accessible_name(), Some("Decrease"));
        let WidgetNode::Button(inc) = &container.children[2] else {
            panic!("expected Button (inc)");
        };
        assert_eq!(inc.label, "");
        assert_eq!(inc.leading_icon, Some(IconName::Plus));
        assert_eq!(inc.accessible_name(), Some("Increase"));
    }

    #[test]
    fn number_input_on_change() {
        let n = number_input::<TestMsg>("n")
            .value(10.0)
            .on_change(TestMsg::Changed);
        assert_eq!(n.value, 10.0);
        assert!(n.on_change.is_some());
    }

    #[test]
    fn number_input_displays_fractional_value() {
        let node: WidgetNode<TestMsg> = number_input("nf")
            .value(3.5)
            .min(0.0)
            .max(10.0)
            .step(0.5)
            .into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row");
        };
        let WidgetNode::Label(lbl) = &container.children[0] else {
            panic!("expected Label");
        };
        assert_eq!(lbl.text, "3.50");
    }

    /// ROADMAP 163: the value is clamped to the ordered range, each stepper
    /// is disabled at its bound, and both when the input is disabled.
    #[test]
    fn steppers_follow_the_bounds_and_the_value_is_clamped() {
        fn parts(node: &WidgetNode<TestMsg>) -> (String, bool, bool) {
            let WidgetNode::Row(row) = node else {
                panic!("expected Row");
            };
            let [
                WidgetNode::Label(l),
                WidgetNode::Button(dec),
                WidgetNode::Button(inc),
            ] = row.children.as_slice()
            else {
                panic!("expected value, dec, inc");
            };
            (l.text.clone(), dec.disabled, inc.disabled)
        }
        // (value, min, max, disabled, (shown, dec disabled, inc disabled))
        type Case = (f64, f64, f64, bool, (&'static str, bool, bool));
        let cases: [Case; 7] = [
            (5.0, 0.0, 10.0, false, ("5", false, false)),
            (0.0, 0.0, 10.0, false, ("0", true, false)),
            (10.0, 0.0, 10.0, false, ("10", false, true)),
            (50.0, 0.0, 10.0, false, ("10", false, true)),
            (-3.0, 10.0, 0.0, false, ("0", true, false)),
            (f64::NAN, 2.0, 8.0, false, ("2", true, false)),
            (5.0, 0.0, 10.0, true, ("5", true, true)),
        ];
        for (value, min, max, disabled, (text, dec, inc)) in cases {
            let node: WidgetNode<TestMsg> = number_input("n")
                .value(value)
                .min(min)
                .max(max)
                .disabled(disabled)
                .into();
            assert_eq!(
                parts(&node),
                (text.to_string(), dec, inc),
                "{value} in {min}..{max}, disabled {disabled}"
            );
        }
    }

    /// ROADMAP 171: both steppers follow `size`.
    #[test]
    fn the_steppers_follow_size() {
        for (size, button) in [
            (crate::ControlSize::Sm, ButtonSize::Small),
            (crate::ControlSize::Md, ButtonSize::Medium),
            (crate::ControlSize::Lg, ButtonSize::Large),
        ] {
            let node: WidgetNode<TestMsg> = number_input("n").size(size).into();
            let sizes: Vec<_> = node
                .children()
                .iter()
                .filter_map(|c| match c {
                    WidgetNode::Button(b) => Some(b.size),
                    _ => None,
                })
                .collect();
            assert_eq!(sizes, [button, button], "{size:?}");
        }
    }
}
