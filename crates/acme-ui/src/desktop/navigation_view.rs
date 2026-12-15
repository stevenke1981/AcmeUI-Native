//! NavigationView — sidebar + content split view inspired by AcmeUIKit's
//! NavigationView.

use crate::*;

/// The visual style of the navigation view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavigationViewStyle {
    /// Sidebar on the left, content on the right.
    #[default]
    Sidebar,
    /// Tab-based navigation.
    Tab,
}

/// Builder for a NavigationView component.
pub struct NavigationViewBuilder<M> {
    pub id: WidgetKey,
    pub sidebar: Option<WidgetNode<M>>,
    pub content: Option<WidgetNode<M>>,
    pub style: NavigationViewStyle,
    pub sidebar_width: f32,
}

/// Create a new NavigationView builder.
pub fn navigation_view<M: Clone + 'static>(id: impl Into<WidgetKey>) -> NavigationViewBuilder<M> {
    NavigationViewBuilder {
        id: id.into(),
        sidebar: None,
        content: None,
        style: NavigationViewStyle::default(),
        sidebar_width: 240.0,
    }
}

impl<M: Clone + 'static> NavigationViewBuilder<M> {
    /// Set the sidebar widget.
    pub fn sidebar(mut self, node: impl Into<WidgetNode<M>>) -> Self {
        self.sidebar = Some(node.into());
        self
    }

    /// Set the content widget.
    pub fn content(mut self, node: impl Into<WidgetNode<M>>) -> Self {
        self.content = Some(node.into());
        self
    }

    /// Set the navigation style.
    pub fn style(mut self, value: NavigationViewStyle) -> Self {
        self.style = value;
        self
    }

    /// Set the sidebar width in pixels.
    pub fn sidebar_width(mut self, value: f32) -> Self {
        self.sidebar_width = value;
        self
    }
}

impl<M: Clone + 'static> From<NavigationViewBuilder<M>> for WidgetNode<M> {
    fn from(b: NavigationViewBuilder<M>) -> Self {
        let sidebar = b.sidebar.unwrap_or_else(|| label::<M>(""));
        let content = b.content.unwrap_or_else(|| label::<M>(""));

        // ROADMAP 185: the divider is a drawn rule in the Border token (an
        // empty column painted nothing), and the Tab style stacks the
        // navigation above the content with a horizontal rule (`style` was
        // never applied).
        let rule = |width: Length, height: Length| -> WidgetNode<M> {
            acmeui_widgets::canvas::<M>()
                .layout(acmeui_layout::LayoutStyle {
                    width,
                    height,
                    ..Default::default()
                })
                .decorative()
                .paint(|painter, rect, theme| {
                    let ink = crate::style::ColorToken::Border.resolve(theme);
                    painter.rect(
                        rect,
                        acmeui_core::RectStyle::solid(acmeui_widgets::painter_bridge::theme_color(
                            ink,
                        )),
                    );
                })
                .into()
        };
        match b.style {
            NavigationViewStyle::Sidebar => row::<M>()
                .key(b.id)
                .gap(8.0)
                // Sidebar in a fixed-width wrapper
                .child(column::<M>().width(b.sidebar_width).child(sidebar).build())
                // Thin vertical rule; the row stretches it to the view's
                // height.
                .child(rule(Length::Px(1.0), Length::Auto))
                // Content fills remaining space
                .child(content)
                .build(),
            NavigationViewStyle::Tab => column::<M>()
                .key(b.id)
                .gap(8.0)
                .child(sidebar)
                .child(rule(Length::Percent(1.0), Length::Px(1.0)))
                .child(content)
                .build(),
        }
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
    fn navigation_view_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = navigation_view("nv")
            .sidebar(label::<TestMsg>("Sidebar"))
            .content(label::<TestMsg>("Content"))
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Row);
        // sidebar wrapper + divider + content = 3 children
        assert_eq!(layout.children.len(), 3);
    }

    #[test]
    fn navigation_view_builder_defaults() {
        let nv = navigation_view::<TestMsg>("nv");
        assert!(nv.sidebar.is_none());
        assert!(nv.content.is_none());
        assert_eq!(nv.style, NavigationViewStyle::Sidebar);
        assert_eq!(nv.sidebar_width, 240.0);
    }

    #[test]
    fn navigation_view_field_setters_work() {
        let nv = navigation_view::<TestMsg>("nv")
            .sidebar(label::<TestMsg>("S"))
            .content(label::<TestMsg>("C"))
            .style(NavigationViewStyle::Tab)
            .sidebar_width(300.0);

        assert!(nv.sidebar.is_some());
        assert!(nv.content.is_some());
        assert_eq!(nv.style, NavigationViewStyle::Tab);
        assert!((nv.sidebar_width - 300.0).abs() < f32::EPSILON);
    }

    /// ROADMAP 185: the sidebar style draws a full-height divider in the
    /// Border token; the Tab style stacks the navigation above the content
    /// with a horizontal divider.
    #[test]
    fn each_style_draws_its_divider() {
        let build = |style| -> WidgetNode<TestMsg> {
            navigation_view("nv")
                .sidebar(label::<TestMsg>("Nav"))
                .content(label::<TestMsg>("Body"))
                .style(style)
                .into()
        };
        let theme = acmeui_theme::Theme::light();
        let border = acmeui_widgets::painter_bridge::theme_color(theme.colors.border);
        // The rule paints one quad in the Border colour over its rect.
        let paints_border = |node: &WidgetNode<TestMsg>| {
            let WidgetNode::Canvas(canvas) = node else {
                panic!("expected the rule canvas");
            };
            let mut painter = acmeui_core::Painter::new();
            canvas.paint_into(
                &mut painter,
                acmeui_core::Rect::new(0.0, 0.0, 1.0, 40.0),
                &theme,
            );
            let quads: Vec<_> = painter
                .finish()
                .commands()
                .iter()
                .filter_map(|c| match c {
                    acmeui_core::DrawCommand::Quad(q) => Some((q.color, q.rect.size.height.get())),
                    _ => None,
                })
                .collect();
            assert_eq!(quads, [(border, 40.0)]);
            canvas.decorative
        };

        let side = build(NavigationViewStyle::Sidebar);
        let WidgetNode::Row(r) = &side else {
            panic!("expected Row");
        };
        assert!(paints_border(&r.children[1]));
        let WidgetNode::Canvas(line) = &r.children[1] else {
            unreachable!()
        };
        assert_eq!(line.width, Some(1.0));
        assert_eq!(line.height, None, "the row stretches it");

        let tab = build(NavigationViewStyle::Tab);
        let WidgetNode::Column(c) = &tab else {
            panic!("expected Column");
        };
        assert!(matches!(&c.children[0], WidgetNode::Label(l) if l.text == "Nav"));
        assert!(paints_border(&c.children[1]));
        assert!(matches!(&c.children[2], WidgetNode::Label(l) if l.text == "Body"));
    }
}
