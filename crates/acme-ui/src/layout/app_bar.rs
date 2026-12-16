//! AppBar — top application bar with title and actions.
//! Aligns with MUI AppBar component.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// AppBar position.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AppBarPosition {
    #[default]
    Static,
    Fixed,
    Sticky,
}

/// Builder for an app bar.
pub struct AppBarBuilder<M> {
    pub id: WidgetKey,
    pub title: String,
    pub position: AppBarPosition,
    pub leading: Option<WidgetNode<M>>,
    pub actions: Vec<WidgetNode<M>>,
}

/// Create an app bar builder.
pub fn app_bar<M: Clone + 'static>(title: impl Into<String>) -> AppBarBuilder<M> {
    AppBarBuilder {
        id: WidgetKey::from("app_bar"),
        title: title.into(),
        position: AppBarPosition::default(),
        leading: None,
        actions: Vec::new(),
    }
}

impl<M: Clone + 'static> AppBarBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn position(mut self, value: AppBarPosition) -> Self {
        self.position = value;
        self
    }

    pub fn leading(mut self, node: WidgetNode<M>) -> Self {
        self.leading = Some(node);
        self
    }

    pub fn action(mut self, node: WidgetNode<M>) -> Self {
        self.actions.push(node);
        self
    }
}

impl<M: Clone + 'static> From<AppBarBuilder<M>> for WidgetNode<M> {
    fn from(b: AppBarBuilder<M>) -> Self {
        // ROADMAP 224: the items share the bar's centre line, the title is
        // `TITLE_SIZE` and takes the free room, so the actions sit at the
        // end. The title was at the top of the 64 px bar, at body size, and
        // the actions followed it.
        use crate::style::Styled;
        let mut row = crate::row::<M>()
            .key(b.id)
            .gap(12.0)
            .padding(16.0)
            .height(64.0)
            .items_center();

        if let Some(leading) = b.leading {
            row = row.child(leading);
        }
        row = row.child(
            crate::label_builder::<M>(b.title)
                .font_size(TITLE_SIZE)
                .flex_1()
                .build(),
        );

        for action in b.actions {
            row = row.child(action);
        }
        row.build()
    }
}

/// The title's font size (ROADMAP 224).
const TITLE_SIZE: f32 = 18.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn app_bar_produces_row() {
        let node: WidgetNode<Msg> = app_bar("My App").into();
        assert!(matches!(node, WidgetNode::Row(_)));
    }

    #[test]
    fn app_bar_with_leading_and_actions() {
        let node: WidgetNode<Msg> = app_bar("Title")
            .leading(crate::label("☰"))
            .action(crate::label("⌕"))
            .action(crate::label("⋮"))
            .into();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row");
        };
        // leading + title + 2 actions = 4
        assert_eq!(r.children.len(), 4);
    }

    /// ROADMAP 224: in a 600 px bar the leading item, title and actions are
    /// centred on the bar's middle, the title is `TITLE_SIZE`, and the last
    /// action ends at the right padding.
    #[test]
    fn the_title_fills_the_bar_and_the_actions_sit_at_the_end() {
        let context = acmeui_layout::WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 21.0,
            label_font_size: 13.0,
            control_height: 36.0,
            scale_factor: 1.0,
        };
        let mut fonts = acmeui_text::FontSystem::new();
        let root: WidgetNode<Msg> = crate::column::<Msg>()
            .width(600.0)
            .child(
                app_bar::<Msg>("Inbox")
                    .leading(crate::label("Menu"))
                    .action(crate::label("Find"))
                    .action(crate::label("More")),
            )
            .build();
        let WidgetNode::Row(bar) = &root.children()[0] else {
            panic!("expected Row");
        };
        let WidgetNode::Label(title) = &bar.children[1] else {
            panic!("expected the title");
        };
        assert_eq!(title.font_size, Some(18.0));
        let layout = root.to_layout_with_context(acmeui_core::NodeId::new(1), &context);
        let snapshot = acmeui_layout::LayoutEngine::new()
            .compute_with_text(&layout, (600.0, 400.0), &mut fonts, 1.0)
            .unwrap();
        let rect = |i: usize| *snapshot.get(layout.children[0].children[i].id).unwrap();
        let bar_rect = *snapshot.get(layout.children[0].id).unwrap();
        let middle = bar_rect.y + bar_rect.height / 2.0;
        for i in 0..4 {
            let r = rect(i);
            assert!((r.y + r.height / 2.0 - middle).abs() < 1.0, "{i}: {r:?}");
            // Centred, not stretched to the 32 px inside the padding.
            assert!(r.height < 31.0, "{i}: {r:?}");
        }
        let last = rect(3);
        assert!(
            (last.x + last.width - (600.0 - 16.0)).abs() < 1.0,
            "{last:?}"
        );
        assert!(rect(1).width > 300.0, "the title takes the free room");
    }

    #[test]
    fn app_bar_default_position_static() {
        let b = app_bar::<Msg>("X");
        assert_eq!(b.position, AppBarPosition::Static);
    }
}
