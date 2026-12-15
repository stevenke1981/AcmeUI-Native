//! Anchor — page anchor navigation for scrolling to sections.
//! Aligns with Ant Design Anchor component.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// A single anchor link item.
#[derive(Clone, Debug)]
pub struct AnchorItem {
    pub href: String,
    pub title: String,
    pub children: Vec<AnchorItem>,
}

impl AnchorItem {
    pub fn new(href: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            href: href.into(),
            title: title.into(),
            children: Vec::new(),
        }
    }

    pub fn child(mut self, item: AnchorItem) -> Self {
        self.children.push(item);
        self
    }
}

/// Builder for an anchor navigation.
pub struct AnchorBuilder<M> {
    pub id: WidgetKey,
    pub items: Vec<AnchorItem>,
    pub active_href: Option<String>,
    pub on_navigate: Option<fn(&str) -> M>,
}

/// Create an anchor navigation builder.
pub fn anchor<M: Clone + 'static>() -> AnchorBuilder<M> {
    AnchorBuilder {
        id: WidgetKey::from("anchor"),
        items: Vec::new(),
        active_href: None,
        on_navigate: None,
    }
}

impl<M: Clone + 'static> AnchorBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn item(mut self, item: AnchorItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn active_href(mut self, href: impl Into<String>) -> Self {
        self.active_href = Some(href.into());
        self
    }

    /// Build a navigation message from each rendered link's href. Without
    /// this callback links remain passive labels. The host owns active_href
    /// and target scrolling; this conversion only binds typed messages.
    pub fn on_navigate(mut self, f: fn(&str) -> M) -> Self {
        self.on_navigate = Some(f);
        self
    }
}

impl<M: Clone + 'static> From<AnchorBuilder<M>> for WidgetNode<M> {
    fn from(b: AnchorBuilder<M>) -> Self {
        let action_prefix = b.id.as_str().to_owned();
        let mut col = crate::column::<M>().key(b.id).gap(4.0).padding(8.0);
        // ROADMAP 152: the active link is told apart by the primary variant
        // (a button) or the primary text colour (a label), and reports current;
        // its text read "▸ API" before, and the others carried a two-space pad.
        let active = |href: &str| b.active_href.as_deref() == Some(href);
        let link = |key: String, text: String, title: &str, href: &str| -> WidgetNode<M> {
            let current = active(href);
            if let Some(navigate) = b.on_navigate {
                // ROADMAP 197: links read as a table of contents: Ghost unless
                // current, text at the left so a child's "  · " indents it.
                // They were centred Secondary buttons.
                let variant = if current {
                    crate::ButtonVariant::Primary
                } else {
                    crate::ButtonVariant::Ghost
                };
                let button = crate::button(key, text)
                    .with_navigation_item(title, current)
                    .variant(variant)
                    .full_width(true);
                acmeui_widgets::style::Styled::text_align(
                    button,
                    acmeui_widgets::style::TextAlign::Left,
                )
                .on_click(navigate(href))
            } else if current {
                use crate::style::{AccessCurrent, ColorToken, Styled};
                crate::label_builder(text)
                    .text_color(ColorToken::Primary)
                    .access_current(AccessCurrent::Location)
                    .build()
            } else {
                crate::label(text)
            }
        };
        for (index, item) in b.items.iter().enumerate() {
            col = col.child(link(
                format!("{action_prefix}:link:{index}"),
                item.title.clone(),
                &item.title,
                &item.href,
            ));
            for (child_index, child) in item.children.iter().enumerate() {
                col = col.child(link(
                    format!("{action_prefix}:link:{index}:{child_index}"),
                    format!("  · {}", child.title),
                    &child.title,
                    &child.href,
                ));
            }
        }
        col.build()
    }
}

#[cfg(test)]
#[path = "anchor_tests.rs"]
mod conversion_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Nav(String),
    }

    fn nav_msg(href: &str) -> Msg {
        Msg::Nav(href.to_string())
    }

    #[test]
    fn anchor_produces_column() {
        let node: WidgetNode<Msg> = anchor()
            .item(AnchorItem::new("#intro", "Introduction"))
            .into();
        assert!(matches!(node, WidgetNode::Column(_)));
    }

    #[test]
    fn anchor_with_nested_items() {
        let node: WidgetNode<Msg> = anchor()
            .item(
                AnchorItem::new("#api", "API")
                    .child(AnchorItem::new("#api-get", "GET"))
                    .child(AnchorItem::new("#api-post", "POST")),
            )
            .into();
        let WidgetNode::Column(c) = &node else {
            panic!("expected Column");
        };
        // parent + 2 children = 3
        assert_eq!(c.children.len(), 3);
    }

    /// ROADMAP 197: navigable links are left-aligned, full-width Ghost
    /// buttons, and the current one is Primary.
    #[test]
    fn links_are_left_aligned_ghost_buttons() {
        let node: WidgetNode<Msg> = anchor()
            .item(AnchorItem::new("#intro", "Intro"))
            .item(AnchorItem::new("#api", "API").child(AnchorItem::new("#get", "GET")))
            .active_href("#intro")
            .on_navigate(nav_msg)
            .into();
        let variants: Vec<_> = node
            .children()
            .iter()
            .map(|n| {
                let WidgetNode::Button(b) = n else {
                    panic!("expected a link button");
                };
                assert_eq!(
                    b.style.text_align,
                    Some(acmeui_widgets::style::TextAlign::Left),
                    "{}",
                    b.label
                );
                assert!(b.full_width, "{}", b.label);
                b.variant
            })
            .collect();
        use crate::ButtonVariant::{Ghost, Primary};
        assert_eq!(variants, [Primary, Ghost, Ghost]);
    }

    #[test]
    fn anchor_active_href() {
        let b = anchor::<Msg>().active_href("#intro");
        assert_eq!(b.active_href, Some("#intro".to_string()));
    }

    #[test]
    fn anchor_on_navigate_emits_nav_with_href() {
        let b = anchor::<Msg>().on_navigate(nav_msg);
        assert_eq!(
            b.on_navigate.map(|f| f("#api")),
            Some(Msg::Nav("#api".to_string()))
        );
    }
}
