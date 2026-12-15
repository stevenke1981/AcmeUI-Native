//! SpeedDial — expandable floating action button with multiple actions.
//! Aligns with MUI SpeedDial component.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// Direction in which the actions extend from the toggle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpeedDialDirection {
    #[default]
    Up,
    Down,
    Left,
    Right,
}

/// A single speed dial action.
#[derive(Clone, Debug)]
pub struct SpeedDialAction {
    pub label: String,
    pub icon: Option<crate::IconName>,
}

impl SpeedDialAction {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
        }
    }

    pub fn icon(mut self, value: crate::IconName) -> Self {
        self.icon = Some(value);
        self
    }
}

/// Builder for a speed dial.
pub struct SpeedDialBuilder<M> {
    pub id: WidgetKey,
    pub open: bool,
    pub direction: SpeedDialDirection,
    pub actions: Vec<SpeedDialAction>,
    pub on_toggle: Option<M>,
    pub on_action: Option<fn(usize) -> M>,
}

/// Create a speed dial builder.
pub fn speed_dial<M: Clone + 'static>() -> SpeedDialBuilder<M> {
    SpeedDialBuilder {
        id: WidgetKey::from("speed_dial"),
        open: false,
        direction: SpeedDialDirection::default(),
        actions: Vec::new(),
        on_toggle: None,
        on_action: None,
    }
}

impl<M: Clone + 'static> SpeedDialBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }

    /// Set the expansion direction (default: up).
    ///
    /// Actions keep declaration order from top to bottom or left to right.
    /// Up/Left place them before the toggle; Down/Right place them after it.
    /// Placement within the viewport remains the host's responsibility.
    pub fn direction(mut self, value: SpeedDialDirection) -> Self {
        self.direction = value;
        self
    }

    pub fn action(mut self, action: SpeedDialAction) -> Self {
        self.actions.push(action);
        self
    }

    pub fn on_toggle(mut self, msg: M) -> Self {
        self.on_toggle = Some(msg);
        self
    }

    /// Build each open action's typed message from its zero-based index.
    /// Without this callback, actions remain passive labels.
    pub fn on_action(mut self, f: fn(usize) -> M) -> Self {
        self.on_action = Some(f);
        self
    }
}

/// The toggle's diameter (ROADMAP 187), a normal float button's.
const FAB_SIZE: f32 = 56.0;

impl<M: Clone + 'static> From<SpeedDialBuilder<M>> for WidgetNode<M> {
    fn from(b: SpeedDialBuilder<M>) -> Self {
        let action_prefix = b.id.as_str().to_owned();
        let horizontal = matches!(
            b.direction,
            SpeedDialDirection::Left | SpeedDialDirection::Right
        );
        let mut container = if horizontal {
            crate::row::<M>()
        } else {
            crate::column::<M>()
        }
        .key(b.id)
        .gap(8.0)
        .padding(8.0);
        let mut children = Vec::new();

        if b.open {
            for (index, action) in b.actions.iter().enumerate() {
                let child = if let Some(message) = b.on_action {
                    // ROADMAP 131: a vector leading icon beside the label.
                    let mut button =
                        crate::button(format!("{action_prefix}:action:{index}"), &action.label)
                            .full_width(!horizontal);
                    if let Some(icon) = action.icon {
                        button = button.leading_icon(icon);
                    }
                    button.on_click(message(index))
                } else {
                    let icon_str = action
                        .icon
                        .map(|i| format!("{} ", i.char()))
                        .unwrap_or_default();
                    crate::label(format!("{}{}", icon_str, action.label))
                };
                children.push(child);
            }
        }

        // Main FAB toggle
        let fab_icon = if b.open {
            crate::IconName::Close
        } else {
            crate::IconName::Plus
        };
        let fab_name = if b.open {
            "Close actions"
        } else {
            "Open actions"
        };
        // ROADMAP 187: the toggle is a round 56 px button, as a float
        // button's; in a column it stretched into a full-width bar.
        use crate::style::Styled;
        let fab = crate::button("speed_dial_fab", "")
            .leading_icon(fab_icon)
            .with_accessible_name(fab_name)
            .primary()
            .w(crate::Length::Px(FAB_SIZE))
            .h(crate::Length::Px(FAB_SIZE))
            .p(0.0)
            .rounded(FAB_SIZE / 2.0);
        let fab_node = if let Some(msg) = b.on_toggle {
            fab.on_click(msg)
        } else {
            fab.into()
        };
        if matches!(
            b.direction,
            SpeedDialDirection::Down | SpeedDialDirection::Right
        ) {
            children.insert(0, fab_node);
        } else {
            children.push(fab_node);
        }
        for child in children {
            container = container.child(child);
        }
        container.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Toggle,
        Action(usize),
    }

    fn action_msg(i: usize) -> Msg {
        Msg::Action(i)
    }

    #[test]
    fn speed_dial_closed_shows_only_fab() {
        let node: WidgetNode<Msg> = speed_dial()
            .action(SpeedDialAction::new("Edit"))
            .action(SpeedDialAction::new("Delete"))
            .into();
        let WidgetNode::Column(c) = &node else {
            panic!("expected Column");
        };
        // Only FAB when closed
        assert_eq!(c.children.len(), 1);
    }

    #[test]
    fn speed_dial_open_shows_actions_and_fab() {
        let node: WidgetNode<Msg> = speed_dial()
            .open(true)
            .action(SpeedDialAction::new("Edit"))
            .action(SpeedDialAction::new("Share"))
            .into();
        let WidgetNode::Column(c) = &node else {
            panic!("expected Column");
        };
        // 2 actions + FAB = 3
        assert_eq!(c.children.len(), 3);
    }

    #[test]
    fn speed_dial_on_toggle() {
        let node: WidgetNode<Msg> = speed_dial().on_toggle(Msg::Toggle).into();
        let WidgetNode::Column(c) = &node else {
            panic!("expected Column");
        };
        assert!(!c.children.is_empty());
    }

    #[test]
    fn speed_dial_on_action_emits_action_with_index() {
        let b = speed_dial::<Msg>().on_action(action_msg);
        assert_eq!(b.on_action.map(|f| f(1)), Some(Msg::Action(1)));
    }
}

#[cfg(test)]
#[path = "speed_dial_tests.rs"]
mod conversion_tests;
