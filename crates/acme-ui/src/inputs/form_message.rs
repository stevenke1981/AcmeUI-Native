//! FormMessage component.
//!
//! A helper text component for forms that shows validation messages with
//! tone-specific icons and default styling.
//!
//! Renders as a Row with an optional tone icon and a small label. Since
//! ROADMAP 141 the icon is a named vector icon, not a text glyph.

use acmeui_widgets::*;
use std::marker::PhantomData;

/// A tone's icon, ink and accessible name (ROADMAP 141), in place of the
/// "ℹ / ✓ / ⚠ / ✕" characters.
fn tone_icon(tone: crate::Tone) -> (crate::IconName, crate::style::ColorToken, &'static str) {
    use crate::IconName;
    use crate::style::ColorToken;
    match tone {
        crate::Tone::Neutral => (IconName::Info, ColorToken::Foreground, "Notice"),
        crate::Tone::Primary => (IconName::Info, ColorToken::Primary, "Info"),
        crate::Tone::Success => (IconName::Success, ColorToken::Success, "Success"),
        crate::Tone::Warning => (IconName::Warning, ColorToken::Warning, "Warning"),
        crate::Tone::Danger => (IconName::Error, ColorToken::Danger, "Error"),
        crate::Tone::Info => (IconName::Info, ColorToken::Info, "Info"),
    }
}

/// Builder for a FormMessage component.
pub struct FormMessageBuilder<M> {
    pub text: String,
    pub tone: crate::Tone,
    pub size: crate::ControlSize,
    pub icon: bool,
    _phantom: PhantomData<M>,
}

/// Create a new FormMessage builder.
///
/// Defaults: tone=Neutral, size=Md, icon=false.
pub fn form_message<M: Clone + 'static>() -> FormMessageBuilder<M> {
    FormMessageBuilder {
        text: String::new(),
        tone: crate::Tone::Neutral,
        size: crate::ControlSize::Md,
        icon: false,
        _phantom: PhantomData,
    }
}

impl<M: Clone + 'static> FormMessageBuilder<M> {
    /// Set the message text.
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = value.into();
        self
    }

    /// Set the tone explicitly.
    pub fn tone(mut self, value: crate::Tone) -> Self {
        self.tone = value;
        self
    }

    /// Convenience: set tone to Success.
    pub fn success(mut self) -> Self {
        self.tone = crate::Tone::Success;
        self
    }

    /// Convenience: set tone to Warning.
    pub fn warning(mut self) -> Self {
        self.tone = crate::Tone::Warning;
        self
    }

    /// Convenience: set tone to Danger.
    pub fn danger(mut self) -> Self {
        self.tone = crate::Tone::Danger;
        self
    }

    /// Set the control size (default `Md`).
    pub fn size(mut self, value: crate::ControlSize) -> Self {
        self.size = value;
        self
    }

    /// Show or hide the tone icon before the message text.
    pub fn with_icon(mut self, value: bool) -> Self {
        self.icon = value;
        self
    }
}

impl<M: Clone + 'static> From<FormMessageBuilder<M>> for WidgetNode<M> {
    fn from(b: FormMessageBuilder<M>) -> Self {
        use crate::style::Styled;
        let mut row = row::<M>().gap(4.0).items_center();
        // ROADMAP 171: the text and icon follow `size`; Md stays 12 / 14 px.
        let (text_size, icon_size) = match b.size {
            crate::ControlSize::Xs => (11.0, 12.0),
            crate::ControlSize::Sm | crate::ControlSize::Md => (12.0, 14.0),
            crate::ControlSize::Lg => (14.0, 16.0),
            crate::ControlSize::Xl => (16.0, 18.0),
        };

        // Optional tone icon: named, because the tone is not in the text.
        if b.icon {
            let (icon, token, name) = tone_icon(b.tone);
            row = row.child(crate::foundations::icon::status_icon::<M>(
                icon, token, name, icon_size,
            ));
        }

        // Message text — use a slightly smaller font (12 px ≈ caption)
        row = row.child(label_with_size::<M>(b.text, text_size));

        row.build()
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
    fn form_message_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = form_message().text("This is a message").into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Row);
        assert!(!layout.children.is_empty());
        for child in &layout.children {
            assert!(child.children.is_empty());
            assert_ne!(child.style.min_height, Length::px(0.0));
        }
    }

    #[test]
    fn form_message_builder_defaults() {
        let f = form_message::<TestMsg>();
        assert!(f.text.is_empty());
        assert_eq!(f.tone, crate::Tone::Neutral);
        assert!(!f.icon);
    }

    #[test]
    fn form_message_without_icon_has_single_label() {
        let node: WidgetNode<TestMsg> = form_message().text("Required field").into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row");
        };
        // No icon, so only the message label
        assert_eq!(container.children.len(), 1);
        let WidgetNode::Label(lbl) = &container.children[0] else {
            panic!("expected Label");
        };
        assert_eq!(lbl.text, "Required field");
        assert_eq!(lbl.font_size, Some(12.0));
    }

    #[test]
    fn form_message_with_icon_shows_tone_icon_and_text() {
        let node: WidgetNode<TestMsg> = form_message()
            .text("Warning!")
            .warning()
            .with_icon(true)
            .into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row");
        };
        assert_eq!(container.children.len(), 2);
        // ROADMAP 141: the tone icon is a named vector icon.
        let icon = &container.children[0];
        assert!(crate::foundations::icon::draws_icon(
            icon,
            crate::IconName::Warning
        ));
        assert_eq!(
            crate::foundations::icon::status_icon_name(icon),
            Some("Warning")
        );
        let WidgetNode::Label(lbl) = &container.children[1] else {
            panic!("expected Label text");
        };
        assert_eq!(lbl.text, "Warning!");
    }

    #[test]
    fn form_message_tone_helpers() {
        let f_success = form_message::<TestMsg>().success();
        assert_eq!(f_success.tone, crate::Tone::Success);

        let f_warning = form_message::<TestMsg>().warning();
        assert_eq!(f_warning.tone, crate::Tone::Warning);

        let f_danger = form_message::<TestMsg>().danger();
        assert_eq!(f_danger.tone, crate::Tone::Danger);
    }

    #[test]
    fn form_message_tone_icons() {
        use crate::foundations::icon::{draws_icon, status_icon_name};
        use crate::{IconName, Tone};
        for (tone, icon, name) in [
            (Tone::Neutral, IconName::Info, "Notice"),
            (Tone::Primary, IconName::Info, "Info"),
            (Tone::Success, IconName::Success, "Success"),
            (Tone::Warning, IconName::Warning, "Warning"),
            (Tone::Danger, IconName::Error, "Error"),
            (Tone::Info, IconName::Info, "Info"),
        ] {
            let node: WidgetNode<TestMsg> =
                form_message().text("m").tone(tone).with_icon(true).into();
            let mark = &node.children()[0];
            assert!(draws_icon(mark, icon), "{tone:?}");
            assert_eq!(status_icon_name(mark), Some(name));
        }
    }

    /// ROADMAP 171: the text and the tone icon follow `size`; Md is 12 / 14.
    #[test]
    fn the_text_and_icon_follow_size() {
        for (size, text_px, icon_px) in [
            (crate::ControlSize::Xs, 11.0, 12.0),
            (crate::ControlSize::Md, 12.0, 14.0),
            (crate::ControlSize::Xl, 16.0, 18.0),
        ] {
            let node: WidgetNode<TestMsg> = form_message()
                .text("Saved")
                .with_icon(true)
                .size(size)
                .into();
            let [icon, WidgetNode::Label(text)] = node.children() else {
                panic!("expected icon and text");
            };
            assert_eq!(text.font_size, Some(text_px), "{size:?}");
            let WidgetNode::Canvas(icon) = icon else {
                panic!("expected the icon canvas, got {icon:?}");
            };
            assert_eq!(icon.width, Some(icon_px), "{size:?}");
        }
    }
}
