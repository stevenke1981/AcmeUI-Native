//! TreeSelect component — a select with tree-structured dropdown options.
//!
//! When open, renders a Column with the currently selected value (or placeholder)
//! and a dropdown Card containing a tree of option nodes with indentation.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

use super::value::{Part, clickable, closed};

/// A node in the tree select hierarchy.
#[derive(Clone, Debug)]
pub struct TreeSelectNode {
    pub label: String,
    pub value: String,
    pub children: Vec<TreeSelectNode>,
}

/// Builder for a TreeSelect component.
pub struct TreeSelectBuilder<M> {
    pub id: WidgetKey,
    pub placeholder: String,
    pub options: Vec<TreeSelectNode>,
    pub selected_value: Option<String>,
    pub open: bool,
    pub on_change: Option<M>,
    /// See [`Self::on_value`].
    pub on_value: Option<fn(&str) -> M>,
    /// See [`Self::on_toggle`].
    pub on_toggle: Option<M>,
}

/// Create a new TreeSelect builder.
pub fn tree_select<M: Clone + 'static>(id: impl Into<WidgetKey>) -> TreeSelectBuilder<M> {
    TreeSelectBuilder {
        id: id.into(),
        placeholder: String::new(),
        options: vec![],
        selected_value: None,
        open: false,
        on_change: None,
        on_value: None,
        on_toggle: None,
    }
}

/// Create a tree select node.
pub fn tree_select_node(label: impl Into<String>, value: impl Into<String>) -> TreeSelectNode {
    TreeSelectNode {
        label: label.into(),
        value: value.into(),
        children: vec![],
    }
}

impl TreeSelectNode {
    /// Add a child node.
    pub fn child(mut self, node: TreeSelectNode) -> Self {
        self.children.push(node);
        self
    }

    /// Set all children at once.
    pub fn children(mut self, nodes: Vec<TreeSelectNode>) -> Self {
        self.children = nodes;
        self
    }
}

impl<M: Clone + 'static> TreeSelectBuilder<M> {
    /// Set the placeholder text shown when nothing is selected.
    pub fn placeholder(mut self, value: impl Into<String>) -> Self {
        self.placeholder = value.into();
        self
    }

    /// Add a root-level option node.
    pub fn option(mut self, node: TreeSelectNode) -> Self {
        self.options.push(node);
        self
    }

    /// Set the currently selected value.
    pub fn selected_value(mut self, value: Option<String>) -> Self {
        self.selected_value = value;
        self
    }

    /// Set whether the dropdown is open.
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }

    /// Set the message dispatched when the selection changes.
    pub fn on_change(mut self, msg: M) -> Self {
        self.on_change = Some(msg);
        self
    }

    /// Send `f(value)` when a node is clicked, with that node's value
    /// (ROADMAP 237). It takes the place of `on_change`.
    pub fn on_value(mut self, f: fn(&str) -> M) -> Self {
        self.on_value = Some(f);
        self
    }

    /// Send `msg` when the selection is clicked, to open or close it
    /// (ROADMAP 237). The host owns `open`.
    pub fn on_toggle(mut self, msg: M) -> Self {
        self.on_toggle = Some(msg);
        self
    }
}

/// Recursively render tree nodes into widget children with indentation.
fn render_tree_nodes<M: Clone + 'static>(
    nodes: &[TreeSelectNode],
    selected: &Option<String>,
    id_prefix: &str,
    depth: usize,
    message: &dyn Fn(&str) -> Option<M>,
) -> Vec<WidgetNode<M>> {
    let mut result = Vec::new();
    for (i, node) in nodes.iter().enumerate() {
        let is_selected = selected.as_ref().is_some_and(|s| s == &node.value);
        let indent_px = depth * 16;

        let mut row_builder = row::<M>().gap(4.0);
        // Create an indentation space
        if indent_px > 0 {
            row_builder =
                row_builder.child(label_builder(" ".repeat(indent_px)).decorative().build());
        }

        let node_key = format!("{id_prefix}-n{i}");
        let node_card = card::<M>()
            .key(node_key.as_str())
            .padding(4.0)
            .variant(if is_selected {
                CardVariant::Interactive
            } else {
                CardVariant::Plain
            })
            .child(label::<M>(node.label.clone()));
        row_builder = row_builder.child(clickable(
            node_card.build(),
            format!("{node_key}-select"),
            Part::Option(is_selected),
            message(&node.value),
        ));
        result.push(row_builder.build());

        // Render children recursively
        if !node.children.is_empty() {
            result.append(&mut render_tree_nodes::<M>(
                &node.children,
                selected,
                &format!("{id_prefix}-n{i}"),
                depth + 1,
                message,
            ));
        }
    }
    result
}

/// The labels from a root down to the node whose value is `value`
/// (ROADMAP 222).
fn label_path<'a>(nodes: &'a [TreeSelectNode], value: &str) -> Option<Vec<&'a str>> {
    nodes.iter().find_map(|node| {
        if node.value == value {
            return Some(vec![node.label.as_str()]);
        }
        let mut path = label_path(&node.children, value)?;
        path.insert(0, node.label.as_str());
        Some(path)
    })
}

impl<M: Clone + 'static> From<TreeSelectBuilder<M>> for WidgetNode<M> {
    fn from(b: TreeSelectBuilder<M>) -> Self {
        // ROADMAP 222: the selection reads as its path, "Documents / Taxes",
        // as cascader's; a value in no node reads as itself; the placeholder
        // is muted. It read "Selected" whatever was chosen.
        let selected_label = || -> WidgetNode<M> {
            match &b.selected_value {
                Some(value) => label::<M>(
                    label_path(&b.options, value).map_or_else(|| value.clone(), |p| p.join(" / ")),
                ),
                None => acmeui_widgets::style::Styled::text_color(
                    label_builder::<M>(&b.placeholder),
                    acmeui_widgets::style::ColorToken::MutedForeground,
                )
                .build(),
            }
        };

        // Closed: show selected or placeholder in a Card.
        if !b.open {
            let field = card::<M>()
                .variant(CardVariant::Outlined)
                .padding(8.0)
                .child(selected_label());
            return closed(field, b.id, b.on_toggle);
        }

        // Open: current selection label + dropdown tree
        let mut tree_items = vec![];
        tree_items.push(clickable(
            selected_label(),
            format!("{}-toggle", b.id.as_str()),
            Part::Opens(true),
            b.on_toggle.clone(),
        ));

        let mut dropdown = card::<M>().variant(CardVariant::Outlined);
        let rendered =
            render_tree_nodes::<M>(&b.options, &b.selected_value, b.id.as_str(), 0, &|value| {
                b.on_value.map(|f| f(value)).or(b.on_change.clone())
            });
        for r in rendered {
            dropdown = dropdown.child(r);
        }
        tree_items.push(dropdown.build());

        let mut col = column::<M>().gap(2.0);
        for item in tree_items {
            col = col.child(item);
        }
        col.key(b.id).build()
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
    fn tree_select_builder_defaults() {
        let ts = tree_select::<TestMsg>("ts");
        assert!(ts.placeholder.is_empty());
        assert!(ts.options.is_empty());
        assert!(ts.selected_value.is_none());
        assert!(!ts.open);
    }

    #[test]
    fn tree_select_closed_renders_card() {
        let node: WidgetNode<TestMsg> = tree_select("ts").placeholder("Pick...").into();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card variant when closed");
        };
        assert_eq!(c.variant, CardVariant::Outlined);
    }

    #[test]
    fn tree_select_open_renders_column() {
        let node: WidgetNode<TestMsg> = tree_select("ts")
            .option(tree_select_node("Root", "root").child(tree_select_node("Child", "child")))
            .open(true)
            .into();
        let WidgetNode::Column(col) = &node else {
            panic!("expected Column variant when open");
        };
        assert_eq!(col.children.len(), 2); // selected label + dropdown
    }

    fn shown(node: &WidgetNode<TestMsg>) -> &Label {
        let WidgetNode::Card(c) = node else {
            panic!("expected Card");
        };
        let WidgetNode::Label(l) = &c.children[0] else {
            panic!("expected the selection label");
        };
        l
    }

    /// ROADMAP 222: the selection reads as its path from the root; a value
    /// in no node reads as itself; the placeholder is muted.
    #[test]
    fn the_selection_reads_as_its_path() {
        let picker =
            |value: Option<&str>| -> WidgetNode<TestMsg> {
                tree_select("ts")
                    .placeholder("Folder")
                    .option(tree_select_node("Documents", "docs").child(
                        tree_select_node("Taxes", "tax").child(tree_select_node("2026", "y26")),
                    ))
                    .option(tree_select_node("Photos", "photos"))
                    .selected_value(value.map(str::to_string))
                    .into()
            };
        for (value, text) in [
            ("docs", "Documents"),
            ("tax", "Documents / Taxes"),
            ("y26", "Documents / Taxes / 2026"),
            ("photos", "Photos"),
            ("gone", "gone"),
        ] {
            let node = picker(Some(value));
            let l = shown(&node);
            assert_eq!(l.text, text);
            assert_eq!(l.style.text_color, None, "{value}");
        }
        let node = picker(None);
        let l = shown(&node);
        assert_eq!(l.text, "Folder");
        assert_eq!(
            l.style.text_color,
            Some(acmeui_widgets::style::ColorToken::MutedForeground)
        );
    }

    #[test]
    fn tree_select_node_has_children() {
        let node = tree_select_node("Parent", "p")
            .child(tree_select_node("Child A", "a"))
            .child(tree_select_node("Child B", "b"));
        assert_eq!(node.children.len(), 2);
    }

    #[test]
    fn tree_select_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = tree_select("ts")
            .option(tree_select_node("Item", "item"))
            .open(true)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert!(!layout.children.is_empty());
    }
}
