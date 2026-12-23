//! TimePicker component — hour/minute selector with spinners.
//!
//! When open, renders a Row of three Columns: an hour spinner, a ":", and a
//! minute spinner. Each spinner is a Column with an up-chevron button, the
//! current value Card, and a down-chevron button. When closed, collapses to a single Card showing
//! "HH:MM".

use super::value::{Part, clickable, closed, send};
use crate::*;

/// Builder for a TimePicker component.
pub struct TimePickerBuilder<M> {
    pub id: WidgetKey,
    pub hour: u32,
    pub minute: u32,
    pub open: bool,
    pub on_change: Option<M>,
    /// See [`Self::on_value`].
    pub on_value: Option<fn(u32, u32) -> M>,
    /// See [`Self::on_toggle`].
    pub on_toggle: Option<M>,
}

/// Create a new TimePicker builder. Defaults to 00:00, closed.
pub fn time_picker<M: Clone + 'static>(id: impl Into<WidgetKey>) -> TimePickerBuilder<M> {
    TimePickerBuilder {
        id: id.into(),
        hour: 0,
        minute: 0,
        open: false,
        on_change: None,
        on_value: None,
        on_toggle: None,
    }
}

impl<M: Clone + 'static> TimePickerBuilder<M> {
    /// Set the hour (0-23).
    pub fn hour(mut self, value: u32) -> Self {
        self.hour = value;
        self
    }

    /// Set the minute (0-59).
    pub fn minute(mut self, value: u32) -> Self {
        self.minute = value;
        self
    }

    /// Set whether the spinner popup is open.
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }

    /// Set the message dispatched when the time changes.
    pub fn on_change(mut self, msg: M) -> Self {
        self.on_change = Some(msg);
        self
    }

    /// Send `f(hour, minute)` when a stepper is clicked, with the new time
    /// (ROADMAP 237). Hours wrap at 24 and minutes at 60, without changing the
    /// hour. It takes the place of `on_change`.
    pub fn on_value(mut self, f: fn(u32, u32) -> M) -> Self {
        self.on_value = Some(f);
        self
    }

    /// Send `msg` when the closed picker, or a value of the open one, is
    /// clicked, to open or close it (ROADMAP 237). The host owns `open`.
    pub fn on_toggle(mut self, msg: M) -> Self {
        self.on_toggle = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<TimePickerBuilder<M>> for WidgetNode<M> {
    fn from(b: TimePickerBuilder<M>) -> Self {
        let id_str = b.id.as_str().to_string();

        // Closed: single Card showing "HH:MM".
        if !b.open {
            let display = format!("{:02}:{:02}", b.hour, b.minute);
            let field = card::<M>()
                .variant(CardVariant::Outlined)
                .padding(8.0)
                .child(label::<M>(display));
            return closed(field, b.id, b.on_toggle);
        }

        // Open: hour spinner, ":", minute spinner. ROADMAP 151: the
        // steppers draw ChevronUp / ChevronDown icons, not "▲" / "▼"
        // glyphs.
        // ROADMAP 237: the steppers send the new time; they sent nothing.
        let (hour, minute) = (b.hour % 24, b.minute % 60);
        let message = |h: u32, m: u32| {
            b.on_value
                .map(|f| f(h % 24, m % 60))
                .or(b.on_change.clone())
        };
        let hour_spinner = column::<M>()
            .gap(2.0)
            .child(send(
                button::<M>(format!("{id_str}-hour-up").as_str(), "")
                    .leading_icon(acmeui_widgets::IconName::ChevronUp)
                    .with_accessible_name("Increase hour"),
                message(hour + 1, minute),
            ))
            .child(clickable(
                card::<M>()
                    .padding(4.0)
                    .variant(CardVariant::Outlined)
                    .child(label::<M>(format!("{hour:02}")))
                    .build(),
                format!("{id_str}-hour"),
                Part::Opens(true),
                b.on_toggle.clone(),
            ))
            .child(send(
                button::<M>(format!("{id_str}-hour-down").as_str(), "")
                    .leading_icon(acmeui_widgets::IconName::ChevronDown)
                    .with_accessible_name("Decrease hour"),
                message(hour + 23, minute),
            ));

        let colon = column::<M>().child(label::<M>(":"));

        let minute_spinner = column::<M>()
            .gap(2.0)
            .child(send(
                button::<M>(format!("{id_str}-min-up").as_str(), "")
                    .leading_icon(acmeui_widgets::IconName::ChevronUp)
                    .with_accessible_name("Increase minute"),
                message(hour, minute + 1),
            ))
            .child(clickable(
                card::<M>()
                    .padding(4.0)
                    .variant(CardVariant::Outlined)
                    .child(label::<M>(format!("{minute:02}")))
                    .build(),
                format!("{id_str}-min"),
                Part::Opens(true),
                b.on_toggle.clone(),
            ))
            .child(send(
                button::<M>(format!("{id_str}-min-down").as_str(), "")
                    .leading_icon(acmeui_widgets::IconName::ChevronDown)
                    .with_accessible_name("Decrease minute"),
                message(hour, minute + 59),
            ));

        // ROADMAP 151: centred, so the ":" sits level with the values.
        crate::style::Styled::items_center(row::<M>().key(b.id).gap(8.0))
            .child(hour_spinner)
            .child(colon)
            .child(minute_spinner)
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
    use acmeui_layout::LayoutKind;

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn time_picker_builder_defaults() {
        let tp = time_picker::<TestMsg>("tp");
        assert_eq!(tp.hour, 0);
        assert_eq!(tp.minute, 0);
        assert!(!tp.open);
        assert!(tp.on_change.is_none());
    }

    #[test]
    fn time_picker_closed_renders_card() {
        let node: WidgetNode<TestMsg> = time_picker("tp").hour(9).minute(5).into();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card variant when closed");
        };
        assert_eq!(c.variant, CardVariant::Outlined);
        let WidgetNode::Label(l) = &c.children[0] else {
            panic!("expected Label");
        };
        assert_eq!(l.text, "09:05");
    }

    #[test]
    fn time_picker_open_renders_row_with_three_spinners() {
        let node: WidgetNode<TestMsg> = time_picker("tp").hour(14).minute(30).open(true).into();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row variant when open");
        };
        // hour spinner + colon + minute spinner = 3 children
        assert_eq!(r.children.len(), 3);

        // Hour spinner is a Column: up button, value Card, down button
        let WidgetNode::Column(hour) = &r.children[0] else {
            panic!("expected hour spinner Column");
        };
        assert_eq!(hour.children.len(), 3);
        let WidgetNode::Button(_) = &hour.children[0] else {
            panic!("expected the up Button");
        };
        let WidgetNode::Card(val) = &hour.children[1] else {
            panic!("expected value Card");
        };
        let WidgetNode::Label(l) = &val.children[0] else {
            panic!("expected Label inside value Card");
        };
        assert_eq!(l.text, "14");

        // Colon is a Column with a single Label ":"
        let WidgetNode::Column(colon_col) = &r.children[1] else {
            panic!("expected colon Column");
        };
        let WidgetNode::Label(cl) = &colon_col.children[0] else {
            panic!("expected colon Label");
        };
        assert_eq!(cl.text, ":");

        // Minute spinner value should be "30"
        let WidgetNode::Column(minute) = &r.children[2] else {
            panic!("expected minute spinner Column");
        };
        let WidgetNode::Card(mval) = &minute.children[1] else {
            panic!("expected minute value Card");
        };
        let WidgetNode::Label(ml) = &mval.children[0] else {
            panic!("expected minute Label");
        };
        assert_eq!(ml.text, "30");
    }

    #[test]
    fn time_picker_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = time_picker("tp").open(true).into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Row);
        assert!(!layout.children.is_empty());
    }

    /// ROADMAP 151: the four stepper buttons are icon-only Chevron buttons
    /// that keep their names.
    #[test]
    fn the_stepper_buttons_draw_chevron_icons() {
        use acmeui_widgets::IconName::{ChevronDown, ChevronUp};
        let node: WidgetNode<TestMsg> = time_picker("tp").open(true).into();
        let mut found = Vec::new();
        for spinner in [0, 2] {
            let column = &node.children()[spinner];
            for index in [0, 2] {
                let WidgetNode::Button(b) = &column.children()[index] else {
                    panic!("expected a stepper Button");
                };
                found.push((
                    b.label.clone(),
                    b.leading_icon,
                    b.accessible_name().map(str::to_string),
                ));
            }
        }
        let expect = |icon, name: &str| (String::new(), Some(icon), Some(name.to_string()));
        assert_eq!(
            found,
            [
                expect(ChevronUp, "Increase hour"),
                expect(ChevronDown, "Decrease hour"),
                expect(ChevronUp, "Increase minute"),
                expect(ChevronDown, "Decrease minute"),
            ]
        );
    }

    /// ROADMAP 151: the open row centres the colon with the values.
    #[test]
    fn the_open_row_centres_the_colon() {
        let node: WidgetNode<TestMsg> = time_picker("tp").open(true).into();
        let WidgetNode::Row(row) = &node else {
            panic!("expected Row");
        };
        assert_eq!(row.style.align_items, Some(crate::AlignItems::Center));
    }
}
