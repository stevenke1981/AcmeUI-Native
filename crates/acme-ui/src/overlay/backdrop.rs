//! Backdrop — overlay scrim behind modals and dialogs.
//! Aligns with MUI Backdrop component.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// Builder for a backdrop overlay.
pub struct BackdropBuilder<M> {
    pub id: WidgetKey,
    pub visible: bool,
    pub child: Option<WidgetNode<M>>,
    pub on_click: Option<M>,
}

/// Create a backdrop builder.
pub fn backdrop<M: Clone + 'static>() -> BackdropBuilder<M> {
    BackdropBuilder {
        id: WidgetKey::from("backdrop"),
        visible: true,
        child: None,
        on_click: None,
    }
}

impl<M: Clone + 'static> BackdropBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn visible(mut self, value: bool) -> Self {
        self.visible = value;
        self
    }

    pub fn child(mut self, node: WidgetNode<M>) -> Self {
        self.child = Some(node);
        self
    }

    pub fn on_click(mut self, msg: M) -> Self {
        self.on_click = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<BackdropBuilder<M>> for WidgetNode<M> {
    fn from(b: BackdropBuilder<M>) -> Self {
        if !b.visible {
            return crate::label("");
        }
        use acmeui_widgets::style::Styled;
        // ROADMAP 128: the scrim fills the backdrop with the theme's
        // translucent `scrim` token, painted at paint time, so it follows
        // light, dark and high contrast. It was transparent before.
        let scrim = acmeui_widgets::canvas::<M>()
            .key(format!("{}_scrim", b.id.as_str()).as_str())
            .layout(acmeui_layout::LayoutStyle {
                width: acmeui_layout::Length::Percent(1.0),
                height: acmeui_layout::Length::Percent(1.0),
                ..Default::default()
            })
            .paint(|painter, rect, theme| {
                let color = acmeui_widgets::style::ColorToken::Scrim.resolve(theme);
                painter.fill_rect(rect, acmeui_widgets::painter_bridge::theme_color(color));
            })
            .build();
        let content_key = format!("{}_content", b.id.as_str());
        let mut stack = crate::stack::<M>().key(b.id).w_full().h_full().child(scrim);
        // ROADMAP 192: the content is centred over the scrim in a full-size
        // column. It sat at the corner, on top of whatever the scrim covers.
        if let Some(child) = b.child {
            let centred = crate::column::<M>()
                .key(content_key)
                .w_full()
                .h_full()
                .items_center()
                .justify_center()
                .child(child)
                .build();
            stack = stack.child(centred);
        }
        if let Some(msg) = b.on_click {
            stack = stack.on_click(msg);
        }
        stack.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Clicked,
    }

    #[test]
    fn backdrop_visible_produces_stack() {
        let node: WidgetNode<Msg> = backdrop().into();
        assert!(matches!(node, WidgetNode::Stack(_)));
    }

    #[test]
    fn backdrop_hidden_produces_empty_label() {
        let node: WidgetNode<Msg> = backdrop().visible(false).into();
        assert!(matches!(node, WidgetNode::Label(_)));
    }

    #[test]
    fn backdrop_with_child() {
        let node: WidgetNode<Msg> = backdrop().child(crate::label("Loading…")).into();
        let WidgetNode::Stack(s) = &node else {
            panic!("expected Stack");
        };
        // The scrim, then the child on top.
        assert_eq!(s.children.len(), 2);
        assert!(matches!(s.children[0], WidgetNode::Canvas(_)));
        // ROADMAP 192: the child is centred in a full-size column.
        let WidgetNode::Column(c) = &s.children[1] else {
            panic!("expected the centring column");
        };
        assert_eq!(c.style.width, Some(crate::Length::Percent(1.0)));
        assert_eq!(c.style.height, Some(crate::Length::Percent(1.0)));
        assert_eq!(c.style.align_items, Some(acmeui_layout::AlignItems::Center));
        assert_eq!(
            c.style.justify_content,
            Some(acmeui_layout::JustifyContent::Center)
        );
        assert!(matches!(&c.children[..], [WidgetNode::Label(l)] if l.text == "Loading…"));
    }

    #[test]
    fn the_scrim_paints_the_current_themes_scrim_token() {
        use acmeui_theme::{ThemeMode, packs};
        let node: WidgetNode<Msg> = backdrop().into();
        let WidgetNode::Stack(s) = &node else {
            panic!("expected Stack");
        };
        let WidgetNode::Canvas(scrim) = &s.children[0] else {
            panic!("expected the scrim canvas");
        };
        let rect = acmeui_core::Rect::new(0.0, 0.0, 40.0, 30.0);
        let themes = [
            packs::theme_by_name("windows11", ThemeMode::Light).expect("pack"),
            packs::theme_by_name("windows11", ThemeMode::Dark).expect("pack"),
            packs::theme_by_name("high-contrast", ThemeMode::Dark).expect("pack"),
        ];
        let mut painted = vec![];
        for theme in &themes {
            let mut painter = acmeui_core::Painter::new();
            scrim.paint_into(&mut painter, rect, theme);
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
            assert_eq!(fills, vec![expected]);
            assert!(expected.a > 0.0 && expected.a < 1.0, "translucent");
            painted.push(expected.a);
        }
        // Light, dark and high contrast each paint their own scrim.
        assert!(
            painted[0] < painted[1] && painted[1] < painted[2],
            "{painted:?}"
        );
    }

    #[test]
    fn backdrop_on_click() {
        let node: WidgetNode<Msg> = backdrop().on_click(Msg::Clicked).into();
        let WidgetNode::Stack(s) = &node else {
            panic!("expected Stack");
        };
        assert_eq!(s.message, Some(Msg::Clicked));
    }
}
