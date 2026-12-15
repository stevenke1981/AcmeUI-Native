//! Pull-to-refresh indicator with spinner/arrow and label.
//!
//! Renders as a [`Column`](crate::WidgetNode::Column) with a refresh indicator [`Row`](crate::WidgetNode::Row) above the child content.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

/// Builder for a pull-to-refresh component.
pub struct PullToRefreshBuilder<M> {
    pub id: WidgetKey,
    pub refreshing: bool,
    pub progress: f32,
    pub child: Option<WidgetNode<M>>,
    pub on_refresh: Option<M>,
}

/// Create a new pull-to-refresh builder.
pub fn pull_to_refresh<M: Clone + 'static>(id: impl Into<WidgetKey>) -> PullToRefreshBuilder<M> {
    PullToRefreshBuilder {
        id: id.into(),
        refreshing: false,
        progress: 0.0,
        child: None,
        on_refresh: None,
    }
}

impl<M: Clone + 'static> PullToRefreshBuilder<M> {
    /// Set whether the refresh is in progress.
    pub fn refreshing(mut self, value: bool) -> Self {
        self.refreshing = value;
        self
    }

    /// Set the pull progress (0.0 to 1.0).
    pub fn progress(mut self, value: f32) -> Self {
        self.progress = value.clamp(0.0, 1.0);
        self
    }

    /// Set the child content below the refresh indicator.
    pub fn child(mut self, value: impl Into<WidgetNode<M>>) -> Self {
        self.child = Some(value.into());
        self
    }

    /// Set the message dispatched when a refresh is triggered.
    pub fn on_refresh(mut self, msg: M) -> Self {
        self.on_refresh = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<PullToRefreshBuilder<M>> for WidgetNode<M> {
    fn from(b: PullToRefreshBuilder<M>) -> Self {
        let id_str = b.id.as_str().to_string();
        let mut col = column::<M>().key(b.id).gap(8.0);

        // Refresh indicator Row
        // ROADMAP 154: the Refresh / ArrowDown icon, not "↻" / "↓" labels.
        let indicator_icon = || {
            crate::foundations::icon::token_icon::<M>(
                if b.refreshing {
                    acmeui_widgets::IconName::Refresh
                } else {
                    acmeui_widgets::IconName::ArrowDown
                },
                16.0,
                crate::style::ColorToken::MutedForeground,
            )
        };
        let indicator_text = if b.refreshing {
            "Refreshing..."
        } else {
            "Pull to refresh"
        };

        let indicator_row = if let Some(msg) = b.on_refresh {
            let trigger = button::<M>(format!("{id_str}_trigger").as_str(), indicator_text)
                .variant(ButtonVariant::Ghost)
                .disabled(b.refreshing)
                .on_click(msg);
            row::<M>()
                .key(format!("{id_str}_indicator").as_str())
                .gap(8.0)
                .padding(4.0)
                .child(indicator_icon())
                .child(trigger)
                .build()
        } else {
            row::<M>()
                .key(format!("{id_str}_indicator").as_str())
                .gap(8.0)
                .padding(4.0)
                .child(indicator_icon())
                .child(crate::label::<M>(indicator_text))
                .build()
        };

        col = col.child(indicator_row);

        // Optional child content
        if let Some(child) = b.child {
            col = col.child(child);
        }

        col.build()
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
    fn pull_to_refresh_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = pull_to_refresh("ptr")
            .child(crate::label::<TestMsg>("Content"))
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert!(!layout.children.is_empty());
        // Column has indicator Row + content = 2 children
        assert_eq!(layout.children.len(), 2);
        // First child is the indicator Row
        assert_eq!(layout.children[0].style.kind, LayoutKind::Row);
        // Second child is the content label (leaf)
        assert_eq!(layout.children[1].style.kind, LayoutKind::Leaf);
    }

    #[test]
    fn pull_to_refresh_builder_defaults() {
        let ptr = pull_to_refresh::<TestMsg>("ptr");
        assert!(!ptr.refreshing);
        assert_eq!(ptr.progress, 0.0);
        assert!(ptr.child.is_none());
        assert!(ptr.on_refresh.is_none());
    }

    #[test]
    fn pull_to_refresh_shows_indicators() {
        let node: WidgetNode<TestMsg> = pull_to_refresh("ptr")
            .refreshing(true)
            .child(crate::label::<TestMsg>("Items"))
            .into();
        let WidgetNode::Column(col) = &node else {
            panic!("expected Column");
        };
        // Column has 2 children: indicator Row + content
        assert_eq!(col.children.len(), 2);
        // First child is the indicator Row
        let WidgetNode::Row(indicator) = &col.children[0] else {
            panic!("expected Row for indicator");
        };
        assert_eq!(indicator.children.len(), 2);
        // Labels inside the indicator
        // When refreshing, show the refresh icon (ROADMAP 154: drawn, not a
        // "↻" label).
        assert!(crate::foundations::icon::is_icon(
            &indicator.children[0],
            acmeui_widgets::IconName::Refresh
        ));
        let WidgetNode::Label(text_lbl) = &indicator.children[1] else {
            panic!("expected Label for text");
        };
        assert_eq!(text_lbl.text, "Refreshing...");
    }

    #[test]
    fn pull_to_refresh_on_refresh_renders_interactive_trigger_button() {
        #[derive(Clone, Debug, PartialEq)]
        enum RefreshMsg {
            Triggered,
        }

        let idle: WidgetNode<RefreshMsg> = pull_to_refresh("ptr")
            .on_refresh(RefreshMsg::Triggered)
            .child(crate::label::<RefreshMsg>("Feed"))
            .into();
        let WidgetNode::Column(col) = &idle else {
            panic!("expected Column");
        };
        let WidgetNode::Row(indicator) = &col.children[0] else {
            panic!("expected indicator Row");
        };
        let WidgetNode::Button(trigger) = &indicator.children[1] else {
            panic!("expected interactive trigger Button");
        };
        assert_eq!(trigger.key.as_str(), "ptr_trigger");
        assert!(!trigger.disabled);
        assert_eq!(trigger.activate(), Some(&RefreshMsg::Triggered));

        let busy: WidgetNode<RefreshMsg> = pull_to_refresh("ptr")
            .refreshing(true)
            .on_refresh(RefreshMsg::Triggered)
            .into();
        let WidgetNode::Column(busy_col) = &busy else {
            panic!("expected Column");
        };
        let WidgetNode::Row(busy_ind) = &busy_col.children[0] else {
            panic!("expected indicator Row");
        };
        let WidgetNode::Button(busy_trigger) = &busy_ind.children[1] else {
            panic!("expected disabled trigger Button while refreshing");
        };
        assert!(busy_trigger.disabled);
        assert_eq!(busy_trigger.activate(), None);
    }
}
