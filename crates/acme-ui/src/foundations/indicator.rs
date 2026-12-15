//! Indicator — status indicator with dot, optional ping, and label.
//! Absorbs gpui-component's indicator strength (richer than status_dot).

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// Indicator status variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IndicatorStatus {
    Online,
    #[default]
    Offline,
    Busy,
    Away,
}

impl IndicatorStatus {
    /// A colour-emoji stand-in for plain-text contexts. The indicator draws
    /// a dot in the status colour instead (ROADMAP 147).
    pub fn glyph(&self) -> &'static str {
        match self {
            Self::Online => "🟢",
            Self::Offline => "⚪",
            Self::Busy => "🔴",
            Self::Away => "🟡",
        }
    }

    /// The status read by assistive technology.
    fn name(&self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Offline => "Offline",
            Self::Busy => "Busy",
            Self::Away => "Away",
        }
    }

    /// The dot's ink: offline is a muted ring, the others solid dots.
    fn token(&self) -> crate::style::ColorToken {
        use crate::style::ColorToken;
        match self {
            Self::Online => ColorToken::Success,
            Self::Offline => ColorToken::MutedForeground,
            Self::Busy => ColorToken::Danger,
            Self::Away => ColorToken::Warning,
        }
    }
}

/// Builder for a status indicator.
pub struct IndicatorBuilder<M> {
    pub id: WidgetKey,
    pub status: IndicatorStatus,
    pub label: Option<String>,
    pub ping: bool,
    _phantom: std::marker::PhantomData<M>,
}

/// Create an indicator builder.
pub fn indicator<M: Clone + 'static>() -> IndicatorBuilder<M> {
    IndicatorBuilder {
        id: WidgetKey::from("indicator"),
        status: IndicatorStatus::default(),
        label: None,
        ping: false,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> IndicatorBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn status(mut self, value: IndicatorStatus) -> Self {
        self.status = value;
        self
    }

    pub fn label(mut self, text: impl Into<String>) -> Self {
        self.label = Some(text.into());
        self
    }

    pub fn ping(mut self, value: bool) -> Self {
        self.ping = value;
        self
    }
}

impl<M: Clone + 'static> From<IndicatorBuilder<M>> for WidgetNode<M> {
    fn from(b: IndicatorBuilder<M>) -> Self {
        // ROADMAP 147: a drawn dot in the status colour, not a colour emoji
        // read aloud as "green circle"; the row reads "Syncing, Online".
        use crate::dot_mark::{DotFill, dot_mark};
        use crate::style::Styled;
        let fill = match (b.status, b.ping) {
            (IndicatorStatus::Offline, _) => DotFill::Ring,
            // A ping is a halo around the dot.
            (_, true) => DotFill::RingDot,
            (_, false) => DotFill::Solid,
        };
        let name = match &b.label {
            Some(label) => format!("{label}, {}", b.status.name()),
            None => b.status.name().to_string(),
        };
        let mut row = crate::row::<M>()
            .key(b.id)
            .gap(6.0)
            .padding(2.0)
            .items_center()
            .access_name(name)
            .child(dot_mark::<M>(fill, 10.0, b.status.token()));
        if let Some(label) = b.label {
            row = row.child(crate::label_builder::<M>(label).decorative().build());
        }
        row.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn indicator_produces_row() {
        let node: WidgetNode<Msg> = indicator().into();
        assert!(matches!(node, WidgetNode::Row(_)));
    }

    #[test]
    fn indicator_with_label() {
        let node: WidgetNode<Msg> = indicator()
            .status(IndicatorStatus::Online)
            .label("Active")
            .into();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row");
        };
        assert_eq!(r.children.len(), 2);
    }

    #[test]
    fn indicator_status_glyphs() {
        assert_eq!(IndicatorStatus::Online.glyph(), "🟢");
        assert_eq!(IndicatorStatus::Busy.glyph(), "🔴");
    }

    #[test]
    fn indicator_default_offline() {
        let b = indicator::<Msg>();
        assert_eq!(b.status, IndicatorStatus::Offline);
    }

    /// ROADMAP 147: a drawn dot in the status colour, not a colour emoji;
    /// the row reads the label and the status.
    #[test]
    fn indicators_draw_a_status_dot_and_read_the_status() {
        use crate::dot_mark::{DotFill, dot_fill};
        let light = acmeui_theme::Theme::light();
        let ink = |c: acmeui_theme::ThemeColor| acmeui_widgets::painter_bridge::theme_color(c);
        for (status, ping, label, fill, color, name) in [
            (
                IndicatorStatus::Online,
                false,
                Some("Syncing"),
                DotFill::Solid,
                light.colors.success,
                "Syncing, Online",
            ),
            (
                IndicatorStatus::Busy,
                true,
                None,
                DotFill::RingDot,
                light.colors.danger,
                "Busy",
            ),
            (
                IndicatorStatus::Away,
                false,
                None,
                DotFill::Solid,
                light.colors.warning,
                "Away",
            ),
            (
                IndicatorStatus::Offline,
                true,
                None,
                DotFill::Ring,
                light.colors.muted_foreground,
                "Offline",
            ),
        ] {
            let mut builder = indicator::<Msg>().status(status).ping(ping);
            if let Some(label) = label {
                builder = builder.label(label);
            }
            let node: WidgetNode<Msg> = builder.into();
            assert_eq!(
                node.access_state().and_then(|s| s.name.clone()).as_deref(),
                Some(name)
            );
            let children = node.children();
            assert_eq!(
                dot_fill(&children[0]),
                Some((fill, ink(color))),
                "{status:?}"
            );
            // The label is read through the row's name only.
            assert!(
                children[1..]
                    .iter()
                    .all(|c| matches!(c, WidgetNode::Label(l) if l.decorative))
            );
        }
    }
}
