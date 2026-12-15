//! Toast/Snackbar — wrapping message with optional typed actions.
//!
//! Stateless composition: the host owns visibility, bottom placement and expiry.
//! `duration_ms` is scheduling metadata; building a widget starts no timer.

use crate::{Tone, WidgetNode};
use acmeui_core::WidgetKey;
use acmeui_layout::Length;
use acmeui_widgets::style::Styled;

/// Builder for a toast notification.
pub struct ToastBuilder<M> {
    pub id: WidgetKey,
    pub action: Option<(String, M)>,
    pub on_dismiss: Option<M>,
    pub message: String,
    pub tone: Tone,
    pub duration_ms: u64,
    pub dismissible: bool,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a toast builder.
pub fn toast<M: Clone + 'static>(message: impl Into<String>) -> ToastBuilder<M> {
    ToastBuilder {
        id: WidgetKey::from("toast"),
        action: None,
        on_dismiss: None,
        message: message.into(),
        tone: Tone::Neutral,
        duration_ms: 3000,
        dismissible: true,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone> ToastBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    /// Add an independent action (for example Undo).
    pub fn action(mut self, label: impl Into<String>, message: M) -> Self {
        self.action = Some((label.into(), message));
        self
    }

    /// Message emitted by the close button when `dismissible` is true.
    pub fn on_dismiss(mut self, message: M) -> Self {
        self.on_dismiss = Some(message);
        self
    }

    /// Set the semantic tone (affects the icon).
    pub fn tone(mut self, value: Tone) -> Self {
        self.tone = value;
        self
    }

    /// Preferred display duration in milliseconds; the host schedules expiry.
    pub fn duration_ms(mut self, ms: u64) -> Self {
        self.duration_ms = ms;
        self
    }

    /// Set whether the toast can be dismissed.
    pub fn dismissible(mut self, value: bool) -> Self {
        self.dismissible = value;
        self
    }

    /// Build the widget node tree.
    ///
    /// Renders a `Card` with a named status icon, the message label, and
    /// optional action and close buttons.
    pub fn build(self) -> WidgetNode<M> {
        // ROADMAP 140: a named vector icon in the tone's colour, not text.
        use crate::style::ColorToken;
        let (icon, token, name) = match self.tone {
            Tone::Neutral => (crate::IconName::Info, ColorToken::Foreground, "Notice"),
            Tone::Primary => (crate::IconName::Check, ColorToken::Primary, "Done"),
            Tone::Success => (crate::IconName::Success, ColorToken::Success, "Success"),
            Tone::Warning => (crate::IconName::Warning, ColorToken::Warning, "Warning"),
            Tone::Danger => (crate::IconName::Error, ColorToken::Danger, "Error"),
            Tone::Info => (crate::IconName::Info, ColorToken::Info, "Info"),
        };

        let id = self.id.as_str();
        let body = crate::row::<M>()
            .key(format!("{id}__content"))
            .w(Length::Percent(1.0))
            .gap(8.0)
            .child(crate::foundations::icon::status_icon::<M>(
                icon, token, name, 20.0,
            ))
            .child(
                crate::label_builder(self.message)
                    // Screen readers announce the message when it appears:
                    // danger and warning interrupt, other tones wait.
                    .live(match self.tone {
                        Tone::Danger | Tone::Warning => acmeui_widgets::LivePoliteness::Assertive,
                        _ => acmeui_widgets::LivePoliteness::Polite,
                    })
                    .wrap(crate::LabelWrap::Character)
                    .min_w(Length::px(0.0))
                    .flex_1()
                    .flex_shrink(1.0)
                    .build(),
            );
        let mut card = crate::card::<M>()
            .key(self.id.clone())
            .variant(crate::CardVariant::Outlined)
            .w(Length::Percent(1.0))
            .padding(8.0)
            .gap(8.0)
            .child(body);
        if self.action.is_some() || self.dismissible {
            let mut footer = crate::row::<M>()
                .key(format!("{id}__actions"))
                .w(Length::Percent(1.0))
                .gap(8.0);
            if let Some((label, message)) = self.action {
                footer = footer.child(
                    crate::button(format!("{id}__action"), label)
                        .variant(crate::ButtonVariant::Ghost)
                        .h(Length::px(44.0))
                        .min_w(Length::px(0.0))
                        .max_w(Length::Percent(1.0))
                        .flex_shrink(1.0)
                        .on_click(message),
                );
            }
            if self.dismissible {
                let close = crate::button(format!("{id}__dismiss"), "")
                    .leading_icon(acmeui_widgets::IconName::Close)
                    .with_accessible_name("Dismiss")
                    .variant(crate::ButtonVariant::Ghost)
                    .w(Length::px(44.0))
                    .h(Length::px(44.0))
                    .flex_shrink(0.0);
                footer = footer.child(if let Some(message) = self.on_dismiss {
                    close.on_click(message)
                } else {
                    close.into()
                });
            }
            card = card.child(footer);
        }
        card.build()
    }
}

impl<M: Clone + 'static> From<ToastBuilder<M>> for WidgetNode<M> {
    fn from(b: ToastBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
#[path = "toast_tests.rs"]
mod acceptance_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WidgetNode;
    use acmeui_core::NodeId;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn toast_has_non_zero_layout_rect() {
        let node: WidgetNode<Msg> = toast::<Msg>("File saved")
            .tone(Tone::Success)
            .duration_ms(5000)
            .dismissible(true)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        // Body and footer: icon/message row, then independent close button.
        assert_eq!(layout.children.len(), 2);
        let row = &layout.children[0];
        assert_eq!(row.children.len(), 2);
        assert_eq!(layout.children[1].children.len(), 1);
    }

    #[test]
    fn toast_non_dismissible() {
        let node: WidgetNode<Msg> = toast::<Msg>("Info").dismissible(false).into();
        let layout = node.to_layout(NodeId::new(1));
        let row = &layout.children[0];
        // Icon + message only = 2 children
        assert_eq!(row.children.len(), 2);
    }

    #[test]
    fn toast_default_duration() {
        let t = toast::<Msg>("Hello");
        assert_eq!(t.duration_ms, 3000);
    }

    #[test]
    fn toast_default_tone() {
        let t = toast::<Msg>("Hi");
        assert_eq!(t.tone, Tone::Neutral);
    }

    /// (text, live politeness) of every label in the toast.
    fn labels(node: &WidgetNode<Msg>) -> Vec<(String, Option<acmeui_widgets::LivePoliteness>)> {
        let mut out = Vec::new();
        fn walk(
            node: &WidgetNode<Msg>,
            out: &mut Vec<(String, Option<acmeui_widgets::LivePoliteness>)>,
        ) {
            if let WidgetNode::Label(label) = node {
                out.push((label.text.clone(), label.live));
            }
            node.children().iter().for_each(|child| walk(child, out));
        }
        walk(node, &mut out);
        out
    }

    #[test]
    fn the_message_is_a_live_region_whose_urgency_follows_the_tone() {
        use acmeui_widgets::LivePoliteness::{Assertive, Polite};
        for (tone, live) in [
            (Tone::Neutral, Polite),
            (Tone::Primary, Polite),
            (Tone::Success, Polite),
            (Tone::Info, Polite),
            (Tone::Warning, Assertive),
            (Tone::Danger, Assertive),
        ] {
            let node: WidgetNode<Msg> = toast::<Msg>("Saved").tone(tone).build();
            let labels = labels(&node);
            assert!(
                labels.contains(&("Saved".to_string(), Some(live))),
                "{tone:?}: {labels:?}"
            );
            assert_eq!(
                labels.iter().filter(|(_, live)| live.is_some()).count(),
                1,
                "only the message is announced, not the icon"
            );
        }
    }
}
