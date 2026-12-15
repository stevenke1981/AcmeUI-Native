//! CommandBar — a desktop-style command/search bar.
//!
//! A horizontal bar with a search text input, action buttons, and optional
//! separators between groups. Inspired by VS Code's command palette and
//! browser toolbar patterns.
//!
//! Built as an outlined [`Card`](crate::WidgetNode::Card) containing a [`Row`](crate::WidgetNode::Row) with the search
//! input followed by the action items.

use crate::style::Styled;
use crate::*;

/// Builder for a CommandBar component.
pub struct CommandBarBuilder<M> {
    pub search_placeholder: String,
    pub search_value: String,
    pub on_search: Option<M>,
    pub items: Vec<WidgetNode<M>>,
    /// The bar id (ROADMAP 127); see [`CommandBarBuilder::id`].
    pub id: Option<WidgetKey>,
}

/// Create a new CommandBar builder.
pub fn command_bar<M>() -> CommandBarBuilder<M> {
    CommandBarBuilder {
        search_placeholder: String::new(),
        search_value: String::new(),
        on_search: None,
        items: vec![],
        id: None,
    }
}

impl<M: Clone + 'static> CommandBarBuilder<M> {
    /// Give the bar an id (ROADMAP 127). The bar takes it as its key, the
    /// search input `{id}_search` and the actions `{id}_action_{n}`, so two
    /// bars on one page keep apart. Without it, the keys stay `command-bar`,
    /// `cmd-search` and `cmd-action-{n}`.
    pub fn id(mut self, id: impl Into<WidgetKey>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Set the placeholder text for the search input.
    pub fn search_placeholder(mut self, text: impl Into<String>) -> Self {
        self.search_placeholder = text.into();
        self
    }

    /// Set the current value of the search input.
    pub fn search_value(mut self, text: impl Into<String>) -> Self {
        self.search_value = text.into();
        self
    }

    /// Set the message dispatched when the search input text changes.
    pub fn on_search(mut self, msg: M) -> Self {
        self.on_search = Some(msg);
        self
    }

    /// Add an action button with the given icon, label, and click message.
    ///
    /// The icon is drawn before the label (ROADMAP 131).
    pub fn action(mut self, icon: crate::IconName, label: impl Into<String>, msg: M) -> Self {
        let key = format!("cmd-action-{}", self.items.len());
        let btn = button(key, label).leading_icon(icon).on_click(msg);
        self.items.push(btn);
        self
    }

    /// Add a visual separator between groups of actions.
    pub fn separator(mut self) -> Self {
        self.items.push(crate::separator());
        self
    }
}

/// The search input's minimum width (logical px).
const SEARCH_MIN_WIDTH: f32 = 120.0;

impl<M: Clone + 'static> From<CommandBarBuilder<M>> for WidgetNode<M> {
    fn from(b: CommandBarBuilder<M>) -> Self {
        // Build the inner row: search input followed by action items
        // The row spans the bar, so the search input can take the space the
        // actions leave.
        let mut inner_row = row::<M>().gap(4.0).w(Length::Percent(1.0));

        // Search text input
        let (bar_key, search_key) = match &b.id {
            Some(id) => (
                id.clone(),
                WidgetKey::from(format!("{}_search", id.as_str())),
            ),
            None => (
                WidgetKey::from("command-bar"),
                WidgetKey::from("cmd-search"),
            ),
        };
        // A flexible input with a usable minimum width: unsized, it collapsed
        // to zero and its placeholder painted over the first action.
        let search = text_input(search_key)
            .placeholder(b.search_placeholder)
            .value(b.search_value)
            .w(Length::px(0.0))
            .min_w(Length::px(SEARCH_MIN_WIDTH))
            .flex_1();

        let search_node: WidgetNode<M> = match b.on_search {
            Some(msg) => search.on_change(msg),
            None => search.build(),
        };
        inner_row = inner_row.child(search_node);

        // Action items (buttons and separators). With an id, an action keyed
        // `cmd-action-{n}` becomes `{id}_action_{n}`: the same n, its place
        // among the items.
        for (index, mut item) in b.items.into_iter().enumerate() {
            if let (Some(id), WidgetNode::Button(button)) = (&b.id, &mut item) {
                if button.key.as_str() == format!("cmd-action-{index}") {
                    button.key = WidgetKey::from(format!("{}_action_{index}", id.as_str()));
                }
            }
            inner_row = inner_row.child(item);
        }

        // Wrap in an outlined Card
        card()
            .key(bar_key)
            .variant(CardVariant::Outlined)
            .padding(4.0)
            .child(inner_row.build())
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

    /// Empty message enum for builder-only tests.
    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    /// Message enum for tests with actions and messages.
    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Find,
        Filter,
        Edit,
        Save,
    }

    fn keys(node: &WidgetNode<Msg>, out: &mut Vec<String>) {
        if let Some(key) = node.key() {
            out.push(key.as_str().to_string());
        }
        node.children().iter().for_each(|child| keys(child, out));
    }

    fn bar() -> CommandBarBuilder<Msg> {
        command_bar()
            .action(crate::IconName::Search, "Find", Msg::Find)
            .separator()
            .action(crate::IconName::Edit, "Edit", Msg::Edit)
    }

    #[test]
    fn without_an_id_the_keys_stay_as_they_were() {
        let mut out = vec![];
        keys(&bar().into(), &mut out);
        assert_eq!(
            out,
            ["command-bar", "cmd-search", "cmd-action-0", "cmd-action-2"]
        );
    }

    #[test]
    fn an_id_keys_the_bar_search_and_actions() {
        let mut out = vec![];
        keys(&bar().id("main").into(), &mut out);
        assert_eq!(
            out,
            ["main", "main_search", "main_action_0", "main_action_2"]
        );
        let mut other = vec![];
        keys(&bar().id("side").into(), &mut other);
        assert!(
            out.iter().all(|key| !other.contains(key)),
            "{out:?} {other:?}"
        );
    }

    #[test]
    fn command_bar_has_search() {
        let node: WidgetNode<TestMsg> = command_bar()
            .search_placeholder("Search commands...")
            .search_value("")
            .into();
        let layout = node.to_layout(NodeId::new(1));

        // Card is a Column layout
        assert_eq!(layout.style.kind, LayoutKind::Column);
        // Card has one child: the inner Row
        assert_eq!(layout.children.len(), 1);

        let row = &layout.children[0];
        assert_eq!(row.style.kind, LayoutKind::Row);
        // At minimum: the search TextInput
        assert!(!row.children.is_empty());
    }

    #[test]
    fn command_bar_with_actions() {
        let node: WidgetNode<Msg> = command_bar()
            .search_placeholder("Find...")
            .action(crate::IconName::Search, "Find", Msg::Find)
            .action(crate::IconName::Filter, "Filter", Msg::Filter)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        let row = &layout.children[0];

        // search + 2 action buttons = 3 children
        assert_eq!(row.children.len(), 3);
    }

    #[test]
    fn command_bar_separators() {
        let node: WidgetNode<Msg> = command_bar()
            .action(crate::IconName::Edit, "Edit", Msg::Edit)
            .separator()
            .action(crate::IconName::Save, "Save", Msg::Save)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        let row = &layout.children[0];

        // search + action + separator + action = 4 children
        assert_eq!(row.children.len(), 4);
    }

    #[test]
    fn command_bar_from_trait() {
        let builder = command_bar::<TestMsg>()
            .search_placeholder("Go...")
            .search_value("init");
        let node: WidgetNode<TestMsg> = builder.into();
        assert!(matches!(node, WidgetNode::Card(_)));
    }

    #[test]
    fn command_bar_on_search_sets_message() {
        let builder = command_bar::<Msg>()
            .search_placeholder("Type")
            .on_search(Msg::Find);
        assert_eq!(builder.on_search, Some(Msg::Find));
    }

    /// ROADMAP 131: the search input takes the room the actions leave, at
    /// least `SEARCH_MIN_WIDTH`, and never paints under an action; unsized,
    /// it collapsed to zero width.
    #[test]
    fn search_input_fills_the_bar_beside_the_actions() {
        fn rect_of(
            w: &WidgetNode<Msg>,
            l: &acmeui_layout::LayoutNode,
            snapshot: &acmeui_layout::LayoutSnapshot,
            key: &str,
        ) -> Option<acmeui_layout::LayoutRect> {
            if w.key().is_some_and(|k| k.as_str() == key) {
                return snapshot.get(l.id).copied();
            }
            w.children()
                .iter()
                .zip(&l.children)
                .find_map(|(w, l)| rect_of(w, l, snapshot, key))
        }
        let context = acmeui_layout::WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 21.0,
            label_font_size: 13.0,
            control_height: 36.0,
            scale_factor: 1.0,
        };
        let mut fonts = acmeui_text::FontSystem::new();
        for width in [320.0, 900.0] {
            let bar: WidgetNode<Msg> = command_bar()
                .id("bar")
                .search_placeholder("Search commands")
                .action(IconName::Search, "Find", Msg::Find)
                .action(IconName::Edit, "Edit", Msg::Edit)
                .into();
            let root = column::<Msg>().width(width).child(bar).build();
            let layout = root.to_layout_with_context(NodeId::new(1), &context);
            let snapshot = acmeui_layout::LayoutEngine::new()
                .compute_with_text(&layout, (width, 600.0), &mut fonts, 1.0)
                .unwrap();
            let search = rect_of(&root, &layout, &snapshot, "bar_search").unwrap();
            let first = rect_of(&root, &layout, &snapshot, "bar_action_0").unwrap();
            assert!(search.width >= SEARCH_MIN_WIDTH, "{width}: {search:?}");
            assert!(
                search.x + search.width <= first.x,
                "{width}: {search:?} {first:?}"
            );
        }
    }
}
