//! Bridge from [`WidgetNode`] to [`ViewNode`] for the runtime shadow tree.
//!
//! Converts descriptions into a `Vec<ViewNode>` forest for reconciliation.
//! Retained binding shares its stable identities with layout and accessibility;
//! focus eligibility includes containers carrying activation messages.

use std::fmt::Write as _;

use acmeui_core::ViewNode;
use acmeui_core::WidgetKey;

use crate::{TreeNode, WidgetNode};

/// Auto-key prefix used for widgets that do not have an explicit user-supplied
/// key (e.g. `Label`, `Separator`).
const AUTO_KEY_PREFIX: &str = "__auto";

/// Convert a [`WidgetNode`] forest into a `Vec<ViewNode>` forest.
///
/// Each widget variant is mapped to a `ViewNode` with:
/// - **key**: the widget's explicit key, or an auto-generated key based on the
///   parent path and child index.
/// - **kind**: a short descriptive string matching the variant name.
/// - **children**: recursively converted child/children.
/// - **focusable**: `true` for interactive widgets (Button, TextInput, etc.).
/// - **disabled**: `true` when the widget exposes a disabled flag.
///
/// # Auto-keying
///
/// Widgets without an explicit `WidgetKey` (`Label`, `Separator`) receive a
/// synthetic key `__auto:{parent_key}:{index}:{kind}`. This is **not** stable
/// across structural changes (insert/remove/reorder), but is sufficient for
/// Phase 1 diagnostics.
pub fn widget_to_views<M>(roots: &[WidgetNode<M>]) -> Vec<ViewNode> {
    let mut views = Vec::with_capacity(roots.len());
    // Auto keys are assembled here, so each costs only its own allocation.
    let mut scratch = String::new();
    for (i, w) in roots.iter().enumerate() {
        views.push(widget_to_view(w, "", i, &mut scratch));
    }
    views
}

fn widget_to_view<M>(
    widget: &WidgetNode<M>,
    parent_path: &str,
    index: usize,
    scratch: &mut String,
) -> ViewNode {
    match widget {
        // ── Containers ──────────────────────────────────────────────────────
        WidgetNode::Row(v) | WidgetNode::Column(v) | WidgetNode::Stack(v) => {
            let kind = match widget {
                WidgetNode::Row(_) => "row",
                WidgetNode::Column(_) => "column",
                _ => "stack",
            };
            let mut view = container_view(
                v.key.as_ref(),
                kind,
                &v.children,
                parent_path,
                index,
                scratch,
            );
            view.focusable = v.activation_message().is_some();
            view
        }
        WidgetNode::Card(v) => container_view(
            v.key.as_ref(),
            "card",
            &v.children,
            parent_path,
            index,
            scratch,
        ),
        WidgetNode::ScrollView(v) => container_view(
            Some(&v.key),
            "scroll_view",
            &v.children,
            parent_path,
            index,
            scratch,
        ),

        // ── Labels (no explicit key) ────────────────────────────────────────
        WidgetNode::Label(_l) => ViewNode {
            key: auto_key(scratch, parent_path, index, "label"),
            kind: "label".into(),
            children: vec![],
            focusable: false,
            disabled: false,
            // Store the label text in a secondary field is not possible with
            // ViewNode, so we log via the variant name. The text itself is
            // available from the original WidgetNode.
        },

        // ── Buttons ─────────────────────────────────────────────────────────
        WidgetNode::Button(v) => ViewNode {
            key: v.key.clone(),
            kind: "button".into(),
            children: vec![],
            focusable: true,
            disabled: v.disabled,
        },

        // ── Separator (no explicit key) ─────────────────────────────────────
        WidgetNode::Separator(_) => ViewNode {
            key: auto_key(scratch, parent_path, index, "separator"),
            kind: "separator".into(),
            children: vec![],
            focusable: false,
            disabled: false,
        },

        // ── TextInput ───────────────────────────────────────────────────────
        WidgetNode::TextInput(v) => ViewNode {
            key: v.key.clone(),
            kind: "text_input".into(),
            children: vec![],
            focusable: true,
            disabled: v.disabled,
        },

        // ── Overlays ────────────────────────────────────────────────────────
        WidgetNode::Tooltip(v) => {
            // Tooltip has a single child; treat transparently but keep in tree.
            let child = widget_to_view(&v.child, v.key.as_str(), 0, scratch);
            ViewNode {
                key: v.key.clone(),
                kind: "tooltip".into(),
                children: vec![child],
                focusable: false,
                disabled: false,
            }
        }
        WidgetNode::Popover(v) => {
            // Popover has [anchor, content] children.
            let children: Vec<ViewNode> = v
                .children
                .iter()
                .enumerate()
                .map(|(i, c)| widget_to_view(c, v.key.as_str(), i, scratch))
                .collect();
            ViewNode {
                key: v.key.clone(),
                kind: "popover".into(),
                children,
                focusable: false,
                disabled: false,
            }
        }
        WidgetNode::Menu(v) => ViewNode {
            key: v.key.clone(),
            kind: "menu".into(),
            // Menu items are MenuItem structs, not WidgetNodes — no children
            // in the view tree for Phase 1.
            children: vec![],
            focusable: false,
            disabled: false,
        },
        WidgetNode::Dialog(v) => {
            let content = widget_to_view(&v.content, v.key.as_str(), 0, scratch);
            ViewNode {
                key: v.key.clone(),
                kind: "dialog".into(),
                children: vec![content],
                focusable: false,
                disabled: false,
            }
        }

        // ── Data widgets ────────────────────────────────────────────────────
        WidgetNode::VirtualList(v) => {
            // Children are the full list (visible-range selection is not
            // replicated in the view tree for Phase 1).
            container_view(
                Some(&v.key),
                "virtual_list",
                &v.children,
                parent_path,
                index,
                scratch,
            )
        }
        WidgetNode::Tree(v) => {
            // Tree uses visible_nodes() for layout; for the shadow view we
            // just use the top-level TreeNode children's content widgets.
            let children: Vec<ViewNode> = v
                .children
                .iter()
                .enumerate()
                .map(|(i, tn)| {
                    // Each visible tree node's content widget.
                    let mut vn = widget_to_view(&tn.content, v.key.as_str(), i, scratch);
                    vn.kind = "tree_node".into();
                    vn
                })
                .collect();
            ViewNode {
                key: v.key.clone(),
                kind: "tree".into(),
                children,
                focusable: true,
                disabled: false,
            }
        }
        WidgetNode::Table(v) => {
            // all_cells is a flat list of all cell widgets.
            container_view(
                Some(&v.key),
                "table",
                &v.all_cells,
                parent_path,
                index,
                scratch,
            )
        }
        WidgetNode::DataGrid(v) => container_view(
            Some(&v.key),
            "data_grid",
            &v.all_cells,
            parent_path,
            index,
            scratch,
        ),

        // ── Navigation widgets ──────────────────────────────────────────────
        WidgetNode::NavRail(v) => container_view(
            Some(&v.key),
            "nav_rail",
            &v.children,
            parent_path,
            index,
            scratch,
        ),
        WidgetNode::Sidebar(v) => container_view(
            Some(&v.key),
            "sidebar",
            &v.children,
            parent_path,
            index,
            scratch,
        ),
        WidgetNode::TabBar(v) => container_view(
            Some(&v.key),
            "tab_bar",
            &v.children,
            parent_path,
            index,
            scratch,
        ),
        WidgetNode::Breadcrumb(v) => container_view(
            Some(&v.key),
            "breadcrumb",
            &v.children,
            parent_path,
            index,
            scratch,
        ),
        WidgetNode::Canvas(v) => ViewNode {
            key: v
                .id
                .clone()
                .unwrap_or_else(|| auto_key(scratch, parent_path, index, "canvas")),
            kind: "canvas".into(),
            children: vec![],
            focusable: v.on_click.is_some(),
            disabled: v.disabled,
        },
    }
}

/// The widget children that [`widget_to_views`] converts into `ViewNode`
/// children, in the same order. [`crate::retained_binding`] walks the widget
/// tree with this function so its node pairing matches the retained tree by
/// construction; a unit test keeps the two traversals in sync.
pub(crate) fn view_child_widgets<M>(widget: &WidgetNode<M>) -> ViewChildren<'_, M> {
    let widgets: &[WidgetNode<M>] = match widget {
        WidgetNode::Row(v) => &v.children,
        WidgetNode::Column(v) => &v.children,
        WidgetNode::Stack(v) => &v.children,
        WidgetNode::Card(v) => &v.children,
        WidgetNode::ScrollView(v) => &v.children,
        WidgetNode::VirtualList(v) => &v.children,
        WidgetNode::NavRail(v) => &v.children,
        WidgetNode::Sidebar(v) => &v.children,
        WidgetNode::TabBar(v) => &v.children,
        WidgetNode::Breadcrumb(v) => &v.children,
        WidgetNode::Table(v) => &v.all_cells,
        WidgetNode::DataGrid(v) => &v.all_cells,
        WidgetNode::Tree(v) => return ViewChildren::TreeNodes(v.children.iter()),
        WidgetNode::Tooltip(v) => std::slice::from_ref(v.child.as_ref()),
        WidgetNode::Popover(v) => &v.children,
        WidgetNode::Dialog(v) => std::slice::from_ref(v.content.as_ref()),
        WidgetNode::Label(_)
        | WidgetNode::Button(_)
        | WidgetNode::Separator(_)
        | WidgetNode::TextInput(_)
        | WidgetNode::Menu(_)
        | WidgetNode::Canvas(_) => &[],
    };
    ViewChildren::Widgets(widgets.iter())
}

/// Borrowed iterator returned by [`view_child_widgets`]; it allocates nothing.
pub(crate) enum ViewChildren<'a, M> {
    Widgets(std::slice::Iter<'a, WidgetNode<M>>),
    TreeNodes(std::slice::Iter<'a, TreeNode<M>>),
}

impl<'a, M> Iterator for ViewChildren<'a, M> {
    type Item = &'a WidgetNode<M>;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Widgets(widgets) => widgets.next(),
            Self::TreeNodes(nodes) => nodes.next().map(|node| &node.content),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            Self::Widgets(widgets) => widgets.size_hint(),
            Self::TreeNodes(nodes) => nodes.size_hint(),
        }
    }
}

impl<M> ExactSizeIterator for ViewChildren<'_, M> {}

/// Helper: build a `ViewNode` for a container-style widget.
fn container_view<M>(
    key: Option<&WidgetKey>,
    kind: &str,
    children: &[WidgetNode<M>],
    parent_path: &str,
    index: usize,
    scratch: &mut String,
) -> ViewNode {
    let actual_key = match key {
        Some(k) => k.clone(),
        None => auto_key(scratch, parent_path, index, kind),
    };
    let child_views: Vec<ViewNode> = children
        .iter()
        .enumerate()
        .map(|(i, c)| widget_to_view(c, actual_key.as_str(), i, scratch))
        .collect();
    ViewNode {
        key: actual_key,
        kind: kind.into(),
        children: child_views,
        focusable: false,
        disabled: false,
    }
}

/// Generate an auto-key for widgets without an explicit key:
/// `__auto[:{parent_path}]:{index}:{kind}`, assembled in `scratch`.
fn auto_key(scratch: &mut String, parent_path: &str, index: usize, kind: &str) -> WidgetKey {
    scratch.clear();
    scratch.push_str(AUTO_KEY_PREFIX);
    if !parent_path.is_empty() {
        scratch.push(':');
        scratch.push_str(parent_path);
    }
    scratch.push(':');
    // Writing to a `String` cannot fail.
    let _ = write!(scratch, "{index}");
    scratch.push(':');
    scratch.push_str(kind);
    WidgetKey::new(scratch.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{button, column, label, row, scroll_view, separator, text_input};

    #[test]
    fn empty_root_produces_empty_views() {
        let views = widget_to_views::<()>(&[]);
        assert!(views.is_empty());
    }

    #[test]
    fn single_label_has_auto_key() {
        let views = widget_to_views(&[label::<()>("Hello")]);
        assert_eq!(views.len(), 1);
        assert!(views[0].key.as_str().starts_with(AUTO_KEY_PREFIX));
        assert_eq!(views[0].kind, "label");
        assert!(!views[0].focusable);
    }

    #[test]
    fn button_has_explicit_key() {
        let views = widget_to_views(&[WidgetNode::from(button::<()>("ok_btn", "OK"))]);
        assert_eq!(views[0].key.as_str(), "ok_btn");
        assert_eq!(views[0].kind, "button");
        assert!(views[0].focusable);
    }

    #[test]
    fn disabled_button_reflected() {
        let views = widget_to_views(&[WidgetNode::from(
            button::<()>("disabled_btn", "Nope").disabled(true),
        )]);
        assert!(views[0].disabled);
    }

    #[test]
    fn column_contains_child_labels() {
        let col = column::<()>().child(label("A")).child(label("B")).build();
        let views = widget_to_views(&[col]);
        assert_eq!(views.len(), 1);
        assert_eq!(views[0].kind, "column");
        // Column has an auto-key because Container has key=None.
        assert!(views[0].key.as_str().starts_with(AUTO_KEY_PREFIX));
        assert_eq!(views[0].children.len(), 2);
        assert_eq!(views[0].children[0].kind, "label");
        assert_eq!(views[0].children[1].kind, "label");
    }

    #[test]
    fn row_with_keyed_container() {
        let row = row::<()>().key("my_row").child(label("X")).build();
        let views = widget_to_views(&[row]);
        assert_eq!(views[0].key.as_str(), "my_row");
        assert_eq!(views[0].kind, "row");
    }

    #[test]
    fn text_input_is_focusable() {
        let views = widget_to_views(&[text_input::<()>("name_input").build()]);
        assert!(views[0].focusable);
        assert_eq!(views[0].key.as_str(), "name_input");
    }

    #[test]
    fn separator_has_auto_key() {
        let views = widget_to_views(&[separator::<()>()]);
        assert_eq!(views[0].kind, "separator");
        assert!(views[0].key.as_str().starts_with(AUTO_KEY_PREFIX));
    }

    #[test]
    fn scroll_view_children_are_preserved() {
        let sv = scroll_view::<()>("sv").child(label("inner")).build();
        let views = widget_to_views(&[sv]);
        assert_eq!(views[0].key.as_str(), "sv");
        assert_eq!(views[0].kind, "scroll_view");
        assert_eq!(views[0].children.len(), 1);
        assert_eq!(views[0].children[0].kind, "label");
    }

    #[test]
    fn duplicate_label_keys_detected() {
        // Two unkeyed Labels side by side will have distinct auto-keys
        // because they have different indices.
        let col = column::<()>().child(label("A")).child(label("B")).build();
        let views = widget_to_views(&[col]);
        assert_eq!(views[0].children.len(), 2);
        assert_ne!(
            views[0].children[0].key.as_str(),
            views[0].children[1].key.as_str()
        );
    }

    /// The synthetic keys are part of the retained identity: their text must
    /// not depend on how it is assembled.
    #[test]
    fn auto_keys_are_spelled_exactly() {
        let mut scratch = String::from("left over from the previous key");
        for parent in ["", "root", "__auto:0:column", "a:b", "\u{7e41}\u{9ad4}"] {
            for index in [0, 7, 10, 1_234_567, usize::MAX] {
                let expected = if parent.is_empty() {
                    format!("__auto:{index}:label")
                } else {
                    format!("__auto:{parent}:{index}:label")
                };
                let key = auto_key(&mut scratch, parent, index, "label");
                assert_eq!(key.as_str(), expected);
            }
        }
        let tree = column::<()>()
            .child(label("A"))
            .child(row::<()>().child(separator::<()>()).build())
            .build();
        let views = widget_to_views(&[label::<()>("first"), tree]);
        assert_eq!(views[0].key.as_str(), "__auto:0:label");
        assert_eq!(views[1].key.as_str(), "__auto:1:column");
        let children = &views[1].children;
        assert_eq!(children[0].key.as_str(), "__auto:__auto:1:column:0:label");
        assert_eq!(children[1].key.as_str(), "__auto:__auto:1:column:1:row");
        assert_eq!(
            children[1].children[0].key.as_str(),
            "__auto:__auto:__auto:1:column:1:row:0:separator"
        );
    }

    #[test]
    fn container_auto_keys_differ_by_index() {
        let col = column::<()>()
            .child(separator::<()>())
            .child(separator::<()>())
            .build();
        let views = widget_to_views(&[col]);
        assert_ne!(
            views[0].children[0].key.as_str(),
            views[0].children[1].key.as_str()
        );
    }
}

#[cfg(test)]
#[path = "container_focus_tests.rs"]
mod container_focus_tests;
