//! Drawer component — a side panel overlay using Stack positioning.

use crate::WidgetNode;
use acmeui_core::WidgetKey;
use acmeui_widgets::painter_bridge::theme_color;
use acmeui_widgets::style::Styled;

/// Edge where the drawer slides out from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerPlacement {
    #[default]
    Left,
    Right,
    Top,
    Bottom,
}

/// Builder for a drawer (side panel).
pub struct DrawerBuilder<M> {
    pub id: WidgetKey,
    pub title: String,
    pub open: bool,
    pub content: Option<WidgetNode<M>>,
    pub placement: DrawerPlacement,
    pub backdrop: bool,
    pub on_close: Option<M>,
    /// Sent when the closed indicator is clicked (ROADMAP 215).
    pub on_open: Option<M>,
}

/// Create a drawer builder.
pub fn drawer<M: Clone + 'static>(id: impl Into<WidgetKey>) -> DrawerBuilder<M> {
    DrawerBuilder {
        id: id.into(),
        title: String::new(),
        open: false,
        content: None,
        placement: DrawerPlacement::Left,
        backdrop: false,
        on_close: None,
        on_open: None,
    }
}

/// The closed indicator's side (ROADMAP 191).
const INDICATOR_SIZE: f32 = 32.0;

impl<M: Clone + 'static> DrawerBuilder<M> {
    /// Set the drawer title.
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = value.into();
        self
    }

    /// Open or close the drawer.
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }

    /// Set the drawer body content.
    pub fn content(mut self, child: impl Into<WidgetNode<M>>) -> Self {
        self.content = Some(child.into());
        self
    }

    /// Set which edge the drawer is placed along.
    pub fn placement(mut self, placement: DrawerPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Toggle whether an overlay backdrop scrim renders behind the open drawer.
    pub fn backdrop(mut self, value: bool) -> Self {
        self.backdrop = value;
        self
    }

    /// Set the message dispatched when the close button or backdrop scrim is clicked.
    pub fn on_close(mut self, msg: M) -> Self {
        self.on_close = Some(msg);
        self
    }

    /// The closed indicator becomes a button that sends `msg` (ROADMAP 215).
    /// Without it the indicator is a decorative tile.
    pub fn on_open(mut self, msg: M) -> Self {
        self.on_open = Some(msg);
        self
    }

    /// Build the widget node tree.
    ///
    /// When open: renders a `Stack` containing an optional clickable backdrop scrim
    /// and a `Card` with title, optional close button, and content.
    /// When closed: renders a minimal indicator `Card`.
    pub fn build(self) -> WidgetNode<M> {
        if !self.open {
            // Minimal closed indicator. ROADMAP 191: a 32 px tile with the
            // icon centred; it stretched into a full-width bar.
            use crate::style::Styled;
            if let Some(msg) = self.on_open {
                // ROADMAP 215: a square Secondary button of the tile's size,
                // named after the drawer.
                let name = if self.title.is_empty() {
                    "Open drawer".to_string()
                } else {
                    format!("Open {}", self.title)
                };
                return crate::button::<M>(self.id, "")
                    .leading_icon(acmeui_widgets::IconName::Menu)
                    .with_accessible_name(name)
                    .variant(crate::ButtonVariant::Secondary)
                    .w(crate::Length::Px(INDICATOR_SIZE))
                    .h(crate::Length::Px(INDICATOR_SIZE))
                    .p(0.0)
                    .on_click(msg);
            }
            return crate::card::<M>()
                .key(self.id)
                .variant(crate::CardVariant::Muted)
                .child(crate::foundations::icon::icon::<M>(acmeui_widgets::IconName::Menu).build())
                .padding(0.0)
                .border_radius(6.0)
                .w(crate::Length::Px(INDICATOR_SIZE))
                .h(crate::Length::Px(INDICATOR_SIZE))
                .items_center()
                .justify_center()
                .build();
        }

        let id_str = self.id.as_str().to_string();
        let title_label = crate::label::<M>(self.title);
        let header: WidgetNode<M> = if let Some(ref msg) = self.on_close {
            crate::row::<M>()
                .gap(8.0)
                .child(title_label)
                .child(
                    crate::button::<M>(format!("{id_str}_close").as_str(), "")
                        .leading_icon(acmeui_widgets::IconName::Close)
                        .with_accessible_name("Close")
                        .variant(crate::ButtonVariant::Ghost)
                        .on_click(msg.clone()),
                )
                .build()
        } else {
            title_label
        };

        let mut panel_col = crate::column::<M>().child(header).gap(8.0);

        if let Some(content) = self.content {
            panel_col = panel_col.child(content);
        }

        let panel_key = match self.placement {
            DrawerPlacement::Left => format!("{id_str}_panel_left"),
            DrawerPlacement::Right => format!("{id_str}_panel_right"),
            DrawerPlacement::Top => format!("{id_str}_panel_top"),
            DrawerPlacement::Bottom => format!("{id_str}_panel_bottom"),
        };
        let panel = crate::card::<M>()
            .key(panel_key.as_str())
            .variant(crate::CardVariant::Elevated)
            .child(panel_col.build())
            .padding(12.0)
            .build();

        let mut stack = crate::stack::<M>()
            .key(self.id)
            .w_full()
            .min_h(acmeui_layout::Length::Px(160.0));
        if self.backdrop {
            let mut scrim = crate::canvas::<M>()
                .key(format!("{id_str}_backdrop").as_str())
                .accessible_label("Close drawer")
                .layout(acmeui_layout::LayoutStyle {
                    width: acmeui_layout::Length::Percent(1.0),
                    height: acmeui_layout::Length::Percent(1.0),
                    ..Default::default()
                })
                // ROADMAP 145: the translucent scrim token, as `backdrop`.
                .paint(|painter, rect, theme| {
                    let color = theme_color(theme.colors.scrim);
                    painter.fill_rect(rect, color);
                });
            if let Some(msg) = self.on_close {
                scrim = scrim.on_click(msg);
            }
            stack = stack.child(scrim.build());
        }
        stack.child(panel).build()
    }
}

impl<M: Clone + 'static> From<DrawerBuilder<M>> for WidgetNode<M> {
    fn from(b: DrawerBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ROADMAP 215: with `on_open`, the closed indicator is a 32 px square
    /// Secondary button named after the drawer that sends the message.
    #[test]
    fn on_open_makes_the_closed_indicator_a_button() {
        for (title, name) in [("Inspector", "Open Inspector"), ("", "Open drawer")] {
            let node: WidgetNode<String> = drawer::<String>("d")
                .title(title)
                .on_open("open".to_string())
                .build();
            let WidgetNode::Button(b) = &node else {
                panic!("expected the indicator button, got {node:?}");
            };
            assert_eq!(b.key.as_str(), "d");
            assert_eq!(b.activate(), Some(&"open".to_string()));
            assert_eq!(b.accessible_name(), Some(name));
            assert_eq!(b.variant, crate::ButtonVariant::Secondary);
            assert_eq!(b.leading_icon, Some(acmeui_widgets::IconName::Menu));
            assert_eq!(b.style.width, Some(crate::Length::Px(32.0)));
            assert_eq!(b.style.height, Some(crate::Length::Px(32.0)));
        }
        // An open drawer ignores `on_open`; a closed one without it is a tile.
        let open: WidgetNode<String> = drawer::<String>("d").open(true).on_open("x".into()).build();
        assert!(!matches!(open, WidgetNode::Button(_)));
        let tile: WidgetNode<String> = drawer::<String>("d").build();
        assert!(matches!(tile, WidgetNode::Card(_)));
    }
    use crate::{WidgetNode, label};
    use acmeui_core::NodeId;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn drawer_has_non_zero_layout_rect() {
        let node: WidgetNode<Msg> = drawer::<Msg>("drawer")
            .title("Settings")
            .open(true)
            .content(label("Content here"))
            .into();
        let layout = node.to_layout(NodeId::new(1));
        // Stack with one child (Card)
        assert_eq!(layout.children.len(), 1);
    }

    #[test]
    fn drawer_closed_shows_minimal() {
        let node: WidgetNode<Msg> = drawer::<Msg>("d").title("Hidden").open(false).into();
        // Closed: Card with Muted variant
        assert!(matches!(node, WidgetNode::Card(_)));
    }

    #[test]
    fn drawer_open_shows_stack() {
        let node: WidgetNode<Msg> = drawer::<Msg>("d").title("Panel").open(true).build();
        assert!(matches!(node, WidgetNode::Stack(_)));
    }

    #[test]
    fn drawer_backdrop_and_close_wire_scrim_and_close_button() {
        #[derive(Clone, Debug, PartialEq)]
        enum DrawerMsg {
            Close,
        }

        let node: WidgetNode<DrawerMsg> = drawer("settings")
            .title("Settings")
            .placement(DrawerPlacement::Right)
            .backdrop(true)
            .on_close(DrawerMsg::Close)
            .open(true)
            .content(label("Body"))
            .into();

        let WidgetNode::Stack(stack) = &node else {
            panic!("expected Stack");
        };
        assert_eq!(stack.children.len(), 2);

        let WidgetNode::Canvas(scrim) = &stack.children[0] else {
            panic!("expected Canvas backdrop scrim");
        };
        assert_eq!(scrim.on_click, Some(DrawerMsg::Close));

        let WidgetNode::Card(panel) = &stack.children[1] else {
            panic!("expected Card panel");
        };
        assert_eq!(
            panel.key.as_ref().map(|k| k.as_str()),
            Some("settings_panel_right")
        );
        let WidgetNode::Column(col) = &panel.children[0] else {
            panic!("expected Column in panel");
        };
        let WidgetNode::Row(header) = &col.children[0] else {
            panic!("expected header Row");
        };
        let WidgetNode::Button(close_btn) = &header.children[1] else {
            panic!("expected close Button");
        };
        assert_eq!(close_btn.activate(), Some(&DrawerMsg::Close));
    }

    #[test]
    fn drawer_backdrop_scrim_fills_stack_and_dispatches_close_on_click() {
        #[derive(Clone, Debug, PartialEq)]
        enum DrawerMsg {
            Close,
        }

        let root: WidgetNode<DrawerMsg> = drawer("settings")
            .title("Settings")
            .backdrop(true)
            .on_close(DrawerMsg::Close)
            .open(true)
            .content(label("Body"))
            .into();

        let layout = root.to_layout(acmeui_core::NodeId::new(1));
        let snapshot = acmeui_layout::LayoutEngine::new()
            .compute(&layout, (360.0, 240.0))
            .unwrap();
        let stack_rect = snapshot.get(layout.id).expect("stack layout");
        let scrim_id = layout.children[0].id;
        let scrim_rect = snapshot.get(scrim_id).expect("scrim layout");
        assert!(scrim_rect.width > 0.0 && scrim_rect.height > 0.0);
        assert_eq!(scrim_rect.width, stack_rect.width);
        assert_eq!(scrim_rect.height, stack_rect.height);

        let viewport = acmeui_core::Rect::new(0.0, 0.0, 360.0, 240.0);
        let registry =
            acmeui_widgets::hit_bridge::build_hit_layer(&root, &layout, &snapshot, viewport);
        assert!(
            registry
                .layer
                .to_flat_entries()
                .iter()
                .any(|e| e.id == scrim_id && e.enabled),
            "scrim must register a hit region"
        );
        let pt = acmeui_core::Point::new(
            scrim_rect.x + scrim_rect.width - 2.0,
            scrim_rect.y + scrim_rect.height - 2.0,
        );
        let hit = registry.hit_test(pt).expect("scrim hit");
        assert_eq!(registry.message_for(hit.id), Some(&DrawerMsg::Close));
    }

    /// ROADMAP 145: the scrim is the theme's translucent `scrim` token, as
    /// `backdrop` paints it, rather than the opaque `surface_overlay`.
    #[test]
    fn the_scrim_paints_the_current_themes_scrim_token() {
        use acmeui_theme::{ThemeMode, packs};
        let node: WidgetNode<Msg> = drawer::<Msg>("d")
            .title("T")
            .backdrop(true)
            .open(true)
            .into();
        let WidgetNode::Stack(s) = &node else {
            panic!("expected Stack");
        };
        let WidgetNode::Canvas(scrim) = &s.children[0] else {
            panic!("expected the scrim canvas");
        };
        let rect = acmeui_core::Rect::new(0.0, 0.0, 40.0, 30.0);
        let mut inks = vec![];
        for (pack, mode) in [
            ("windows11", ThemeMode::Light),
            ("windows11", ThemeMode::Dark),
            ("high-contrast", ThemeMode::Dark),
        ] {
            let theme = packs::theme_by_name(pack, mode).expect("pack");
            let mut painter = acmeui_core::Painter::new();
            scrim.paint_into(&mut painter, rect, &theme);
            let fills: Vec<_> = painter
                .finish()
                .commands()
                .iter()
                .filter_map(|cmd| match cmd {
                    acmeui_core::DrawCommand::Quad(quad) => Some(quad.color),
                    _ => None,
                })
                .collect();
            let expected = acmeui_widgets::painter_bridge::theme_color(theme.colors.scrim);
            assert_eq!(fills, vec![expected], "{pack} {mode:?}");
            assert!(expected.a > 0.0 && expected.a < 1.0, "translucent");
            inks.push(expected);
        }
        assert_ne!(inks[0], inks[1], "light and dark differ");
    }

    /// ROADMAP 191: the closed indicator is a 32 px tile with the icon
    /// centred, not a full-width bar.
    #[test]
    fn the_closed_indicator_is_a_32px_tile() {
        let node: WidgetNode<Msg> = drawer::<Msg>("d").into();
        let WidgetNode::Card(card) = &node else {
            panic!("expected the indicator card");
        };
        assert_eq!(card.style.width, Some(crate::Length::Px(32.0)));
        assert_eq!(card.style.height, Some(crate::Length::Px(32.0)));
        assert_eq!(
            card.style.justify_content,
            Some(acmeui_layout::JustifyContent::Center)
        );
        assert_eq!(
            card.style.align_items,
            Some(acmeui_layout::AlignItems::Center)
        );
    }

    /// ROADMAP 145: the closed indicator draws the Menu icon, not "☰".
    #[test]
    fn the_closed_indicator_draws_the_menu_icon() {
        let node: WidgetNode<Msg> = drawer::<Msg>("d").into();
        let WidgetNode::Card(card) = &node else {
            panic!("expected the indicator card");
        };
        assert_eq!(card.children.len(), 1);
        assert!(crate::foundations::icon::is_icon(
            &card.children[0],
            acmeui_widgets::IconName::Menu
        ));
    }
}
