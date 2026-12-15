//! InputOTP — one-time password input with individual character boxes.
//! Aligns with shadcn/ui Input OTP.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// Builder for an OTP input.
pub struct InputOtpBuilder<M> {
    pub id: WidgetKey,
    pub length: usize,
    pub values: Vec<String>,
    pub on_submit: Option<M>,
}

/// Create an OTP input builder.
pub fn input_otp<M: Clone + 'static>(length: usize) -> InputOtpBuilder<M> {
    InputOtpBuilder {
        id: WidgetKey::from("input_otp"),
        length: length.max(1),
        values: Vec::new(),
        on_submit: None,
    }
}

impl<M: Clone + 'static> InputOtpBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn values(mut self, vals: Vec<impl Into<String>>) -> Self {
        self.values = vals.into_iter().map(Into::into).collect();
        self
    }

    pub fn on_submit(mut self, msg: M) -> Self {
        self.on_submit = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<InputOtpBuilder<M>> for WidgetNode<M> {
    fn from(b: InputOtpBuilder<M>) -> Self {
        let mut row = crate::row::<M>().key(b.id).gap(8.0).padding(4.0);
        // ROADMAP 155: each cell is a bordered 40 x 48 box with its digit
        // centred; an empty cell is the box alone. It showed a "□" label (a
        // glyph the golden font lacks, and read aloud) before.
        use crate::style::Styled;
        for i in 0..b.length {
            let mut cell = crate::card::<M>()
                .variant(crate::CardVariant::Outlined)
                .padding(0.0)
                .w(crate::Length::Px(40.0))
                .h(crate::Length::Px(48.0))
                .items_center()
                .justify_center();
            if let Some(value) = b.values.get(i) {
                cell = cell.child(crate::label(value.clone()));
            }
            row = row.child(cell.build());
        }
        if let Some(msg) = b.on_submit {
            row = row.on_click(msg);
        }
        row.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Submit,
    }

    #[test]
    fn input_otp_produces_row() {
        let node: WidgetNode<Msg> = input_otp(6).into();
        assert!(matches!(node, WidgetNode::Row(_)));
    }

    #[test]
    fn input_otp_has_correct_cell_count() {
        let node: WidgetNode<Msg> = input_otp(4).into();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row");
        };
        assert_eq!(r.children.len(), 4);
    }

    #[test]
    fn input_otp_min_length_one() {
        let b = input_otp::<Msg>(0);
        assert_eq!(b.length, 1);
    }

    #[test]
    fn input_otp_with_values() {
        let node: WidgetNode<Msg> = input_otp(3).values(vec!["1", "2"]).into();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row");
        };
        assert_eq!(r.children.len(), 3);
    }

    #[test]
    fn input_otp_on_submit_stores_message() {
        let b = input_otp::<Msg>(4).on_submit(Msg::Submit);
        assert_eq!(b.on_submit, Some(Msg::Submit));
    }

    /// ROADMAP 155: cells are bordered boxes; filled ones hold their digit,
    /// empty ones hold nothing instead of a "□" label.
    #[test]
    fn cells_are_bordered_boxes_and_empty_ones_hold_no_glyph() {
        let node: WidgetNode<Msg> = input_otp(3).values(vec!["1", "2"]).into();
        let cells = node.children();
        for (cell, digit) in cells.iter().zip([Some("1"), Some("2"), None]) {
            // An outlined card paints the theme's border token.
            let WidgetNode::Card(r) = cell else {
                panic!("expected a cell card");
            };
            assert_eq!(r.variant, crate::CardVariant::Outlined);
            assert_eq!(r.style.align_items, Some(crate::AlignItems::Center));
            assert_eq!(r.style.justify_content, Some(crate::JustifyContent::Center));
            let texts: Vec<&str> = r
                .children
                .iter()
                .filter_map(|c| match c {
                    WidgetNode::Label(l) => Some(l.text.as_str()),
                    _ => None,
                })
                .collect();
            assert_eq!(texts, digit.into_iter().collect::<Vec<_>>());
        }
    }
}
