//! Notification — desktop notification overlay with title, description, and actions.
//! Aligns with Ant Design Notification component.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// Notification placement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NotificationPlacement {
    #[default]
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
}

/// Notification type/tone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NotificationType {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl NotificationType {
    /// A text glyph for this type. Since ROADMAP 140 the notification
    /// draws a named vector icon instead; this stays for callers' own text.
    pub fn icon_char(&self) -> &'static str {
        match self {
            Self::Info => "ℹ",
            Self::Success => "✓",
            Self::Warning => "⚠",
            Self::Error => "✗",
        }
    }
}

/// Builder for a desktop notification.
pub struct NotificationBuilder<M> {
    pub id: WidgetKey,
    pub title: String,
    pub description: Option<String>,
    pub notification_type: NotificationType,
    pub placement: NotificationPlacement,
    pub duration_secs: Option<u32>,
    pub on_close: Option<M>,
    pub action_label: Option<String>,
    pub on_action: Option<M>,
}

/// Create a notification builder.
pub fn notification<M: Clone + 'static>(title: impl Into<String>) -> NotificationBuilder<M> {
    NotificationBuilder {
        id: WidgetKey::from("notification"),
        title: title.into(),
        description: None,
        notification_type: NotificationType::default(),
        placement: NotificationPlacement::default(),
        duration_secs: Some(5),
        on_close: None,
        action_label: None,
        on_action: None,
    }
}

impl<M: Clone + 'static> NotificationBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn notification_type(mut self, value: NotificationType) -> Self {
        self.notification_type = value;
        self
    }

    pub fn placement(mut self, value: NotificationPlacement) -> Self {
        self.placement = value;
        self
    }

    pub fn duration(mut self, secs: u32) -> Self {
        self.duration_secs = Some(secs);
        self
    }

    pub fn on_close(mut self, msg: M) -> Self {
        self.on_close = Some(msg);
        self
    }

    pub fn action(mut self, label: impl Into<String>, msg: M) -> Self {
        self.action_label = Some(label.into());
        self.on_action = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<NotificationBuilder<M>> for WidgetNode<M> {
    fn from(b: NotificationBuilder<M>) -> Self {
        // ROADMAP 140: a named vector icon in the status colour, not text.
        use crate::style::ColorToken;
        let (icon, token, name) = match b.notification_type {
            NotificationType::Info => (crate::IconName::Info, ColorToken::Info, "Info"),
            NotificationType::Success => (crate::IconName::Success, ColorToken::Success, "Success"),
            NotificationType::Warning => (crate::IconName::Warning, ColorToken::Warning, "Warning"),
            NotificationType::Error => (crate::IconName::Error, ColorToken::Danger, "Error"),
        };
        let icon = crate::foundations::icon::status_icon::<M>(icon, token, name, 20.0);

        let mut content = crate::column::<M>().gap(4.0).child(crate::label(b.title));
        if let Some(desc) = b.description {
            content = content.child(crate::label(desc));
        }

        // ROADMAP 124: button keys carry the notification id; fixed keys gave
        // two notifications the same retained identity.
        let action_key = format!("{}_action", b.id.as_str());
        let close_key = format!("{}_close", b.id.as_str());
        let mut card = crate::card::<M>()
            .key(b.id)
            .variant(acmeui_widgets::CardVariant::Elevated)
            .padding(16.0)
            .gap(12.0);

        let body = crate::row::<M>()
            .gap(12.0)
            .child(icon)
            .child(content.build())
            .build();
        card = card.child(body);

        if let (Some(label), Some(msg)) = (b.action_label, b.on_action) {
            let btn = crate::button(action_key.as_str(), label).on_click(msg);
            card = card.child(btn);
        }
        if let Some(msg) = b.on_close {
            let close = crate::button(close_key.as_str(), "")
                .leading_icon(acmeui_widgets::IconName::Close)
                .with_accessible_name("Close")
                .on_click(msg);
            card = card.child(close);
        }
        card.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Close,
        Act,
    }

    #[test]
    fn notification_produces_card() {
        let node: WidgetNode<Msg> = notification("Alert").into();
        assert!(matches!(node, WidgetNode::Card(_)));
    }

    #[test]
    fn notification_with_description() {
        let node: WidgetNode<Msg> = notification("Title").description("Details here").into();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card");
        };
        assert!(!c.children.is_empty());
    }

    #[test]
    fn notification_with_action_and_close() {
        let node: WidgetNode<Msg> = notification("N")
            .action("Undo", Msg::Act)
            .on_close(Msg::Close)
            .into();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card");
        };
        // body + action + close = 3
        assert_eq!(c.children.len(), 3);
    }

    /// ROADMAP 140: the notification draws a named vector icon.
    #[test]
    fn notifications_draw_named_status_icons() {
        use crate::foundations::icon::{draws_icon, status_icon_name};
        for (kind, icon, name) in [
            (NotificationType::Info, crate::IconName::Info, "Info"),
            (
                NotificationType::Success,
                crate::IconName::Success,
                "Success",
            ),
            (
                NotificationType::Warning,
                crate::IconName::Warning,
                "Warning",
            ),
            (NotificationType::Error, crate::IconName::Error, "Error"),
        ] {
            let node: WidgetNode<Msg> = notification("N").notification_type(kind).into();
            let body = &node.children()[0];
            assert!(draws_icon(&body.children()[0], icon), "{kind:?}");
            assert_eq!(status_icon_name(&body.children()[0]), Some(name));
        }
    }

    #[test]
    fn notification_type_icons() {
        assert_eq!(NotificationType::Success.icon_char(), "✓");
        assert_eq!(NotificationType::Error.icon_char(), "✗");
    }

    /// ROADMAP 124: the action and close button keys carry the id.
    #[test]
    fn button_keys_carry_the_id() {
        #[derive(Clone, Debug, PartialEq)]
        enum Keyed {
            Undo,
            Close,
        }
        let node: WidgetNode<Keyed> = notification("Saved")
            .key("toast")
            .action("Undo", Keyed::Undo)
            .on_close(Keyed::Close)
            .into();
        let keys: Vec<_> = node
            .children()
            .iter()
            .filter_map(|child| child.key().map(|k| k.as_str().to_string()))
            .collect();
        assert_eq!(keys, ["toast_action", "toast_close"]);
    }
}

#[cfg(test)]
#[path = "notification_tests.rs"]
mod conversion_tests;
