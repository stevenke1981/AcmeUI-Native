//! PinInput (OTP/PIN code) component.
//!
//! Renders as a Row of digit boxes. Filled cards for entered positions,
//! outlined cards for empty positions, with a 6px gap between boxes.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

/// Builder for a PinInput component.
pub struct PinInputBuilder<M> {
    pub id: WidgetKey,
    pub length: usize,
    pub value: String,
    pub disabled: bool,
    pub masked: bool,
    pub on_complete: Option<M>,
    pub on_change: Option<M>,
}

/// Create a new PinInput builder.
pub fn pin_input<M: Clone + 'static>(id: impl Into<WidgetKey>) -> PinInputBuilder<M> {
    PinInputBuilder {
        id: id.into(),
        length: 4,
        value: String::new(),
        disabled: false,
        masked: false,
        on_complete: None,
        on_change: None,
    }
}

impl<M: Clone + 'static> PinInputBuilder<M> {
    /// Set the number of digit boxes (default 4, clamped to max 8).
    pub fn length(mut self, value: usize) -> Self {
        self.length = value.min(8);
        self
    }

    /// Set the current value (entered digits).
    pub fn value(mut self, v: impl Into<String>) -> Self {
        self.value = v.into();
        self
    }

    /// Set whether the input is disabled.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// Set whether digits are masked with "•" (default false).
    pub fn masked(mut self, value: bool) -> Self {
        self.masked = value;
        self
    }

    /// Set the message dispatched when all digits are entered.
    pub fn on_complete(mut self, msg: M) -> Self {
        self.on_complete = Some(msg);
        self
    }

    /// Set the message dispatched when the value changes.
    pub fn on_change(mut self, msg: M) -> Self {
        self.on_change = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<PinInputBuilder<M>> for WidgetNode<M> {
    fn from(b: PinInputBuilder<M>) -> Self {
        // ROADMAP 165: each cell is a 40 x 48 box with its digit centred, as
        // in `input_otp`; empty cells shrank to their padding before. A
        // disabled input outlines every cell and mutes its digits.
        // `on_change` and `on_complete` still wait on the value-message API
        // decision.
        use crate::style::{ColorToken, Styled};
        let chars: Vec<char> = b.value.chars().collect();
        let mut row_builder = row::<M>().key(b.id).gap(6.0);

        for i in 0..b.length {
            let filled = chars.get(i).map(|c| if b.masked { '•' } else { *c });
            let mut cell = card::<M>()
                .variant(if filled.is_some() && !b.disabled {
                    CardVariant::Interactive
                } else {
                    CardVariant::Outlined
                })
                .padding(0.0)
                .w(crate::Length::Px(CELL_WIDTH))
                .h(crate::Length::Px(CELL_HEIGHT))
                .items_center()
                .justify_center();
            if let Some(c) = filled {
                let mut digit = crate::label_builder::<M>(c.to_string());
                if b.disabled {
                    digit = digit.text_color(ColorToken::MutedForeground);
                }
                cell = cell.child(digit.build());
            }
            row_builder = row_builder.child(cell.build());
        }

        row_builder.build()
    }
}

/// The size of one PIN cell, as in `input_otp` (ROADMAP 165).
const CELL_WIDTH: f32 = 40.0;
const CELL_HEIGHT: f32 = 48.0;

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::NodeId;
    use acmeui_layout::LayoutKind;

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn pin_input_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = pin_input("pin1").length(4).value("12").into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Row);
        assert_eq!(layout.children.len(), 4);
    }

    #[test]
    fn pin_input_builder_defaults() {
        let p = pin_input::<TestMsg>("p");
        assert_eq!(p.length, 4);
        assert!(p.value.is_empty());
        assert!(!p.disabled);
        assert!(!p.masked);
        assert!(p.on_complete.is_none());
        assert!(p.on_change.is_none());
    }

    #[test]
    fn pin_input_length_capped_at_8() {
        let p = pin_input::<TestMsg>("p").length(12);
        assert_eq!(p.length, 8);
    }

    #[test]
    fn pin_input_shows_filled_boxes_for_entered_digits() {
        let node: WidgetNode<TestMsg> = pin_input("pin").length(4).value("123").into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row");
        };
        assert_eq!(container.children.len(), 4);
        // First 3 children should be filled Cards (Interactive variant)
        for i in 0..3 {
            let WidgetNode::Card(card) = &container.children[i] else {
                panic!("expected Card at position {i}");
            };
            assert_eq!(card.variant, CardVariant::Interactive);
        }
        // Last child should be an outlined Card
        let WidgetNode::Card(card) = &container.children[3] else {
            panic!("expected Card at position 3");
        };
        assert_eq!(card.variant, CardVariant::Outlined);
    }

    #[test]
    fn pin_input_shows_masked_digits() {
        let node: WidgetNode<TestMsg> =
            pin_input("pin").length(4).value("1234").masked(true).into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row");
        };
        // Each box should contain a "•" label
        for child in &container.children {
            let WidgetNode::Card(card) = child else {
                panic!("expected Card");
            };
            let WidgetNode::Label(lbl) = &card.children[0] else {
                panic!("expected Label in Card");
            };
            assert_eq!(lbl.text, "•");
        }
    }

    /// ROADMAP 165: every cell is a 40 x 48 box, empty cells hold nothing,
    /// and a disabled input outlines every cell and mutes its digits.
    #[test]
    fn cells_have_a_fixed_size_and_disabled_mutes_them() {
        for disabled in [false, true] {
            let node: WidgetNode<TestMsg> = pin_input("pin")
                .length(4)
                .value("12")
                .disabled(disabled)
                .into();
            let WidgetNode::Row(row) = &node else {
                panic!("expected Row");
            };
            for (i, child) in row.children.iter().enumerate() {
                let WidgetNode::Card(cell) = child else {
                    panic!("expected Card at {i}");
                };
                assert_eq!(cell.style.width, Some(crate::Length::Px(40.0)));
                assert_eq!(cell.style.height, Some(crate::Length::Px(48.0)));
                let expected = if i < 2 && !disabled {
                    CardVariant::Interactive
                } else {
                    CardVariant::Outlined
                };
                assert_eq!(cell.variant, expected, "cell {i}, disabled {disabled}");
                if i < 2 {
                    let WidgetNode::Label(digit) = &cell.children[0] else {
                        panic!("expected the digit");
                    };
                    assert_eq!(digit.text, (i + 1).to_string());
                    let muted = disabled.then_some(crate::style::ColorToken::MutedForeground);
                    assert_eq!(digit.style.text_color, muted);
                } else {
                    assert!(cell.children.is_empty(), "empty cell {i} holds nothing");
                }
            }
        }
    }
}
