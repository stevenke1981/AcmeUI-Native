//! Dock — a dockable panel area with tabs, inspired by AcmeUIKit's Dock.

use crate::*;

/// Builder for an individual dock panel.
pub struct DockPanelBuilder<M> {
    pub id: WidgetKey,
    pub title: String,
    pub child: Option<WidgetNode<M>>,
    pub closable: bool,
    pub on_close: Option<M>,
}

/// Create a new DockPanel builder.
pub fn dock_panel<M: Clone + 'static>(
    id: impl Into<WidgetKey>,
    title: impl Into<String>,
) -> DockPanelBuilder<M> {
    DockPanelBuilder {
        id: id.into(),
        title: title.into(),
        child: None,
        closable: false,
        on_close: None,
    }
}

impl<M: Clone + 'static> DockPanelBuilder<M> {
    /// Set the panel child content.
    pub fn child(mut self, node: impl Into<WidgetNode<M>>) -> Self {
        self.child = Some(node.into());
        self
    }

    /// Set whether the panel can be closed.
    pub fn closable(mut self, value: bool) -> Self {
        self.closable = value;
        self
    }

    /// Set the message dispatched when the panel's close button is clicked.
    pub fn on_close(mut self, msg: M) -> Self {
        self.on_close = Some(msg);
        self
    }
}

/// Builder for a Dock component.
pub struct DockBuilder<M> {
    pub id: WidgetKey,
    pub panels: Vec<DockPanelBuilder<M>>,
    pub active_index: usize,
}

/// Create a new Dock builder.
pub fn dock<M: Clone + 'static>(id: impl Into<WidgetKey>) -> DockBuilder<M> {
    DockBuilder {
        id: id.into(),
        panels: Vec::new(),
        active_index: 0,
    }
}

impl<M: Clone + 'static> DockBuilder<M> {
    /// Add a panel to the dock.
    pub fn panel(mut self, panel: DockPanelBuilder<M>) -> Self {
        self.panels.push(panel);
        self
    }

    /// Set the active panel index.
    pub fn active_index(mut self, index: usize) -> Self {
        self.active_index = index;
        self
    }
}

impl<M: Clone + 'static> From<DockBuilder<M>> for WidgetNode<M> {
    fn from(b: DockBuilder<M>) -> Self {
        // ROADMAP 174: each tab is a chip: the active one Muted and selected,
        // the others plain with muted text; a closable tab adds a named
        // Close button that sends `on_close`. The content sits in an
        // outlined, padded box. The tabs were bare labels with no active
        // mark, and closable / on_close were never applied.
        use crate::style::{ColorToken, Styled};
        let mut tab_row = row::<M>().gap(4.0).items_center();
        for (i, panel) in b.panels.iter().enumerate() {
            let active = i == b.active_index;
            let mut title = crate::label_builder::<M>(panel.title.as_str());
            if !active {
                title = title.text_color(ColorToken::MutedForeground);
            }
            let mut inner = row::<M>().gap(4.0).items_center().child(title.build());
            if panel.closable {
                let close = button::<M>(format!("{}_close", panel.id.as_str()), "")
                    .variant(ButtonVariant::Subtle)
                    .size(ButtonSize::XS)
                    .leading_icon(IconName::Close)
                    .with_accessible_name(format!("Close {}", panel.title));
                inner = inner.child(match panel.on_close.clone() {
                    Some(msg) => close.on_click(msg),
                    None => close.into(),
                });
            }
            let tab = card::<M>()
                .key(panel.id.clone())
                .variant(if active {
                    CardVariant::Muted
                } else {
                    CardVariant::Plain
                })
                .padding(4.0)
                .access_name(panel.title.clone())
                .access_selected(active)
                .child(inner.build());
            tab_row = tab_row.child(tab.build());
        }

        // Active panel content
        let content = b
            .panels
            .get(b.active_index)
            .and_then(|p| p.child.clone())
            .unwrap_or_else(|| label::<M>(""));

        column::<M>()
            .key(b.id)
            .gap(4.0)
            .child(tab_row.build())
            .child(
                card::<M>()
                    .variant(CardVariant::Outlined)
                    .padding(8.0)
                    .child(content)
                    .build(),
            )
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
    fn dock_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = dock("dock")
            .panel(dock_panel("p1", "Panel 1").child(label::<TestMsg>("Content 1")))
            .panel(dock_panel("p2", "Panel 2").child(label::<TestMsg>("Content 2")))
            .active_index(0)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        // tab bar row + active content = 2 children
        assert_eq!(layout.children.len(), 2);
    }

    #[test]
    fn dock_builder_defaults() {
        let d = dock::<TestMsg>("dock");
        assert!(d.panels.is_empty());
        assert_eq!(d.active_index, 0);
    }

    #[test]
    fn dock_field_setters_work() {
        #[derive(Clone, Debug, PartialEq)]
        enum Msg {
            Close,
        }

        let d = dock::<Msg>("dock")
            .panel(
                dock_panel("p1", "Panel 1")
                    .child(label::<Msg>("C1"))
                    .closable(true)
                    .on_close(Msg::Close),
            )
            .active_index(0);

        assert_eq!(d.panels.len(), 1);
        assert_eq!(d.panels[0].title, "Panel 1");
        assert!(d.panels[0].closable);
        assert_eq!(d.panels[0].on_close, Some(Msg::Close));
        assert_eq!(d.active_index, 0);
    }

    /// ROADMAP 174: the active tab is a selected Muted chip, the others plain
    /// with muted text; a closable tab has a named Close button sending
    /// `on_close`; the content sits in an outlined box.
    #[test]
    fn tabs_mark_the_active_panel_and_closable_tabs_send_on_close() {
        #[derive(Clone, Debug, PartialEq)]
        enum Msg {
            Close,
        }
        let node: WidgetNode<Msg> = dock("d")
            .panel(dock_panel("a", "Files").child(label::<Msg>("main.rs")))
            .panel(
                dock_panel("b", "Outline")
                    .closable(true)
                    .on_close(Msg::Close),
            )
            .active_index(0)
            .into();
        let tabs = node.children()[0].children();
        let muted = Some(crate::style::ColorToken::MutedForeground);
        for (i, (variant, selected, color)) in [
            (CardVariant::Muted, true, None),
            (CardVariant::Plain, false, muted),
        ]
        .into_iter()
        .enumerate()
        {
            let WidgetNode::Card(tab) = &tabs[i] else {
                panic!("expected a tab card");
            };
            assert_eq!(tab.variant, variant, "tab {i}");
            assert_eq!(
                tabs[i].access_state().and_then(|s| s.selected),
                Some(selected)
            );
            let WidgetNode::Label(title) = &tab.children[0].children()[0] else {
                panic!("expected the title");
            };
            assert_eq!(title.style.text_color, color, "tab {i}");
        }
        assert_eq!(tabs[0].children()[0].children().len(), 1, "not closable");
        let WidgetNode::Button(close) = &tabs[1].children()[0].children()[1] else {
            panic!("expected the Close button");
        };
        assert_eq!(close.accessible_name(), Some("Close Outline"));
        assert_eq!(close.activate(), Some(&Msg::Close));
        let WidgetNode::Card(content) = &node.children()[1] else {
            panic!("expected the content box");
        };
        assert_eq!(content.variant, CardVariant::Outlined);
        assert!(matches!(&content.children[0], WidgetNode::Label(l) if l.text == "main.rs"));
    }
}
