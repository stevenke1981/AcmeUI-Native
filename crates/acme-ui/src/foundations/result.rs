//! Result component — status result page with icon, title, subtitle, and extra.
//!
//! Renders a centered Column with a large status icon, a title, an optional
//! subtitle, and optional extra action content.

use crate::style::{ColorToken, Styled};
use acmeui_core::WidgetKey;
use acmeui_widgets::*;

/// Status variant for the Result component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultStatus {
    Success,
    Error,
    Info,
    Warning,
}

/// Builder for a Result component.
pub struct ResultBuilder<M> {
    pub id: WidgetKey,
    pub status: ResultStatus,
    pub title: String,
    pub subtitle: Option<String>,
    pub extra: Option<WidgetNode<M>>,
}

/// Create a new Result builder.
pub fn result<M: Clone + 'static>(
    id: impl Into<WidgetKey>,
    status: ResultStatus,
    title: impl Into<String>,
) -> ResultBuilder<M> {
    ResultBuilder {
        id: id.into(),
        status,
        title: title.into(),
        subtitle: None,
        extra: None,
    }
}

impl<M: Clone + 'static> ResultBuilder<M> {
    /// Set the optional subtitle text.
    pub fn subtitle(mut self, value: impl Into<String>) -> Self {
        self.subtitle = Some(value.into());
        self
    }

    /// Set the optional extra content (e.g. action buttons).
    pub fn extra(mut self, node: impl Into<WidgetNode<M>>) -> Self {
        self.extra = Some(node.into());
        self
    }
}

/// The status icon of a ResultStatus (ROADMAP 140): its vector icon, ink
/// token and accessible name, in place of "✓ / ✕ / i / !" text.
fn status_icon_spec(status: ResultStatus) -> (IconName, ColorToken, &'static str) {
    match status {
        ResultStatus::Success => (IconName::Success, ColorToken::Success, "Success"),
        ResultStatus::Error => (IconName::Error, ColorToken::Danger, "Error"),
        ResultStatus::Info => (IconName::Info, ColorToken::Info, "Info"),
        ResultStatus::Warning => (IconName::Warning, ColorToken::Warning, "Warning"),
    }
}

/// The soft background behind each status icon (ROADMAP 212).
fn status_soft_token(status: ResultStatus) -> ColorToken {
    match status {
        ResultStatus::Success => ColorToken::SuccessSoft,
        ResultStatus::Error => ColorToken::DangerSoft,
        ResultStatus::Info => ColorToken::InfoSoft,
        ResultStatus::Warning => ColorToken::WarningSoft,
    }
}

/// The title's text size (ROADMAP 212).
const TITLE_SIZE: f32 = 18.0;

impl<M: Clone + 'static> From<ResultBuilder<M>> for WidgetNode<M> {
    fn from(b: ResultBuilder<M>) -> Self {
        let (icon, token, name) = status_icon_spec(b.status);
        // ROADMAP 212: the icon sits in a round soft-status badge, and the
        // column is centred as the module doc says. It was an Interactive
        // card, stretched to full width with a focus-like blue border.
        let icon_card = card::<M>()
            .variant(CardVariant::Plain)
            .bg(status_soft_token(b.status))
            .border_radius(BADGE_RADIUS)
            .padding(12.0)
            .child(crate::foundations::icon::status_icon::<M>(
                icon, token, name, 32.0,
            ));

        let mut col = column::<M>()
            .gap(8.0)
            .items_center()
            .child(icon_card)
            .child(
                label_builder::<M>(b.title.clone())
                    .font_size(TITLE_SIZE)
                    .build(),
            );

        if let Some(sub) = &b.subtitle {
            col = col.child(
                label_builder::<M>(sub.clone())
                    .text_color(ColorToken::MutedForeground)
                    .build(),
            );
        }

        if let Some(extra) = b.extra {
            col = col.child(extra);
        }

        col.key(b.id).build()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
/// Half the badge's 56 px side: a circle (ROADMAP 212).
const BADGE_RADIUS: f32 = 28.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// ROADMAP 212: a centred column; the icon in a round soft badge; a
    /// larger title and a muted subtitle.
    #[test]
    fn the_icon_sits_in_a_round_soft_badge_over_a_centred_title() {
        for (status, soft) in [
            (ResultStatus::Success, ColorToken::SuccessSoft),
            (ResultStatus::Error, ColorToken::DangerSoft),
            (ResultStatus::Info, ColorToken::InfoSoft),
            (ResultStatus::Warning, ColorToken::WarningSoft),
        ] {
            let node: WidgetNode<TestMsg> = result("r", status, "Done").subtitle("Details").into();
            let WidgetNode::Column(col) = &node else {
                panic!("expected Column");
            };
            assert_eq!(col.style.align_items, Some(crate::AlignItems::Center));
            let WidgetNode::Card(badge) = &col.children[0] else {
                panic!("expected the badge card");
            };
            assert_eq!(badge.variant, CardVariant::Plain);
            assert_eq!(badge.style.background, Some(soft));
            assert_eq!(badge.border_radius, Some(28.0));
            let WidgetNode::Label(title) = &col.children[1] else {
                panic!("expected the title");
            };
            assert_eq!(
                (title.font_size, title.style.text_color),
                (Some(18.0), None)
            );
            let WidgetNode::Label(sub) = &col.children[2] else {
                panic!("expected the subtitle");
            };
            assert_eq!(sub.style.text_color, Some(ColorToken::MutedForeground));
        }
    }

    /// ROADMAP 212: the badge is a 56 px circle, centred over the title.
    #[test]
    fn the_badge_is_a_centred_circle() {
        let node: WidgetNode<TestMsg> = result("r", ResultStatus::Success, "Done").into();
        let layout = node.to_layout(NodeId::new(1));
        let snapshot = acmeui_layout::LayoutEngine::new()
            .compute(&layout, (400.0, 400.0))
            .unwrap();
        let root = snapshot.get(layout.id).unwrap();
        let badge = snapshot.get(layout.children[0].id).unwrap();
        assert_eq!((badge.width, badge.height), (56.0, 56.0));
        assert!((badge.x + badge.width / 2.0 - (root.x + root.width / 2.0)).abs() < 0.5);
    }
    use acmeui_core::NodeId;
    use acmeui_layout::LayoutKind;

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn result_builder_defaults() {
        let r = result::<TestMsg>("r", ResultStatus::Success, "Done!");
        assert_eq!(r.title, "Done!");
        assert_eq!(r.status, ResultStatus::Success);
        assert!(r.subtitle.is_none());
        assert!(r.extra.is_none());
    }

    #[test]
    fn result_renders_column() {
        let node: WidgetNode<TestMsg> = result("r", ResultStatus::Error, "Failed").into();
        let WidgetNode::Column(col) = &node else {
            panic!("expected Column");
        };
        // icon card + title = 2
        assert_eq!(col.children.len(), 2);
    }

    #[test]
    fn result_with_subtitle() {
        let node: WidgetNode<TestMsg> = result("r", ResultStatus::Info, "Info")
            .subtitle("Something happened")
            .into();
        let WidgetNode::Column(col) = &node else {
            panic!("expected Column");
        };
        // icon card + title + subtitle = 3
        assert_eq!(col.children.len(), 3);
    }

    #[test]
    fn result_status_icons_are_named_vector_icons() {
        // ROADMAP 140: a named vector icon in the status colour, not text.
        use crate::foundations::icon::{draws_icon, status_icon_name};
        for (status, icon, name) in [
            (ResultStatus::Success, IconName::Success, "Success"),
            (ResultStatus::Error, IconName::Error, "Error"),
            (ResultStatus::Info, IconName::Info, "Info"),
            (ResultStatus::Warning, IconName::Warning, "Warning"),
        ] {
            let node: WidgetNode<TestMsg> = result("r", status, "Done").into();
            let WidgetNode::Card(card) = &node.children()[0] else {
                panic!("the icon card");
            };
            assert!(draws_icon(&card.children[0], icon), "{status:?}");
            assert_eq!(status_icon_name(&card.children[0]), Some(name));
        }
    }

    #[test]
    fn result_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = result("r", ResultStatus::Success, "OK").into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert!(!layout.children.is_empty());
    }
}
