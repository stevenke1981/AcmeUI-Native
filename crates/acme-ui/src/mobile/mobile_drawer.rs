//! Mobile slide-over navigation drawer with themed backdrop scrim and close trigger.

use crate::WidgetNode;
use acmeui_core::WidgetKey;
use acmeui_widgets::painter_bridge::theme_color;
use acmeui_widgets::style::Styled;
use acmeui_widgets::{ButtonVariant, CardVariant, button, canvas, card, column, label, row, stack};

/// Edge where the mobile drawer opens from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MobileDrawerSide {
    #[default]
    Left,
    Right,
    Bottom,
}

/// Builder for a mobile navigation drawer.
pub struct MobileDrawerBuilder<M> {
    pub id: WidgetKey,
    pub title: Option<String>,
    pub open: bool,
    pub side: MobileDrawerSide,
    pub child: Option<WidgetNode<M>>,
    pub on_close: Option<M>,
}

/// Create a mobile drawer builder.
pub fn mobile_drawer<M: Clone + 'static>(id: impl Into<WidgetKey>) -> MobileDrawerBuilder<M> {
    MobileDrawerBuilder {
        id: id.into(),
        title: None,
        open: false,
        side: MobileDrawerSide::Left,
        child: None,
        on_close: None,
    }
}

impl<M: Clone + 'static> MobileDrawerBuilder<M> {
    /// Set an optional title shown in the drawer header.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Set whether the drawer is open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Set which side the drawer slides in from.
    pub fn side(mut self, side: MobileDrawerSide) -> Self {
        self.side = side;
        self
    }

    /// Set the body content rendered inside the drawer.
    pub fn child(mut self, child: impl Into<WidgetNode<M>>) -> Self {
        self.child = Some(child.into());
        self
    }

    /// Set the message dispatched when the close button or backdrop scrim is clicked.
    pub fn on_close(mut self, msg: M) -> Self {
        self.on_close = Some(msg);
        self
    }
}

/// The closed handle's height: a 16 px icon in 4 px padding.
const HANDLE_SIZE: f32 = 16.0 + 2.0 * 4.0;

impl<M: Clone + 'static> From<MobileDrawerBuilder<M>> for WidgetNode<M> {
    fn from(b: MobileDrawerBuilder<M>) -> Self {
        let id_str = b.id.as_str().to_string();
        if !b.open {
            let closed_handle = card::<M>()
                .key(format!("{id_str}_handle").as_str())
                .variant(CardVariant::Muted)
                .padding(4.0)
                .child(crate::foundations::icon::icon::<M>(acmeui_widgets::IconName::Menu).build())
                .build();
            // ROADMAP 145: a stack's children are absolutely positioned, so
            // it reserves the handle's height (a 16 px icon in 4 px padding)
            // rather than collapsing and letting the handle overlap what
            // follows.
            return stack::<M>()
                .key(b.id)
                .min_h(acmeui_layout::Length::Px(HANDLE_SIZE))
                .child(closed_handle)
                .build();
        }

        let mut scrim = canvas::<M>()
            .key(format!("{id_str}_scrim").as_str())
            .accessible_label("Close navigation drawer")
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
        if let Some(ref msg) = b.on_close {
            scrim = scrim.on_click(msg.clone());
        }

        let mut panel_col = column::<M>().gap(8.0);
        if b.title.is_some() || b.on_close.is_some() {
            let mut header = row::<M>().gap(8.0);
            if let Some(title) = b.title {
                header = header.child(label::<M>(title));
            }
            if let Some(msg) = b.on_close {
                header = header.child(
                    button::<M>(format!("{id_str}_close").as_str(), "")
                        .leading_icon(acmeui_widgets::IconName::Close)
                        .with_accessible_name("Close")
                        .variant(ButtonVariant::Ghost)
                        .on_click(msg),
                );
            }
            panel_col = panel_col.child(header.build());
        }
        if let Some(child) = b.child {
            panel_col = panel_col.child(child);
        }

        let side_tag = match b.side {
            MobileDrawerSide::Left => "left",
            MobileDrawerSide::Right => "right",
            MobileDrawerSide::Bottom => "bottom",
        };
        let panel = card::<M>()
            .key(format!("{id_str}_panel_{side_tag}").as_str())
            .variant(CardVariant::Elevated)
            .padding(12.0)
            .child(panel_col.build())
            .build();

        stack::<M>()
            .key(b.id)
            .w_full()
            .min_h(acmeui_layout::Length::Px(160.0))
            .child(scrim.build())
            .child(panel)
            .build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Close,
    }

    #[test]
    fn mobile_drawer_closed_has_single_handle_in_stack() {
        let node: WidgetNode<Msg> = mobile_drawer("nav").into();
        let WidgetNode::Stack(s) = &node else {
            panic!("expected Stack");
        };
        assert_eq!(s.children.len(), 1);
        assert!(matches!(&s.children[0], WidgetNode::Card(_)));
    }

    #[test]
    fn mobile_drawer_open_wires_scrim_and_close_button() {
        let node: WidgetNode<Msg> = mobile_drawer("nav")
            .title("Menu")
            .open(true)
            .side(MobileDrawerSide::Right)
            .on_close(Msg::Close)
            .child(label("Item 1"))
            .into();

        let WidgetNode::Stack(s) = &node else {
            panic!("expected Stack");
        };
        assert_eq!(s.children.len(), 2);

        let WidgetNode::Canvas(scrim) = &s.children[0] else {
            panic!("expected Canvas scrim");
        };
        assert_eq!(scrim.on_click, Some(Msg::Close));

        let WidgetNode::Card(panel) = &s.children[1] else {
            panic!("expected Card panel");
        };
        assert_eq!(
            panel.key.as_ref().map(|k| k.as_str()),
            Some("nav_panel_right")
        );
        let WidgetNode::Column(col) = &panel.children[0] else {
            panic!("expected panel Column");
        };
        let WidgetNode::Row(header) = &col.children[0] else {
            panic!("expected header Row");
        };
        let WidgetNode::Button(close_btn) = &header.children[1] else {
            panic!("expected close Button");
        };
        assert_eq!(close_btn.activate(), Some(&Msg::Close));
    }

    #[test]
    fn mobile_drawer_scrim_fills_stack_and_dispatches_close_on_click() {
        let root: WidgetNode<Msg> = mobile_drawer("nav")
            .title("Menu")
            .open(true)
            .on_close(Msg::Close)
            .child(label("Item 1"))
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
        assert_eq!(registry.message_for(hit.id), Some(&Msg::Close));
    }

    /// ROADMAP 145: the scrim is the theme's translucent `scrim` token, as
    /// `backdrop` paints it, rather than the opaque `surface_overlay`.
    #[test]
    fn the_scrim_paints_the_current_themes_scrim_token() {
        use acmeui_theme::{ThemeMode, packs};
        let node: WidgetNode<Msg> = mobile_drawer::<Msg>("nav").open(true).into();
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

    /// ROADMAP 145: the closed stack reserves its handle's height, so the
    /// handle does not overlap what follows it.
    #[test]
    fn the_closed_stack_holds_its_handle() {
        let root: WidgetNode<Msg> = crate::column::<Msg>()
            .child(mobile_drawer::<Msg>("nav"))
            .child(label("Next"))
            .into();
        let layout = root.to_layout(acmeui_core::NodeId::new(1));
        let snapshot = acmeui_layout::LayoutEngine::new()
            .compute(&layout, (360.0, 240.0))
            .unwrap();
        let rect = |l: &acmeui_layout::LayoutNode| *snapshot.get(l.id).expect("laid out");
        let stack = rect(&layout.children[0]);
        let handle = rect(&layout.children[0].children[0]);
        let next = rect(&layout.children[1]);
        assert!(handle.height > 0.0);
        assert!(
            handle.y + handle.height <= stack.y + stack.height + 0.01,
            "handle {handle:?} overflows stack {stack:?}"
        );
        assert!(
            next.y >= handle.y + handle.height - 0.01,
            "overlaps {next:?}"
        );
    }

    /// ROADMAP 145: the closed indicator draws the Menu icon, not "☰".
    #[test]
    fn the_closed_indicator_draws_the_menu_icon() {
        let node: WidgetNode<Msg> = mobile_drawer::<Msg>("nav").into();
        let WidgetNode::Stack(s) = &node else {
            panic!("expected Stack");
        };
        let WidgetNode::Card(card) = &s.children[0] else {
            panic!("expected the indicator card");
        };
        assert_eq!(card.children.len(), 1);
        assert!(crate::foundations::icon::is_icon(
            &card.children[0],
            acmeui_widgets::IconName::Menu
        ));
    }
}
