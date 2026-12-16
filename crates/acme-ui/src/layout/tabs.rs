//! Tabs component — a row of tab buttons with an underline on the selected tab.

use crate::WidgetNode;

/// Tab bar visual variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabVariant {
    /// Underline on the selected tab.
    #[default]
    Underlined,
    /// Pill-shaped background on the selected tab.
    Pill,
    /// Segmented-control style (contiguous buttons).
    Segmented,
}

/// Builder for a tabs row.
pub struct TabsBuilder<M> {
    pub tabs: Vec<String>,
    pub selected: usize,
    pub size: crate::ControlSize,
    pub variant: TabVariant,
    pub full_width: bool,
    /// The message a tab sends when clicked, from its index (ROADMAP 234).
    /// Unset, the tabs send nothing.
    pub on_select: Option<fn(usize) -> M>,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a tabs builder.
pub fn tabs<M: Clone + 'static>() -> TabsBuilder<M> {
    TabsBuilder {
        tabs: vec![],
        selected: 0,
        size: crate::ControlSize::Md,
        variant: TabVariant::default(),
        full_width: false,
        on_select: None,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone> TabsBuilder<M> {
    /// Add a tab label.
    pub fn tab(mut self, label: impl Into<String>) -> Self {
        self.tabs.push(label.into());
        self
    }

    /// Set the selected tab index.
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }

    /// Set the tab size (affects tab height).
    pub fn size(mut self, value: crate::ControlSize) -> Self {
        self.size = value;
        self
    }

    /// Set the tab bar visual variant.
    pub fn variant(mut self, value: TabVariant) -> Self {
        self.variant = value;
        self
    }

    /// Make tabs stretch to fill available width.
    pub fn full_width(mut self, value: bool) -> Self {
        self.full_width = value;
        self
    }

    /// Build the widget node tree.
    /// Send `select(index)` when the tab at `index` is clicked (ROADMAP 234).
    pub fn on_select(mut self, select: fn(usize) -> M) -> Self {
        self.on_select = Some(select);
        self
    }

    pub fn build(self) -> WidgetNode<M> {
        let gap = if self.variant == TabVariant::Segmented {
            0.0
        } else {
            4.0
        };
        // ROADMAP 225: each tab shows and reports whether it is selected,
        // in the theme's selected colours; Underlined and Pill tabs are
        // Subtle buttons and Segmented ones Secondary; `size` sets the
        // button size and `full_width` shares the row. Every tab was a
        // Secondary button with no selected state, so only the Underlined
        // variant's 1 px line told the tabs apart, and `size` and
        // `full_width` were ignored.
        use crate::style::Styled;
        let size = crate::inputs::icon_button::control_size_to_button_size(self.size);
        let variant = match self.variant {
            TabVariant::Underlined | TabVariant::Pill => crate::ButtonVariant::Subtle,
            TabVariant::Segmented => crate::ButtonVariant::Secondary,
        };
        let mut row = crate::row::<M>().gap(gap);
        for (i, tab_label) in self.tabs.iter().enumerate() {
            let is_selected = i == self.selected;
            let btn = crate::button(format!("tab_{i}").as_str(), tab_label.clone())
                .variant(variant)
                .size(size)
                .selected(is_selected)
                .full_width(self.full_width);
            let btn: WidgetNode<M> = match self.on_select {
                Some(select) => btn.on_click(select(i)),
                None => btn.into(),
            };
            let mut tab_col = crate::column::<M>().child(btn).gap(2.0);
            if self.full_width {
                tab_col = tab_col.flex_1();
            }
            if is_selected && self.variant == TabVariant::Underlined {
                tab_col = tab_col.child(WidgetNode::Separator(acmeui_widgets::Separator {
                    thickness: UNDERLINE,
                }));
            }
            row = row.child(tab_col.build());
        }
        row.build()
    }
}

/// The selected Underlined tab's line, in pixels (ROADMAP 225).
const UNDERLINE: f32 = 2.0;

impl<M: Clone + 'static> From<TabsBuilder<M>> for WidgetNode<M> {
    fn from(b: TabsBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WidgetNode;
    use acmeui_core::NodeId;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn tabs_has_non_zero_layout_rect() {
        let node: WidgetNode<Msg> = tabs::<Msg>()
            .tab("Overview")
            .tab("Details")
            .tab("Settings")
            .selected(1)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        // Row container with 3 columns inside
        assert_eq!(layout.children.len(), 3);
        // Non-selected tabs: 1 child each (button only)
        assert_eq!(layout.children[0].children.len(), 1);
        // Selected tab (index 1): button + separator = 2 children
        assert_eq!(layout.children[1].children.len(), 2);
        // Non-selected tab (index 2): 1 child
        assert_eq!(layout.children[2].children.len(), 1);
    }

    #[test]
    fn tabs_selected_has_underline() {
        let node: WidgetNode<Msg> = tabs::<Msg>().tab("A").tab("B").selected(0).into();
        let layout = node.to_layout(NodeId::new(1));
        // First tab column has button + separator = 2 children
        assert_eq!(layout.children[0].children.len(), 2);
        // Second tab column has button only = 1 child
        assert_eq!(layout.children[1].children.len(), 1);
    }

    fn tab_buttons(node: &WidgetNode<Msg>) -> Vec<&acmeui_widgets::Button<Msg>> {
        node.children()
            .iter()
            .map(|col| match &col.children()[0] {
                WidgetNode::Button(b) => b,
                other => panic!("expected a tab button, got {other:?}"),
            })
            .collect()
    }

    /// ROADMAP 225: only the selected tab is selected, in each variant;
    /// the variant picks the button style; `size` sets the button size.
    #[test]
    fn tabs_show_which_one_is_selected() {
        for (variant, style) in [
            (TabVariant::Underlined, crate::ButtonVariant::Subtle),
            (TabVariant::Pill, crate::ButtonVariant::Subtle),
            (TabVariant::Segmented, crate::ButtonVariant::Secondary),
        ] {
            let node: WidgetNode<Msg> = tabs::<Msg>()
                .tab("A")
                .tab("B")
                .tab("C")
                .selected(1)
                .variant(variant)
                .size(crate::ControlSize::Sm)
                .into();
            for (i, b) in tab_buttons(&node).into_iter().enumerate() {
                assert_eq!(b.is_selected(), i == 1, "{variant:?} {i}");
                assert_eq!(b.accessibility_selected(), Some(i == 1), "{variant:?} {i}");
                assert_eq!(b.variant, style, "{variant:?}");
                assert_eq!(b.size, crate::ButtonSize::Small, "{variant:?}");
                assert!(!b.full_width);
            }
            let underlined = node.children()[1].children().len() == 2;
            assert_eq!(underlined, variant == TabVariant::Underlined, "{variant:?}");
        }
        let node: WidgetNode<Msg> = tabs::<Msg>().tab("A").tab("B").into();
        let WidgetNode::Separator(line) = &node.children()[0].children()[1] else {
            panic!("expected the underline");
        };
        assert_eq!(line.thickness, 2.0);
    }

    /// ROADMAP 225: full-width tabs share the row equally.
    #[test]
    fn full_width_tabs_share_the_row() {
        let node: WidgetNode<Msg> = tabs::<Msg>().tab("A").tab("Longer").full_width(true).into();
        for col in node.children() {
            let WidgetNode::Column(c) = col else {
                panic!("expected a tab column");
            };
            assert_eq!(c.style.flex_grow, Some(1.0));
        }
        assert!(tab_buttons(&node).iter().all(|b| b.full_width));
    }

    /// ROADMAP 234: with `on_select`, each tab sends its own index; without
    /// it, no tab sends anything.
    #[test]
    fn each_tab_sends_its_index() {
        #[derive(Clone, Debug, PartialEq)]
        enum Pick {
            Tab(usize),
        }
        let node: WidgetNode<Pick> = tabs::<Pick>()
            .tab("A")
            .tab("B")
            .tab("C")
            .selected(1)
            .on_select(Pick::Tab)
            .into();
        for (i, col) in node.children().iter().enumerate() {
            let WidgetNode::Button(b) = &col.children()[0] else {
                panic!("expected a tab button");
            };
            assert_eq!(b.activate(), Some(&Pick::Tab(i)), "{i}");
        }
        let node: WidgetNode<Pick> = tabs::<Pick>().tab("A").tab("B").into();
        for col in node.children() {
            let WidgetNode::Button(b) = &col.children()[0] else {
                panic!("expected a tab button");
            };
            assert_eq!(b.activate(), None);
        }
        assert!(tabs::<Pick>().on_select.is_none());
    }

    #[test]
    fn tabs_builds_row() {
        let node: WidgetNode<Msg> = tabs::<Msg>().tab("X").tab("Y").build();
        assert!(matches!(node, WidgetNode::Row(_)));
    }
}
