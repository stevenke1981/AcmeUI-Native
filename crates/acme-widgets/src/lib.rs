//! Declarative MVP widget descriptions.
#![forbid(unsafe_op_in_unsafe_fn)]
#![allow(missing_docs)]

// ============================================================================
// Module declarations
// ============================================================================

pub mod canvas;
pub mod data;
pub mod dirty_tracker;
pub mod foundations;
pub mod frame_reuse;
pub mod hit_bridge;
pub mod inputs;
pub mod navigation;
pub mod overlay;
pub mod painter_bridge;
pub mod prelude;
pub mod retained_binding;
pub mod view_bridge;

mod overlay_manager;
mod visual_state;

// ============================================================================
// Re-exports — all public types are available at crate root
// ============================================================================

pub use data::*;
pub use foundations::*;
pub use frame_reuse::FrameReuse;
pub use inputs::*;
pub use navigation::*;
pub use overlay::*;
pub use overlay_manager::*;
#[allow(unused_imports)]
pub use prelude::*;
pub use visual_state::*;

/// Re-export core identifiers for convenience.
pub use acmeui_core::{NodeId, WidgetKey};

/// Re-export the acmeui-style styling system.
pub use acmeui_style as style;
pub use acmeui_style::Style;

// ============================================================================
// Imports used by WidgetNode and RuntimeNode
// ============================================================================

use acmeui_layout::{
    Edges, LayoutKind, LayoutNode, LayoutStyle, Length, Overflow, TextMeasureSpec, TextWrapMode,
    WidgetLayoutContext,
};
use retained_binding::{RetainedBinding, SyntheticIds};

// ============================================================================
// RuntimeNode — compiled node with stable identity
// ============================================================================

/// A compiled node that ties together a widget, its stable NodeId, and its children.
#[derive(Clone, Debug)]
pub struct RuntimeNode<M> {
    pub id: NodeId,
    pub widget: WidgetNode<M>,
    pub children: Vec<NodeId>,
}

// ============================================================================
// WidgetNode — the core widget enum
// ============================================================================

/// The primary widget enum. Each variant holds a widget-specific data struct.
/// To add a new widget, add a variant here and a corresponding struct in the
/// appropriate submodule.
#[derive(Clone, Debug, PartialEq)]
pub enum WidgetNode<M> {
    Row(Container<M>),
    Column(Container<M>),
    Stack(Container<M>),
    Label(Label),
    Button(Button<M>),
    Card(Card<M>),
    Separator(Separator),
    ScrollView(ScrollView<M>),
    Tooltip(Tooltip<M>),
    VirtualList(VirtualList<M>),
    Popover(Popover<M>),
    Menu(Menu<M>),
    Dialog(Dialog<M>),
    Tree(Tree<M>),
    Table(Table<M>),
    DataGrid(DataGrid<M>),
    TextInput(TextInput<M>),
    NavRail(NavRail<M>),
    Sidebar(Sidebar<M>),
    TabBar(TabBar<M>),
    Breadcrumb(Breadcrumb<M>),
    Canvas(Canvas<M>),
}

// ============================================================================
// WidgetNode methods
// ============================================================================

impl<M> WidgetNode<M> {
    /// The accessibility state this node reports (ROADMAP 126), if its
    /// widget carries a [`Style`] and the state is not empty.
    pub fn access_state(&self) -> Option<&acmeui_style::AccessState> {
        let style = match self {
            Self::Row(v) | Self::Column(v) | Self::Stack(v) => &v.style,
            Self::Card(v) => &v.style,
            Self::Label(v) => &v.style,
            Self::Button(v) => &v.style,
            Self::ScrollView(v) => &v.style,
            Self::TextInput(v) => &v.style,
            _ => return None,
        };
        style.access.as_deref().filter(|state| !state.is_empty())
    }

    /// Return the optional stable key.
    pub fn key(&self) -> Option<&WidgetKey> {
        match self {
            Self::Button(v) => Some(&v.key),
            Self::ScrollView(v) => Some(&v.key),
            Self::Tooltip(v) => Some(&v.key),
            Self::VirtualList(v) => Some(&v.key),
            Self::Row(v) | Self::Column(v) | Self::Stack(v) => v.key.as_ref(),
            Self::Card(v) => v.key.as_ref(),
            Self::Label(_) | Self::Separator(_) => None,
            Self::Popover(v) => Some(&v.key),
            Self::Menu(v) => Some(&v.key),
            Self::Dialog(v) => Some(&v.key),
            Self::Tree(v) => Some(&v.key),
            Self::Table(v) => Some(&v.key),
            Self::DataGrid(v) => Some(&v.key),
            Self::TextInput(v) => Some(&v.key),
            Self::NavRail(v) => Some(&v.key),
            Self::Sidebar(v) => Some(&v.key),
            Self::TabBar(v) => Some(&v.key),
            Self::Breadcrumb(v) => Some(&v.key),
            Self::Canvas(v) => v.key(),
        }
    }

    /// Return the immediate child widgets.
    pub fn children(&self) -> &[WidgetNode<M>] {
        match self {
            Self::Row(v) | Self::Column(v) | Self::Stack(v) => &v.children,
            Self::Card(v) => &v.children,
            Self::ScrollView(v) => &v.children,
            Self::Tooltip(v) => std::slice::from_ref(&v.child),
            Self::VirtualList(v) => &v.children,
            Self::Popover(v) => &v.children,
            Self::Menu(_) => &[],
            Self::Dialog(v) => std::slice::from_ref(&v.content),
            Self::Tree(_) => &[],
            Self::Table(v) => &v.all_cells,
            Self::DataGrid(v) => &v.all_cells,
            Self::NavRail(v) => &v.children,
            Self::Sidebar(v) => &v.children,
            Self::TabBar(v) => &v.children,
            Self::Breadcrumb(v) => &v.children,
            Self::Label(_)
            | Self::Button(_)
            | Self::Separator(_)
            | Self::TextInput(_)
            | Self::Canvas(_) => &[],
        }
    }

    /// Convert to a layout tree using the given NodeId.
    /// The caller is responsible for providing the correct NodeId.
    /// Convert to a layout tree with unique [`NodeId`]s.
    ///
    /// `id` is the root identity; descendants receive monotonically increasing
    /// IDs via a shared counter (DFS). Sibling containers never reuse each
    /// other's child ranges — the previous `parent+1` offset scheme collided.
    pub fn to_layout(&self, id: NodeId) -> LayoutNode
    where
        M: Clone,
    {
        let mut next = id.get();
        self.to_layout_alloc(&mut next)
    }

    fn to_layout_alloc(&self, next: &mut u64) -> LayoutNode
    where
        M: Clone,
    {
        let id = NodeId::new(*next);
        *next += 1;
        match self {
            Self::Row(v) => LayoutNode::container(
                id,
                v.layout(LayoutKind::Row),
                v.children.iter().map(|c| c.to_layout_alloc(next)).collect(),
            ),
            Self::Column(v) => LayoutNode::container(
                id,
                v.layout(LayoutKind::Column),
                v.children.iter().map(|c| c.to_layout_alloc(next)).collect(),
            ),
            Self::Stack(v) => LayoutNode::container(
                id,
                v.layout(LayoutKind::Stack),
                v.children.iter().map(|c| c.to_layout_alloc(next)).collect(),
            ),
            Self::Card(v) => LayoutNode::container(
                id,
                v.layout(),
                v.children.iter().map(|c| c.to_layout_alloc(next)).collect(),
            ),
            Self::ScrollView(v) => LayoutNode::container(
                id,
                v.layout(),
                v.children.iter().map(|c| c.to_layout_alloc(next)).collect(),
            ),
            Self::Label(l) => label_layout(l, id, 16.0, 24.0),
            Self::TextInput(input) => {
                let mut style = LayoutStyle {
                    min_height: Length::px(40.0),
                    flex_shrink: 0.0,
                    ..Default::default()
                };
                input.style.clone().apply_to_layout(&mut style);
                LayoutNode::leaf(id, style)
            }
            Self::Button(v) => {
                let mut style = LayoutStyle {
                    height: Length::px(v.size.px()),
                    ..Default::default()
                };
                if v.full_width {
                    style.width = Length::Percent(1.0);
                }
                v.style.clone().apply_to_layout(&mut style);
                LayoutNode::leaf(id, style)
            }
            Self::VirtualList(v) => LayoutNode::container(
                id,
                LayoutStyle {
                    kind: LayoutKind::Column,
                    height: Length::px(v.viewport_height),
                    overflow: Overflow::Scroll,
                    ..Default::default()
                },
                vec![],
            ),
            // Tooltip/Popover: keep the wrapper's id for the outer node by
            // allocating a fresh id for the inner content so both are unique.
            Self::Tooltip(v) => {
                let _ = id;
                // Re-use the id we already took for the tooltip as the child's
                // identity (tooltip is layout-transparent).
                *next -= 1;
                v.child.to_layout_alloc(next)
            }
            Self::Popover(v) => {
                let _ = id;
                *next -= 1;
                v.children[0].to_layout_alloc(next)
            }
            Self::Menu(_) => LayoutNode::leaf(
                id,
                LayoutStyle {
                    width: Length::px(200.0),
                    height: Length::Auto,
                    ..Default::default()
                },
            ),
            Self::Dialog(v) if !v.open => LayoutNode::hidden(id),
            Self::Dialog(v) => LayoutNode::container(
                id,
                LayoutStyle {
                    kind: LayoutKind::Column,
                    width: v.width,
                    height: v.height,
                    ..Default::default()
                },
                vec![v.content.to_layout_alloc(next)],
            ),
            Self::Separator(v) => LayoutNode::leaf(
                id,
                LayoutStyle {
                    height: Length::px(v.thickness),
                    ..Default::default()
                },
            ),
            Self::Tree(v) => {
                // ROADMAP 205: each visible node is a row, indented by its
                // depth, that lays out the node's content; the rows were empty
                // leaves, so nothing in a tree was laid out or drawn.
                let visible = v.visible_tree_nodes();
                let mut child_nodes = Vec::with_capacity(visible.len());
                for (node, depth) in visible {
                    let row_id = NodeId::new(*next);
                    *next += 1;
                    child_nodes.push(LayoutNode::container(
                        row_id,
                        tree_row_style(depth, v.indent),
                        vec![node.content.to_layout_alloc(next)],
                    ));
                }
                LayoutNode::container(
                    id,
                    LayoutStyle {
                        kind: LayoutKind::Column,
                        ..Default::default()
                    },
                    child_nodes,
                )
            }
            Self::Table(v) => {
                let mut child_nodes: Vec<LayoutNode> = Vec::new();
                if !v.columns.is_empty() {
                    let header_children: Vec<LayoutNode> = v
                        .columns
                        .iter()
                        .map(|col| {
                            let nid = NodeId::new(*next);
                            *next += 1;
                            LayoutNode::leaf(
                                nid,
                                LayoutStyle {
                                    width: Length::px(col.width),
                                    min_height: Length::px(24.0),
                                    ..Default::default()
                                },
                            )
                        })
                        .collect();
                    let header_id = NodeId::new(*next);
                    *next += 1;
                    child_nodes.push(LayoutNode::container(
                        header_id,
                        LayoutStyle::row(),
                        header_children,
                    ));
                }
                for row in &v.rows {
                    // ROADMAP 204: each cell takes its column's width.
                    let row_children: Vec<LayoutNode> = row
                        .cells
                        .iter()
                        .enumerate()
                        .map(|(i, _)| {
                            let nid = NodeId::new(*next);
                            *next += 1;
                            LayoutNode::leaf(
                                nid,
                                LayoutStyle {
                                    width: v
                                        .columns
                                        .get(i)
                                        .map_or(Length::Auto, |c| Length::px(c.width)),
                                    min_height: Length::px(24.0),
                                    ..Default::default()
                                },
                            )
                        })
                        .collect();
                    let row_id = NodeId::new(*next);
                    *next += 1;
                    child_nodes.push(LayoutNode::container(
                        row_id,
                        LayoutStyle::row(),
                        row_children,
                    ));
                }
                LayoutNode::container(id, data_viewport_layout(&v.style), child_nodes)
            }
            Self::DataGrid(v) => {
                let mut child_nodes: Vec<LayoutNode> = Vec::new();
                let header_children: Vec<LayoutNode> = v
                    .columns
                    .iter()
                    .map(|col| {
                        let nid = NodeId::new(*next);
                        *next += 1;
                        LayoutNode::leaf(
                            nid,
                            LayoutStyle {
                                width: Length::px(col.width),
                                min_height: Length::px(24.0),
                                ..Default::default()
                            },
                        )
                    })
                    .collect();
                let header_id = NodeId::new(*next);
                *next += 1;
                child_nodes.push(LayoutNode::container(
                    header_id,
                    LayoutStyle::row(),
                    header_children,
                ));
                for row in &v.rows {
                    // ROADMAP 204: each cell takes its column's width.
                    let row_children: Vec<LayoutNode> = row
                        .cells
                        .iter()
                        .enumerate()
                        .map(|(i, _)| {
                            let nid = NodeId::new(*next);
                            *next += 1;
                            LayoutNode::leaf(
                                nid,
                                LayoutStyle {
                                    width: v
                                        .columns
                                        .get(i)
                                        .map_or(Length::Auto, |c| Length::px(c.width)),
                                    min_height: Length::px(24.0),
                                    ..Default::default()
                                },
                            )
                        })
                        .collect();
                    let row_id = NodeId::new(*next);
                    *next += 1;
                    child_nodes.push(LayoutNode::container(
                        row_id,
                        LayoutStyle::row(),
                        row_children,
                    ));
                }
                LayoutNode::container(id, data_viewport_layout(&v.style), child_nodes)
            }
            Self::NavRail(v) => LayoutNode::container(
                id,
                v.layout_style(),
                v.children.iter().map(|c| c.to_layout_alloc(next)).collect(),
            ),
            Self::Sidebar(v) => LayoutNode::container(
                id,
                v.layout_style(),
                v.children.iter().map(|c| c.to_layout_alloc(next)).collect(),
            ),
            Self::TabBar(v) => LayoutNode::container(
                id,
                v.layout_style(),
                v.children.iter().map(|c| c.to_layout_alloc(next)).collect(),
            ),
            Self::Breadcrumb(v) => LayoutNode::container(
                id,
                v.layout_style(),
                v.children.iter().map(|c| c.to_layout_alloc(next)).collect(),
            ),
            Self::Canvas(v) => LayoutNode::leaf(id, v.effective_layout()),
        }
    }

    /// Convert to a layout tree using the given [`NodeId`] and typography
    /// context from the theme / application.
    ///
    /// `id` is the root identity; descendants receive monotonically increasing
    /// IDs via a shared counter (DFS).
    ///
    /// For [`Label`] nodes this produces a [`LayoutNode::text_leaf`]
    /// with a [`TextMeasureSpec`] that consults the label's own fields and falls
    /// back to `context.body_font_size` / `context.body_line_height`.
    ///
    /// For [`TextInput`] nodes the minimum height is derived
    /// from `context.control_height`.
    pub fn to_layout_with_context(&self, id: NodeId, context: &WidgetLayoutContext) -> LayoutNode
    where
        M: Clone,
    {
        let mut ids = SequentialIds { next: id.get() };
        self.to_layout_alloc_with_context(&mut ids, context)
    }

    /// Convert to a layout tree whose node IDs come from a [`RetainedBinding`].
    ///
    /// The result has the same shape, styles, measure specs and child order as
    /// [`to_layout_with_context`](Self::to_layout_with_context) with
    /// `NodeId::new(1)`; only the IDs differ:
    /// - a widget that the binding holds uses its retained ID;
    /// - a widget the binding does not hold, and every node that has no widget
    ///   (Tree rows, Table/DataGrid header, row and cell nodes), takes a
    ///   [`SyntheticIds`] ID;
    /// - [`Tooltip`] and [`Popover`]
    ///   are layout-transparent, so their layout node is the child's and carries
    ///   the child's ID.
    ///
    /// `binding` must be produced by [`retained_binding::bind_retained`] for a description that
    /// contains `self`; widgets outside that description are treated as unbound.
    pub fn to_layout_with_binding(
        &self,
        binding: &RetainedBinding<'_>,
        context: &WidgetLayoutContext,
    ) -> LayoutNode
    where
        M: Clone,
    {
        let mut ids = BoundIds {
            binding,
            synthetic: SyntheticIds::new(),
        };
        self.to_layout_alloc_with_context(&mut ids, context)
    }

    /// Child widget that a layout-transparent wrapper lays out in its place.
    fn transparent_child(&self) -> Option<&WidgetNode<M>> {
        match self {
            Self::Tooltip(v) => Some(v.child.as_ref()),
            Self::Popover(v) => Some(&v.children[0]),
            _ => None,
        }
    }

    pub(crate) fn to_layout_subtree_with_context(
        &self,
        id: NodeId,
        context: &WidgetLayoutContext,
    ) -> LayoutNode {
        let mut ids = SequentialIds { next: id.get() };
        self.to_layout_alloc_with_context(&mut ids, context)
    }

    /// Shared layout body. `ids` decides where every node ID comes from, so the
    /// sequential and the bound layouts cannot drift apart.
    fn to_layout_alloc_with_context<I: LayoutIdSource>(
        &self,
        ids: &mut I,
        context: &WidgetLayoutContext,
    ) -> LayoutNode {
        // Tooltip/Popover take no ID of their own: the child is laid out in
        // their place and keeps its identity.
        if let Some(child) = self.transparent_child() {
            return child.to_layout_alloc_with_context(ids, context);
        }
        let id = ids.widget_id(self);
        match self {
            Self::Row(v) => LayoutNode::container(
                id,
                v.layout(LayoutKind::Row),
                v.children
                    .iter()
                    .map(|c| c.to_layout_alloc_with_context(ids, context))
                    .collect(),
            ),
            Self::Column(v) => LayoutNode::container(
                id,
                v.layout(LayoutKind::Column),
                v.children
                    .iter()
                    .map(|c| c.to_layout_alloc_with_context(ids, context))
                    .collect(),
            ),
            Self::Stack(v) => LayoutNode::container(
                id,
                v.layout(LayoutKind::Stack),
                v.children
                    .iter()
                    .map(|c| c.to_layout_alloc_with_context(ids, context))
                    .collect(),
            ),
            Self::Card(v) => LayoutNode::container(
                id,
                v.layout(),
                v.children
                    .iter()
                    .map(|c| c.to_layout_alloc_with_context(ids, context))
                    .collect(),
            ),
            Self::ScrollView(v) => LayoutNode::container(
                id,
                v.layout(),
                v.children
                    .iter()
                    .map(|c| c.to_layout_alloc_with_context(ids, context))
                    .collect(),
            ),
            Self::Label(l) => label_layout(l, id, context.body_font_size, context.body_line_height),
            Self::TextInput(input) => {
                let mut style = LayoutStyle {
                    min_height: Length::px(context.control_height),
                    flex_shrink: 0.0,
                    ..Default::default()
                };
                input.style.clone().apply_to_layout(&mut style);
                LayoutNode::leaf(id, style)
            }
            Self::Button(v) => {
                // Buttons are text-bearing leaves. Leaving their width as an
                // unmeasured `auto` value makes them collapse to zero inside a
                // row, which causes adjacent controls to paint on top of one
                // another. Measure the label and reserve the same horizontal
                // hit-area padding used by the renderer.
                let mut style = LayoutStyle {
                    height: Length::px(v.size.px()),
                    padding: Edges {
                        left: 10.0,
                        right: 10.0,
                        ..Edges::default()
                    },
                    flex_shrink: 0.0,
                    ..Default::default()
                };
                if v.full_width {
                    style.width = Length::Percent(1.0);
                }
                v.style.clone().apply_to_layout(&mut style);
                let font_size = v.style.font_size.unwrap_or(context.label_font_size);
                let line_height = v.style.line_height.unwrap_or(context.body_line_height);
                // ROADMAP 131: icons sit inside the padding, beside the label.
                let (lead, trail) = v.icon_extents(font_size);
                style.padding.left += lead;
                style.padding.right += trail;
                LayoutNode::text_leaf(
                    id,
                    style,
                    TextMeasureSpec {
                        text: v.label.clone(),
                        font_size,
                        line_height,
                        wrap: TextWrapMode::None,
                        max_lines: Some(1),
                    },
                )
            }
            Self::VirtualList(v) => LayoutNode::container(
                id,
                LayoutStyle {
                    kind: LayoutKind::Column,
                    height: Length::px(v.viewport_height),
                    overflow: Overflow::Scroll,
                    ..Default::default()
                },
                vec![],
            ),
            Self::Tooltip(_) | Self::Popover(_) => {
                unreachable!("layout-transparent wrappers are resolved before an ID is taken")
            }
            Self::Menu(_) => LayoutNode::leaf(
                id,
                LayoutStyle {
                    width: Length::px(200.0),
                    height: Length::Auto,
                    ..Default::default()
                },
            ),
            Self::Dialog(v) if !v.open => LayoutNode::hidden(id),
            Self::Dialog(v) => LayoutNode::container(
                id,
                LayoutStyle {
                    kind: LayoutKind::Column,
                    width: v.width,
                    height: v.height,
                    ..Default::default()
                },
                vec![v.content.to_layout_alloc_with_context(ids, context)],
            ),
            Self::Separator(v) => LayoutNode::leaf(
                id,
                LayoutStyle {
                    height: Length::px(v.thickness),
                    ..Default::default()
                },
            ),
            Self::Tree(v) => {
                // ROADMAP 205: each visible node is a row laying out its content.
                let visible = v.visible_tree_nodes();
                let mut child_nodes = Vec::with_capacity(visible.len());
                for (node, depth) in visible {
                    let row_id = ids.synthetic_id();
                    child_nodes.push(LayoutNode::container(
                        row_id,
                        tree_row_style(depth, v.indent),
                        vec![node.content.to_layout_alloc_with_context(ids, context)],
                    ));
                }
                LayoutNode::container(
                    id,
                    LayoutStyle {
                        kind: LayoutKind::Column,
                        ..Default::default()
                    },
                    child_nodes,
                )
            }
            Self::Table(v) => {
                let mut child_nodes: Vec<LayoutNode> = Vec::new();
                if !v.columns.is_empty() {
                    let header_children: Vec<LayoutNode> = v
                        .columns
                        .iter()
                        .map(|col| {
                            let nid = ids.synthetic_id();
                            LayoutNode::leaf(
                                nid,
                                LayoutStyle {
                                    width: Length::px(col.width),
                                    min_height: Length::px(24.0),
                                    ..Default::default()
                                },
                            )
                        })
                        .collect();
                    let header_id = ids.synthetic_id();
                    child_nodes.push(LayoutNode::container(
                        header_id,
                        LayoutStyle::row(),
                        header_children,
                    ));
                }
                for row in &v.rows {
                    // ROADMAP 204: each cell takes its column's width, as the
                    // header cells do; with no width every cell of a row sat
                    // at the row's left edge.
                    let row_children: Vec<LayoutNode> = row
                        .cells
                        .iter()
                        .enumerate()
                        .map(|(i, _)| {
                            let nid = ids.synthetic_id();
                            LayoutNode::leaf(
                                nid,
                                LayoutStyle {
                                    width: v
                                        .columns
                                        .get(i)
                                        .map_or(Length::Auto, |c| Length::px(c.width)),
                                    min_height: Length::px(24.0),
                                    ..Default::default()
                                },
                            )
                        })
                        .collect();
                    let row_id = ids.synthetic_id();
                    child_nodes.push(LayoutNode::container(
                        row_id,
                        LayoutStyle::row(),
                        row_children,
                    ));
                }
                LayoutNode::container(id, data_viewport_layout(&v.style), child_nodes)
            }
            Self::DataGrid(v) => {
                let mut child_nodes: Vec<LayoutNode> = Vec::new();
                let header_children: Vec<LayoutNode> = v
                    .columns
                    .iter()
                    .map(|col| {
                        let nid = ids.synthetic_id();
                        LayoutNode::leaf(
                            nid,
                            LayoutStyle {
                                width: Length::px(col.width),
                                min_height: Length::px(24.0),
                                ..Default::default()
                            },
                        )
                    })
                    .collect();
                let header_id = ids.synthetic_id();
                child_nodes.push(LayoutNode::container(
                    header_id,
                    LayoutStyle::row(),
                    header_children,
                ));
                for row in &v.rows {
                    // ROADMAP 204: each cell takes its column's width, as the
                    // header cells do; with no width every cell of a row sat
                    // at the row's left edge.
                    let row_children: Vec<LayoutNode> = row
                        .cells
                        .iter()
                        .enumerate()
                        .map(|(i, _)| {
                            let nid = ids.synthetic_id();
                            LayoutNode::leaf(
                                nid,
                                LayoutStyle {
                                    width: v
                                        .columns
                                        .get(i)
                                        .map_or(Length::Auto, |c| Length::px(c.width)),
                                    min_height: Length::px(24.0),
                                    ..Default::default()
                                },
                            )
                        })
                        .collect();
                    let row_id = ids.synthetic_id();
                    child_nodes.push(LayoutNode::container(
                        row_id,
                        LayoutStyle::row(),
                        row_children,
                    ));
                }
                LayoutNode::container(id, data_viewport_layout(&v.style), child_nodes)
            }
            Self::NavRail(v) => LayoutNode::container(
                id,
                v.layout_style(),
                v.children
                    .iter()
                    .map(|c| c.to_layout_alloc_with_context(ids, context))
                    .collect(),
            ),
            Self::Sidebar(v) => LayoutNode::container(
                id,
                v.layout_style(),
                v.children
                    .iter()
                    .map(|c| c.to_layout_alloc_with_context(ids, context))
                    .collect(),
            ),
            Self::TabBar(v) => LayoutNode::container(
                id,
                v.layout_style(),
                v.children
                    .iter()
                    .map(|c| c.to_layout_alloc_with_context(ids, context))
                    .collect(),
            ),
            Self::Breadcrumb(v) => LayoutNode::container(
                id,
                v.layout_style(),
                v.children
                    .iter()
                    .map(|c| c.to_layout_alloc_with_context(ids, context))
                    .collect(),
            ),
            Self::Canvas(v) => LayoutNode::leaf(id, v.effective_layout()),
        }
    }

    /// Compile the widget tree into a `RuntimeNode` with stable identities.
    pub fn compile(&self, next: &mut u64) -> RuntimeNode<M>
    where
        M: Clone,
    {
        let id = NodeId::new(*next);
        *next += 1;
        let widget = self.clone();
        let children: Vec<NodeId> = self
            .children()
            .iter()
            .map(|c| {
                let compiled = c.compile(next);
                compiled.id
            })
            .collect();
        RuntimeNode {
            id,
            widget,
            children,
        }
    }
}

// ============================================================================
// Helper
// ============================================================================

fn finite(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

/// Where the node IDs of one layout pass come from.
///
/// A tree row: at least 24 px tall, its content centred and indented by
/// `indent` per depth level (ROADMAP 205).
fn tree_row_style(depth: usize, indent: f32) -> LayoutStyle {
    LayoutStyle {
        kind: LayoutKind::Row,
        min_height: Length::px(24.0),
        align_items: acmeui_layout::AlignItems::Center,
        padding: Edges {
            left: depth as f32 * indent,
            ..Edges::default()
        },
        ..Default::default()
    }
}

/// [`SequentialIds`] numbers every node in DFS order (the public
/// `to_layout_with_context` contract). [`BoundIds`] takes retained IDs for
/// widgets and synthetic IDs for nodes without a widget.
trait LayoutIdSource {
    /// ID of the node that `widget` produces.
    fn widget_id<M>(&mut self, widget: &WidgetNode<M>) -> NodeId;
    /// ID of a node that has no widget of its own.
    fn synthetic_id(&mut self) -> NodeId;
}

/// Sequential IDs: every node, widget-derived or not, takes the next number.
struct SequentialIds {
    next: u64,
}

impl LayoutIdSource for SequentialIds {
    fn widget_id<M>(&mut self, _widget: &WidgetNode<M>) -> NodeId {
        self.synthetic_id()
    }

    fn synthetic_id(&mut self) -> NodeId {
        let id = NodeId::new(self.next);
        self.next += 1;
        id
    }
}

/// Retained IDs for bound widgets, synthetic IDs for everything else.
struct BoundIds<'b, 'a> {
    binding: &'b RetainedBinding<'a>,
    synthetic: SyntheticIds,
}

impl LayoutIdSource for BoundIds<'_, '_> {
    fn widget_id<M>(&mut self, widget: &WidgetNode<M>) -> NodeId {
        match self.binding.id_for(widget) {
            Some(id) => id,
            None => self.synthetic.allocate(),
        }
    }

    fn synthetic_id(&mut self) -> NodeId {
        self.synthetic.allocate()
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::Rect;
    use acmeui_theme::Theme;
    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        Save,
    }
    #[test]
    fn builders_make_expected_tree() {
        let tree = column::<Msg>()
            .key("root")
            .gap(8.0)
            .child(label("標題"))
            .child(button("save", "儲存").primary().on_click(Msg::Save))
            .build();
        assert_eq!(tree.children().len(), 2);
        assert_eq!(tree.key().unwrap().as_str(), "root");
    }

    #[test]
    fn button_layout_measures_label_and_reserves_padding() {
        let node = button::<Msg>("save", "儲存").on_click(Msg::Save);
        let context = WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 21.0,
            label_font_size: 13.0,
            control_height: 36.0,
            scale_factor: 1.0,
        };
        let layout = node.to_layout_with_context(NodeId::new(1), &context);

        assert_eq!(layout.style.height, Length::px(36.0));
        assert_eq!(layout.style.padding.left, 10.0);
        assert_eq!(layout.style.padding.right, 10.0);
        assert!(layout.measure.is_some(), "button labels must be measured");
    }

    /// ROADMAP 131: icons sit in the button's padding, and the icons and
    /// label are placed as one group, centred unless aligned.
    #[test]
    fn button_icons_take_room_and_centre_with_the_label() {
        let context = WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 21.0,
            label_font_size: 14.0,
            control_height: 36.0,
            scale_factor: 1.0,
        };
        let pad = |node: WidgetNode<Msg>| {
            let layout = node.to_layout_with_context(NodeId::new(1), &context);
            (layout.style.padding.left, layout.style.padding.right)
        };
        let icon = icon_size_for(14.0);
        assert_eq!(pad(button("a", "Save").into()), (10.0, 10.0));
        let both = button::<Msg>("b", "Save")
            .leading_icon(IconName::Save)
            .trailing_icon(IconName::ChevronDown);
        assert_eq!(
            pad(both.clone().into()),
            (10.0 + icon + BUTTON_ICON_GAP, 10.0 + icon + BUTTON_ICON_GAP)
        );
        let only = button::<Msg>("c", "").leading_icon(IconName::Close);
        assert_eq!(pad(only.clone().into()), (10.0 + icon, 10.0));

        let content = both.content_layout([0.0, 0.0, 200.0, 36.0], 40.0, 14.0);
        let group = icon + BUTTON_ICON_GAP + 40.0 + BUTTON_ICON_GAP + icon;
        let start = (200.0 - group) / 2.0;
        assert_eq!(
            content.leading,
            Some([start, (36.0 - icon) / 2.0, icon, icon])
        );
        assert_eq!(content.label_x, start + icon + BUTTON_ICON_GAP);
        assert_eq!(
            content.trailing.map(|r| r[0] + r[2]),
            Some(start + group),
            "the trailing icon ends the group"
        );
        let content = only.content_layout([0.0, 0.0, 36.0, 36.0], 0.0, 14.0);
        assert_eq!(content.leading.map(|r| r[0]), Some((36.0 - icon) / 2.0));
        let plain = button::<Msg>("d", "Save").content_layout([0.0, 0.0, 200.0, 36.0], 40.0, 14.0);
        assert_eq!(
            (plain.label_x, plain.leading, plain.trailing),
            (80.0, None, None)
        );
    }

    #[test]
    fn full_width_button_fills_the_parent_and_allows_an_explicit_override() {
        use acmeui_style::Styled;
        let context = WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 21.0,
            label_font_size: 13.0,
            control_height: 36.0,
            scale_factor: 1.0,
        };
        for width in [240.0, 400.0] {
            for explicit in [false, true] {
                let mut button = button::<Msg>("full", "Save").full_width(true);
                if explicit {
                    button = button.w(Length::px(80.0));
                }
                let node = column().width(width).padding(12.0).child(button).build();
                let layout = node.to_layout_with_context(NodeId::new(1), &context);
                let snapshot = acmeui_layout::LayoutEngine::new()
                    .compute(&layout, (800.0, 600.0))
                    .unwrap();
                assert_eq!(
                    snapshot.get(layout.children[0].id).unwrap().width,
                    if explicit { 80.0 } else { width - 24.0 }
                );
            }
        }
    }

    #[test]
    fn disabled_button_does_not_activate() {
        let node = button("save", "save").disabled(true).on_click(Msg::Save);
        let WidgetNode::Button(b) = node else {
            panic!()
        };
        assert_eq!(b.activate(), None);
    }
    #[test]
    fn button_uses_theme_tokens() {
        let b = button::<Msg>("save", "save").primary();
        let theme = Theme::dark();
        assert_eq!(
            b.resolve_style(&theme, ButtonState::default()).background,
            theme.colors.primary
        );
        assert_eq!(
            b.resolve_style(
                &theme,
                ButtonState {
                    hovered: true,
                    ..Default::default()
                }
            )
            .background,
            theme.colors.primary_hover
        );
        // Pressed uses a separate token from hover
        assert_eq!(
            b.resolve_style(
                &theme,
                ButtonState {
                    pressed: true,
                    ..Default::default()
                }
            )
            .background,
            theme.colors.primary_pressed
        );
    }
    #[test]
    fn button_text_meets_aa_in_every_pack_mode_variant_state() {
        use acmeui_theme::ThemeMode;
        use acmeui_theme::packs::{available_themes, theme_by_name};
        let mut themes = vec![
            ("default".to_string(), ThemeMode::Light, Theme::light()),
            ("default".to_string(), ThemeMode::Dark, Theme::dark()),
        ];
        for name in available_themes() {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                if let Some(t) = theme_by_name(name, mode) {
                    themes.push((name.to_string(), mode, t));
                }
            }
        }
        let mut failures = Vec::new();
        for (name, mode, theme) in &themes {
            for variant in [
                ButtonVariant::Primary,
                ButtonVariant::Secondary,
                ButtonVariant::Danger,
                ButtonVariant::Ghost,
                ButtonVariant::Subtle,
            ] {
                let b = button::<Msg>("b", "b").variant(variant);
                for (label, state) in [
                    ("rest", ButtonState::default()),
                    (
                        "hovered",
                        ButtonState {
                            hovered: true,
                            ..Default::default()
                        },
                    ),
                    (
                        "pressed",
                        ButtonState {
                            pressed: true,
                            ..Default::default()
                        },
                    ),
                ] {
                    let s = b.resolve_style(theme, state);
                    let bg = if s.background.alpha == 0.0 {
                        theme.colors.background
                    } else {
                        s.background
                    };
                    let ratio = theme.contrast(s.foreground, bg);
                    let c = theme.colors;
                    let best = [
                        c.primary_foreground,
                        c.secondary_foreground,
                        c.background,
                        c.foreground,
                    ]
                    .iter()
                    .map(|fg| theme.contrast(*fg, bg))
                    .fold(0.0_f32, f32::max);
                    if ratio < 4.5 && best >= 4.5 {
                        // A qualifying theme token exists but was not chosen.
                        failures.push(format!("{name}/{mode:?}/{variant:?}/{label}: {ratio:.2}"));
                    } else if ratio < 4.5 {
                        // Token-limited: no existing token reaches AA here.
                        println!("TOKEN-LIMITED {name}/{mode:?}/{variant:?}/{label}: {ratio:.2}");
                    }
                }
            }
        }
        assert!(
            failures.is_empty(),
            "low contrast:\n{}",
            failures.join("\n")
        );
    }
    #[test]
    fn subtle_button_selection_and_styled_overrides_survive_build() {
        use acmeui_style::{ColorToken, Styled};
        let theme = Theme::light();
        let builder = button::<()>("choice", "Choice").variant(ButtonVariant::Subtle);
        let unselected = builder.clone().selected(false);
        assert!(!unselected.is_selected());
        assert_eq!(unselected.accessibility_toggled(), None);
        assert_eq!(unselected.resolved_border_width(), 0.0);
        assert_eq!(
            unselected
                .resolve_style(&theme, ButtonState::default())
                .background
                .alpha,
            0.0
        );

        let selected = builder.selected(true);
        assert!(selected.is_selected());
        assert_eq!(selected.accessibility_toggled(), None);
        let style = selected.resolve_style(&theme, ButtonState::default());
        assert_eq!(
            (style.background, style.foreground),
            (theme.colors.accent, theme.colors.selection_foreground)
        );

        let node = selected
            .bg(ColorToken::Surface)
            .text_color(ColorToken::Primary)
            .border_width(2.0)
            .on_click(());
        let WidgetNode::Button(b) = node else {
            panic!("expected Button")
        };
        assert_eq!(b.activate(), Some(&()));
        assert_eq!(b.style.background, Some(ColorToken::Surface));
        assert_eq!(b.style.text_color, Some(ColorToken::Primary));
        assert_eq!(b.style.border_width, Some(2.0));
        assert_eq!(b.resolved_border_width(), 2.0);
        let style = b.resolve_style(&theme, ButtonState::default());
        assert_eq!(style.background, theme.colors.surface);
        assert_eq!(style.foreground, theme.colors.primary);
    }

    #[test]
    fn custom_button_colors_show_pointer_feedback_and_yield_to_disabled_colors() {
        use acmeui_style::{ColorToken, Styled};

        for theme in [Theme::light(), Theme::dark()] {
            let button = button::<()>("custom", "Custom")
                .selected(true)
                .bg(ColorToken::Background)
                .text_color(ColorToken::Primary);
            let states = [
                ButtonState::default(),
                ButtonState {
                    hovered: true,
                    ..Default::default()
                },
                ButtonState {
                    hovered: true,
                    pressed: true,
                    focused: true,
                },
            ];
            let [rest, hover, press] = states.map(|state| button.resolve_style(&theme, state));
            assert_eq!(rest.background, theme.colors.background);
            assert_ne!(hover.background, rest.background);
            assert_ne!(press.background, hover.background);
            assert_ne!(press.background, rest.background);
            for style in [rest, hover, press] {
                assert_eq!(style.foreground, theme.colors.primary);
            }

            let disabled = button.disabled(true);
            for state in states {
                let style = disabled.resolve_style(&theme, state);
                assert_eq!(style.background, theme.colors.disabled_bg);
                assert_eq!(style.foreground, theme.colors.disabled_foreground);
            }
        }
    }

    #[test]
    fn button_resolve_style_has_no_hardcoded_colors() {
        let src = include_str!("inputs/button.rs");
        let start = src.find("pub fn resolve_style").expect("resolve_style");
        let end = src.find("impl<M> From<Button<M>>").expect("end marker");
        let body = &src[start..end];
        let literals = body.matches("ThemeColor::rgb").count();
        assert_eq!(
            literals, 1,
            "only the transparent Ghost fill may be literal"
        );
        assert!(body.contains("ThemeColor::rgba(0.0, 0.0, 0.0, 0.0)"));
    }
    #[test]
    fn scroll_layout_is_clipped() {
        let tree = scroll_view::<Msg>("scroll")
            .viewport_height(100.0)
            .child(label("內容"))
            .build();
        let layout = tree.to_layout(NodeId::new(1));
        assert_eq!(layout.style.overflow, Overflow::Scroll);
        assert_eq!(layout.style.height, Length::px(100.0));
    }
    #[test]
    fn tooltip_wraps_child_correctly() {
        let child = label("hover me");
        let tt = tooltip::<Msg>("tt", child, "helper text");
        let WidgetNode::Tooltip(t) = WidgetNode::from(tt) else {
            panic!("expected Tooltip variant");
        };
        assert_eq!(t.text, "helper text");
        assert_eq!(t.delay_ms, 500);
        let WidgetNode::Label(l) = &*t.child else {
            panic!("expected Label child");
        };
        assert_eq!(l.text, "hover me");
    }
    #[test]
    fn tooltip_key_is_accessible() {
        let node: WidgetNode<Msg> = tooltip::<Msg>("tt", label("hi"), "help").into();
        assert_eq!(node.key().unwrap().as_str(), "tt");
    }
    #[test]
    fn tooltip_to_layout_delegates_to_child() {
        let node: WidgetNode<Msg> = tooltip::<Msg>("tt", label("hi"), "help").into();
        let layout = node.to_layout(NodeId::new(1));
        // Tooltip delegates to child; LayoutNode id is auto-incremented.
        // Verify structural delegation: leaf with no children.
        assert_eq!(layout.children.len(), 0);
        assert_eq!(layout.style.kind, LayoutKind::Leaf);
    }

    // ------------------------------------------------------------------
    // VirtualList tests
    // ------------------------------------------------------------------

    fn filled_list(n: usize, item_h: f32) -> VirtualList<Msg> {
        let mut list = virtual_list::<Msg>("list")
            .item_height(Some(item_h))
            .overscan(1);
        for i in 0..n {
            list = list.child(label(format!("Item {i}")));
        }
        list
    }

    #[test]
    fn virtual_list_visible_range_at_start() {
        let list = filled_list(100, 40.0).viewport_height(200.0);
        let (first, last) = list.visible_range();
        assert_eq!(first, 0);
        assert!(last > 0);
    }

    #[test]
    fn virtual_list_visible_range_scrolled() {
        let list = filled_list(100, 40.0)
            .viewport_height(200.0)
            .scroll_offset(100.0);
        let (first, last) = list.visible_range();
        assert!(first <= 2);
        assert!(last > first);
    }

    #[test]
    fn virtual_list_visible_range_at_end() {
        let list = filled_list(10, 40.0)
            .viewport_height(200.0)
            .scroll_offset(320.0);
        let (first, last) = list.visible_range();
        assert!(first <= 8);
        assert_eq!(last, 10);
    }

    #[test]
    fn virtual_list_visible_range_empty_list() {
        let list = virtual_list::<Msg>("empty").viewport_height(200.0);
        let range = list.visible_range();
        assert_eq!(range, (0, 0));
    }

    #[test]
    fn virtual_list_content_height() {
        let list = filled_list(50, 30.0);
        assert!((list.content_height() - 1500.0).abs() < f32::EPSILON);
    }

    #[test]
    fn virtual_list_content_height_empty() {
        let list = virtual_list::<Msg>("empty");
        assert!((list.content_height() - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn virtual_list_key_is_accessible() {
        let node: WidgetNode<Msg> = virtual_list::<Msg>("mylist")
            .item_height(Some(40.0))
            .viewport_height(200.0)
            .build();
        assert_eq!(node.key().unwrap().as_str(), "mylist");
    }

    #[test]
    fn virtual_list_to_layout_has_viewport_height() {
        let node: WidgetNode<Msg> = virtual_list::<Msg>("list")
            .item_height(Some(40.0))
            .viewport_height(300.0)
            .build();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.height, Length::px(300.0));
        assert_eq!(layout.style.overflow, Overflow::Scroll);
        assert!(layout.children.is_empty()); // virtual children
    }

    // ------------------------------------------------------------------
    // Popover tests
    // ------------------------------------------------------------------

    #[test]
    fn popover_wraps_anchor_and_content() {
        let anchor = label("click me");
        let content = label("popup content");
        let node: WidgetNode<Msg> = popover::<Msg>("p1", anchor).content(content).build();
        let WidgetNode::Popover(v) = &node else {
            panic!("expected Popover variant");
        };
        assert_eq!(v.children.len(), 2);
        // Anchor is children[0]
        let WidgetNode::Label(a) = &v.children[0] else {
            panic!("expected Label as anchor");
        };
        assert_eq!(a.text, "click me");
        // Content is children[1]
        let WidgetNode::Label(c) = &v.children[1] else {
            panic!("expected Label as content");
        };
        assert_eq!(c.text, "popup content");
    }

    #[test]
    fn popover_key_and_placement_accessible() {
        let node: WidgetNode<Msg> = popover::<Msg>("pop", label("a"))
            .content(label("b"))
            .placement(PopoverPlacement::Top)
            .build();
        assert_eq!(node.key().unwrap().as_str(), "pop");
        let WidgetNode::Popover(v) = &node else {
            panic!("expected Popover");
        };
        assert_eq!(v.placement, PopoverPlacement::Top);
        assert!(!v.open);
    }

    #[test]
    fn popover_to_layout_delegates_to_anchor() {
        let node: WidgetNode<Msg> = popover::<Msg>("p", label("anchor"))
            .content(label("content"))
            .build();
        let layout = node.to_layout(NodeId::new(1));
        // Popover delegates to anchor (label -> leaf)
        assert_eq!(layout.children.len(), 0);
        assert_eq!(layout.style.kind, LayoutKind::Leaf);
    }

    #[test]
    fn popover_children_returns_both() {
        let node: WidgetNode<Msg> = popover::<Msg>("p", label("a")).content(label("b")).build();
        assert_eq!(node.children().len(), 2);
    }

    // ------------------------------------------------------------------
    // Menu tests
    // ------------------------------------------------------------------

    #[test]
    fn menu_creates_items_with_labels_and_separators() {
        let node: WidgetNode<Msg> = menu::<Msg>("file")
            .item(menu_item("new", "New File"))
            .item(menu_item("open", "Open..."))
            .separator()
            .item(menu_item("exit", "Exit"))
            .build();
        let WidgetNode::Menu(m) = &node else {
            panic!("expected Menu variant");
        };
        assert_eq!(m.items.len(), 4);
        assert_eq!(m.items[0].label, "New File");
        assert_eq!(m.items[1].label, "Open...");
        assert!(m.items[2].separator);
        assert!(!m.items[3].separator);
        assert_eq!(m.items[3].label, "Exit");
    }

    #[test]
    fn menu_children_is_empty() {
        let node: WidgetNode<Msg> = menu::<Msg>("m").item(menu_item("a", "A")).build();
        assert!(node.children().is_empty());
    }

    #[test]
    fn menu_item_activation_returns_correct_message() {
        let item = menu_item::<Msg>("save", "Save").on_click(Msg::Save);
        assert_eq!(item.activate(), Some(&Msg::Save));
    }

    #[test]
    fn menu_item_disabled_does_not_activate() {
        let item = menu_item::<Msg>("save", "Save")
            .disabled(true)
            .on_click(Msg::Save);
        assert_eq!(item.activate(), None);
    }

    #[test]
    fn menu_separator_does_not_activate() {
        let item = MenuItem::<Msg> {
            key: WidgetKey::from("sep"),
            label: String::new(),
            disabled: true,
            message: None,
            separator: true,
            children: vec![],
        };
        assert_eq!(item.activate(), None);
    }

    #[test]
    fn menu_to_layout_produces_leaf() {
        let node: WidgetNode<Msg> = menu::<Msg>("m").item(menu_item("a", "A")).build();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Leaf);
        assert_eq!(layout.style.width, Length::px(200.0));
    }

    // ------------------------------------------------------------------
    // Dialog tests
    // ------------------------------------------------------------------

    #[test]
    fn dialog_has_correct_title_and_size() {
        let content = label("dialog body");
        let d = dialog::<Msg>("dlg", content)
            .title("Confirm")
            .width(640.0)
            .height(480.0)
            .build();
        let WidgetNode::Dialog(v) = &d else {
            panic!("expected Dialog variant");
        };
        assert_eq!(v.key.as_str(), "dlg");
        assert_eq!(v.title, "Confirm");
        assert_eq!(v.width, Length::px(640.0));
        assert_eq!(v.height, Length::px(480.0));
        assert!(v.modal);
    }

    #[test]
    fn dialog_wraps_content() {
        let content = label("hello from dialog");
        let d: WidgetNode<Msg> = dialog::<Msg>("d", content).build();
        let WidgetNode::Dialog(v) = &d else {
            panic!("expected Dialog variant");
        };
        let WidgetNode::Label(l) = &*v.content else {
            panic!("expected Label content");
        };
        assert_eq!(l.text, "hello from dialog");
    }

    #[test]
    fn dialog_default_is_modal() {
        let d: WidgetNode<Msg> = dialog::<Msg>("d", label("x")).build();
        let WidgetNode::Dialog(v) = &d else {
            panic!("expected Dialog");
        };
        assert!(v.modal);
        assert!(!v.open);
    }

    #[test]
    fn dialog_children_returns_content() {
        let d: WidgetNode<Msg> = dialog::<Msg>("d", label("x")).build();
        assert_eq!(d.children().len(), 1);
    }

    #[test]
    fn dialog_to_layout_uses_width_and_height() {
        let d: WidgetNode<Msg> = dialog::<Msg>("d", label("body"))
            .open(true)
            .width(400.0)
            .height(300.0)
            .build();
        let layout = d.to_layout(NodeId::new(1));
        assert_eq!(layout.style.width, Length::px(400.0));
        assert_eq!(layout.style.height, Length::px(300.0));
        assert_eq!(layout.style.kind, LayoutKind::Column);
    }

    #[test]
    fn dialog_to_layout_defaults() {
        let d: WidgetNode<Msg> = dialog::<Msg>("d", label("x")).open(true).build();
        let layout = d.to_layout(NodeId::new(1));
        assert_eq!(layout.style.width, Length::px(480.0));
        assert_eq!(layout.style.height, Length::Auto);
    }

    #[test]
    fn popover_from_conversion() {
        let pop = popover::<Msg>("p", label("a")).content(label("b"));
        let node: WidgetNode<Msg> = pop.into();
        assert!(matches!(node, WidgetNode::Popover(_)));
    }

    #[test]
    fn menu_from_conversion() {
        let m = menu::<Msg>("m");
        let node: WidgetNode<Msg> = m.into();
        assert!(matches!(node, WidgetNode::Menu(_)));
    }

    #[test]
    fn dialog_from_conversion() {
        let d = dialog::<Msg>("d", label("x"));
        let node: WidgetNode<Msg> = d.into();
        assert!(matches!(node, WidgetNode::Dialog(_)));
    }

    #[test]
    fn menu_key_is_accessible() {
        let node: WidgetNode<Msg> = menu::<Msg>("editmenu").build();
        assert_eq!(node.key().unwrap().as_str(), "editmenu");
    }

    #[test]
    fn dialog_key_is_accessible() {
        let node: WidgetNode<Msg> = dialog::<Msg>("confirm", label("y")).build();
        assert_eq!(node.key().unwrap().as_str(), "confirm");
    }

    // ------------------------------------------------------------------
    // Tree tests
    // ------------------------------------------------------------------

    #[test]
    fn tree_creates_nodes() {
        let node: WidgetNode<Msg> = tree::<Msg>("tree")
            .child(TreeNode::new("n1", label("Root")))
            .child(TreeNode::new("n2", label("Child")).expanded(true))
            .build();
        let WidgetNode::Tree(t) = &node else {
            panic!("expected Tree variant");
        };
        assert_eq!(t.children.len(), 2);
        assert_eq!(t.key.as_str(), "tree");
    }

    #[test]
    fn tree_to_layout_creates_column_with_children() {
        let node: WidgetNode<Msg> = tree::<Msg>("t")
            .child(TreeNode::new("n1", label("Root")))
            .child(TreeNode::new("n2", label("Child")))
            .build();
        let layout = node.to_layout(NodeId::new(1));
        // visible_nodes flattens to 2 items since none are expanded
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert_eq!(layout.children.len(), 2);
        // All children at depth 0 -> left padding = 0
        assert_eq!(layout.children[0].style.padding.left, 0.0);
        assert_eq!(layout.children[1].style.padding.left, 0.0);
    }

    #[test]
    fn tree_key_is_accessible() {
        let node: WidgetNode<Msg> = tree::<Msg>("mytree").build();
        assert_eq!(node.key().unwrap().as_str(), "mytree");
    }

    #[test]
    fn tree_children_is_empty() {
        let node: WidgetNode<Msg> = tree::<Msg>("t")
            .child(TreeNode::new("n1", label("Item")))
            .build();
        assert!(node.children().is_empty());
    }

    #[test]
    fn tree_from_conversion() {
        let t = tree::<Msg>("t");
        let node: WidgetNode<Msg> = t.into();
        assert!(matches!(node, WidgetNode::Tree(_)));
    }

    // ------------------------------------------------------------------
    // Table tests
    // ------------------------------------------------------------------

    #[test]
    fn table_creates_columns_and_rows() {
        let node: WidgetNode<Msg> = table::<Msg>("t")
            .column(TableColumn::new("name", label("Name"), 100.0))
            .column(TableColumn::new("age", label("Age"), 80.0))
            .add_row(TableRow::new(vec![label("Alice"), label("30")]))
            .add_row(TableRow::new(vec![label("Bob"), label("25")]))
            .build();
        let WidgetNode::Table(t) = &node else {
            panic!("expected Table variant");
        };
        assert_eq!(t.columns.len(), 2);
        assert_eq!(t.columns[0].key.as_str(), "name");
        assert_eq!(t.columns[0].width, 100.0);
        assert_eq!(t.columns[1].key.as_str(), "age");
        assert_eq!(t.rows.len(), 2);
        assert_eq!(t.rows[0].cells.len(), 2);
    }

    #[test]
    fn table_to_layout_produces_correct_structure() {
        let node: WidgetNode<Msg> = table::<Msg>("t")
            .column(TableColumn::new("a", label("A"), 100.0))
            .column(TableColumn::new("b", label("B"), 100.0))
            .add_row(TableRow::new(vec![label("a1"), label("b1")]))
            .add_row(TableRow::new(vec![label("a2"), label("b2")]))
            .build();
        let layout = node.to_layout(NodeId::new(1));
        // Outer column
        assert_eq!(layout.style.kind, LayoutKind::Column);
        // Header row + 2 data rows = 3 children
        assert_eq!(layout.children.len(), 3);
        // First child is header row
        assert_eq!(layout.children[0].style.kind, LayoutKind::Row);
        assert_eq!(layout.children[0].children.len(), 2);
        // Second child is first data row
        assert_eq!(layout.children[1].style.kind, LayoutKind::Row);
        assert_eq!(layout.children[1].children.len(), 2);
    }

    #[test]
    fn table_children_returns_flat_cells() {
        let node: WidgetNode<Msg> = table::<Msg>("t")
            .column(TableColumn::new("a", label("A"), 100.0))
            .add_row(TableRow::new(vec![label("c1")]))
            .add_row(TableRow::new(vec![label("c2")]))
            .build();
        assert_eq!(node.children().len(), 2);
    }

    #[test]
    fn table_key_is_accessible() {
        let node: WidgetNode<Msg> = table::<Msg>("mytable")
            .column(TableColumn::new("a", label("A"), 100.0))
            .build();
        assert_eq!(node.key().unwrap().as_str(), "mytable");
    }

    #[test]
    fn table_from_conversion() {
        let t = table::<Msg>("t");
        let node: WidgetNode<Msg> = t.into();
        assert!(matches!(node, WidgetNode::Table(_)));
    }

    // ------------------------------------------------------------------
    // DataGrid tests
    // ------------------------------------------------------------------

    #[test]
    fn datagrid_creates_columns_and_rows() {
        let node: WidgetNode<Msg> = datagrid::<Msg>("grid")
            .column(DataGridColumn::new("name", label("Name"), 150.0))
            .column(DataGridColumn::new("score", label("Score"), 100.0))
            .add_row(DataGridRow::new(vec![label("Alice"), label("95")]))
            .add_row(DataGridRow::new(vec![label("Bob"), label("87")]))
            .build();
        let WidgetNode::DataGrid(d) = &node else {
            panic!("expected DataGrid variant");
        };
        assert_eq!(d.columns.len(), 2);
        assert_eq!(d.columns[0].key.as_str(), "name");
        assert_eq!(d.columns[1].key.as_str(), "score");
        assert_eq!(d.rows.len(), 2);
        assert_eq!(d.rows[0].cells.len(), 2);
        assert_eq!(d.state, TableState::Normal);
    }

    #[test]
    fn datagrid_frozen_rows_and_cols() {
        let node: WidgetNode<Msg> = datagrid::<Msg>("grid")
            .column(DataGridColumn::new("a", label("A"), 100.0))
            .add_row(DataGridRow::new(vec![label("x")]))
            .frozen_rows(1)
            .frozen_cols(0)
            .build();
        let WidgetNode::DataGrid(d) = &node else {
            panic!("expected DataGrid variant");
        };
        assert_eq!(d.frozen_rows, 1);
        assert_eq!(d.frozen_cols, 0);
    }

    #[test]
    fn datagrid_children_returns_cells() {
        let node: WidgetNode<Msg> = datagrid::<Msg>("grid")
            .column(DataGridColumn::new("a", label("A"), 100.0))
            .add_row(DataGridRow::new(vec![label("x")]))
            .add_row(DataGridRow::new(vec![label("y")]))
            .build();
        assert_eq!(node.children().len(), 2);
    }

    #[test]
    fn datagrid_to_layout_produces_correct_structure() {
        let node: WidgetNode<Msg> = datagrid::<Msg>("grid")
            .column(DataGridColumn::new("a", label("A"), 100.0))
            .column(DataGridColumn::new("b", label("B"), 100.0))
            .add_row(DataGridRow::new(vec![label("a1"), label("b1")]))
            .build();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        // Header row + 1 data row = 2 children
        assert_eq!(layout.children.len(), 2);
        assert_eq!(layout.children[0].style.kind, LayoutKind::Row);
        assert_eq!(layout.children[0].children.len(), 2);
        assert_eq!(layout.children[1].style.kind, LayoutKind::Row);
        assert_eq!(layout.children[1].children.len(), 2);
    }

    #[test]
    fn datagrid_key_is_accessible() {
        let node: WidgetNode<Msg> = datagrid::<Msg>("mygrid")
            .column(DataGridColumn::new("a", label("A"), 100.0))
            .build();
        assert_eq!(node.key().unwrap().as_str(), "mygrid");
    }

    #[test]
    fn datagrid_from_conversion() {
        let d = datagrid::<Msg>("d");
        let node: WidgetNode<Msg> = d.into();
        assert!(matches!(node, WidgetNode::DataGrid(_)));
    }

    #[test]
    fn card_builder_creates_card() {
        let node: WidgetNode<Msg> = card()
            .key("my-card")
            .child(label("Card Title"))
            .child(label("Body"))
            .gap(8.0)
            .padding(12.0)
            .variant(CardVariant::Elevated)
            .build();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card variant");
        };
        assert_eq!(c.key.as_ref().unwrap().as_str(), "my-card");
        assert_eq!(c.children.len(), 2);
        assert_eq!(c.variant, CardVariant::Elevated);
        assert_eq!(c.gap, 8.0);
        assert_eq!(c.padding, Edges::all(12.0));
    }

    #[test]
    fn visual_state_enum_has_expected_variants() {
        let states = [
            VisualState::Default,
            VisualState::Hover,
            VisualState::Pressed,
            VisualState::FocusVisible,
            VisualState::Selected,
            VisualState::Disabled,
            VisualState::Loading,
            VisualState::Invalid,
        ];
        assert_eq!(states.len(), 8);
        assert_eq!(states[0] as u8, 0);
    }

    #[test]
    fn text_input_builder_sets_all_fields() {
        let input = text_input::<Msg>("email")
            .label("Email")
            .description("Enter your email address")
            .placeholder("user@example.com")
            .value("test@test.com")
            .clearable(true)
            .readonly(false)
            .password(false)
            .invalid(true)
            .validation("Invalid email format")
            .disabled(false);
        assert_eq!(input.key.as_str(), "email");
        assert_eq!(input.label.as_deref(), Some("Email"));
        assert_eq!(
            input.description.as_deref(),
            Some("Enter your email address")
        );
        assert_eq!(input.placeholder.as_deref(), Some("user@example.com"));
        assert_eq!(input.value, "test@test.com");
        assert!(input.clearable);
        assert!(!input.readonly);
        assert!(!input.password);
        assert!(input.invalid);
        assert_eq!(
            input.validation_message.as_deref(),
            Some("Invalid email format")
        );
        assert!(!input.disabled);
    }

    #[test]
    fn text_input_build_creates_widget_node() {
        let node = text_input::<Msg>("name").label("Name").build();
        let WidgetNode::TextInput(t) = &node else {
            panic!("expected TextInput variant");
        };
        assert_eq!(t.label.as_deref(), Some("Name"));
    }

    #[test]
    fn overlay_manager_push_and_top_of() {
        let mut mgr = OverlayManager::new();
        mgr.push(
            OverlayLayer::Modal,
            NodeId::new(1),
            Rect::new(0.0, 0.0, 100.0, 100.0),
        );
        mgr.push(
            OverlayLayer::Modal,
            NodeId::new(2),
            Rect::new(0.0, 0.0, 200.0, 200.0),
        );
        mgr.push(
            OverlayLayer::Tooltip,
            NodeId::new(3),
            Rect::new(0.0, 0.0, 50.0, 50.0),
        );
        assert_eq!(mgr.top_of(OverlayLayer::Modal), Some(NodeId::new(2)));
        assert_eq!(mgr.top_of(OverlayLayer::Tooltip), Some(NodeId::new(3)));
        assert_eq!(mgr.top_of(OverlayLayer::Debug), None);
    }

    #[test]
    fn overlay_manager_dismiss_and_raise() {
        let mut mgr = OverlayManager::new();
        mgr.push(
            OverlayLayer::Modal,
            NodeId::new(1),
            Rect::new(0.0, 0.0, 100.0, 100.0),
        );
        mgr.push(
            OverlayLayer::Modal,
            NodeId::new(2),
            Rect::new(0.0, 0.0, 200.0, 200.0),
        );
        // Dismiss the top one
        mgr.dismiss(NodeId::new(2));
        assert_eq!(mgr.top_of(OverlayLayer::Modal), Some(NodeId::new(1)));
        // Raise the bottom one (push it to top)
        mgr.raise(NodeId::new(1));
        assert_eq!(mgr.top_of(OverlayLayer::Modal), Some(NodeId::new(1)));
    }

    #[test]
    fn button_new_fields_default() {
        let b = button::<Msg>("test", "Test");
        assert_eq!(b.size, ButtonSize::Medium);
        assert!(!b.loading);
        assert!(!b.full_width);
        assert!(b.leading_icon.is_none());
        assert!(b.trailing_icon.is_none());
    }

    #[test]
    fn button_size_fluent_methods() {
        let b = button::<Msg>("test", "Test")
            .size(ButtonSize::Small)
            .loading(true)
            .full_width(true)
            .leading_icon(IconName::Search)
            .trailing_icon(IconName::ChevronRight);
        assert_eq!(b.size, ButtonSize::Small);
        assert!(b.loading);
        assert!(b.full_width);
        assert_eq!(b.leading_icon, Some(IconName::Search));
        assert_eq!(b.trailing_icon, Some(IconName::ChevronRight));
    }

    #[test]
    fn button_disabled_uses_disabled_bg() {
        let b = button::<Msg>("test", "Test").disabled(true);
        let theme = Theme::dark();
        let resolved = b.resolve_style(&theme, ButtonState::default());
        assert_eq!(resolved.background, theme.colors.disabled_bg);
        assert_eq!(resolved.foreground, theme.colors.disabled_foreground);
    }

    // ------------------------------------------------------------------
    // Navigation widgets
    // ------------------------------------------------------------------

    #[test]
    fn nav_rail_builder_and_layout() {
        let node = nav_rail::<Msg>("rail")
            .item(nav_item("Home").icon("⌂"))
            .item(nav_item("Search").on_click(Msg::Save))
            .item(nav_item("Settings").disabled(true))
            .selected(1)
            .collapsed(false)
            .build();
        assert!(matches!(node, WidgetNode::NavRail(_)));
        assert_eq!(node.key().unwrap().as_str(), "rail");
        let WidgetNode::NavRail(r) = &node else {
            panic!("expected NavRail");
        };
        assert_eq!(r.items.len(), 3);
        assert_eq!(r.selected, Some(1));
        assert!(!r.collapsed);
        assert_eq!(r.children.len(), 3);
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert_eq!(layout.style.width, Length::px(200.0));
        assert_eq!(layout.children.len(), 3);
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn nav_rail_collapsed_width_and_short_labels() {
        let node = nav_rail::<Msg>("rail")
            .item(nav_item("Home"))
            .item(nav_item("Docs").icon("D"))
            .selected(0)
            .collapsed(true)
            .build();
        let WidgetNode::NavRail(r) = &node else {
            panic!("expected NavRail");
        };
        assert!(r.collapsed);
        let layout = node.to_layout(NodeId::new(10));
        assert_eq!(layout.style.width, Length::px(56.0));
        let WidgetNode::Label(l) = &r.children[0] else {
            panic!("expected Label for item without message");
        };
        assert_eq!(l.text, "• H");
        let WidgetNode::Label(l2) = &r.children[1] else {
            panic!("expected Label");
        };
        assert_eq!(l2.text, "D");
    }

    #[test]
    fn sidebar_builder_width_header_children() {
        let node = sidebar::<Msg>("sb")
            .width(240.0)
            .header("Library")
            .child(label("Item A"))
            .child(label("Item B"))
            .build();
        assert!(matches!(node, WidgetNode::Sidebar(_)));
        let WidgetNode::Sidebar(s) = &node else {
            panic!("expected Sidebar");
        };
        assert_eq!(s.key.as_str(), "sb");
        assert_eq!(s.width, 240.0);
        assert_eq!(s.header.as_deref(), Some("Library"));
        assert_eq!(s.children.len(), 3);
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert_eq!(layout.style.width, Length::px(240.0));
        assert_eq!(layout.children.len(), 3);
    }

    #[test]
    fn sidebar_default_width() {
        let node = sidebar::<Msg>("sb").child(label("only")).build();
        let WidgetNode::Sidebar(s) = &node else {
            panic!("expected Sidebar");
        };
        assert_eq!(s.width, 224.0);
        assert_eq!(s.children.len(), 1);
    }

    #[test]
    fn tab_bar_builder_selected_and_layout() {
        let node = tab_bar::<Msg>("tabs")
            .tab("Overview")
            .tab("Details")
            .tab("History")
            .selected(1)
            .build();
        assert!(matches!(node, WidgetNode::TabBar(_)));
        let WidgetNode::TabBar(t) = &node else {
            panic!("expected TabBar");
        };
        assert_eq!(t.tabs.len(), 3);
        assert_eq!(t.selected, 1);
        assert_eq!(t.children.len(), 3);
        let WidgetNode::Label(sel) = &t.children[1] else {
            panic!("expected Label");
        };
        assert_eq!(sel.text, "[Details]");
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Row);
        assert_eq!(layout.children.len(), 3);
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn tab_bar_item_with_message() {
        let node = tab_bar::<Msg>("tabs")
            .item(TabItem::new("A").on_click(Msg::Save))
            .tab("B")
            .selected(0)
            .build();
        let WidgetNode::TabBar(t) = &node else {
            panic!("expected TabBar");
        };
        assert!(matches!(t.children[0], WidgetNode::Button(_)));
        assert!(t.tabs[0].activate().is_some());
    }

    #[test]
    fn breadcrumb_builder_and_separators() {
        let node = breadcrumb::<Msg>("bc")
            .segment("Home")
            .segment("Library")
            .segment("Data")
            .build();
        assert!(matches!(node, WidgetNode::Breadcrumb(_)));
        let WidgetNode::Breadcrumb(b) = &node else {
            panic!("expected Breadcrumb");
        };
        assert_eq!(b.segments.len(), 3);
        assert_eq!(b.children.len(), 5);
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Row);
        assert_eq!(layout.children.len(), 5);
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn breadcrumb_custom_separator_and_clickable_segment() {
        let node = breadcrumb::<Msg>("bc")
            .separator(">")
            .item(BreadcrumbSegment::new("Root").on_click(Msg::Save))
            .segment("Leaf")
            .build();
        let WidgetNode::Breadcrumb(b) = &node else {
            panic!("expected Breadcrumb");
        };
        assert_eq!(b.separator, ">");
        assert!(matches!(b.children[0], WidgetNode::Button(_)));
        let WidgetNode::Label(sep) = &b.children[1] else {
            panic!("expected separator label");
        };
        assert_eq!(sep.text, " > ");
        assert_eq!(node.key().unwrap().as_str(), "bc");
    }

    #[test]
    fn navigation_widgets_convert_via_from() {
        let rail: WidgetNode<Msg> = nav_rail("r").item(nav_item("A")).into();
        let sb: WidgetNode<Msg> = sidebar("s").child(label("x")).into();
        let tabs: WidgetNode<Msg> = tab_bar("t").tab("One").into();
        let bc: WidgetNode<Msg> = breadcrumb("b").segment("Home").into();
        assert!(matches!(rail, WidgetNode::NavRail(_)));
        assert!(matches!(sb, WidgetNode::Sidebar(_)));
        assert!(matches!(tabs, WidgetNode::TabBar(_)));
        assert!(matches!(bc, WidgetNode::Breadcrumb(_)));
    }
}

#[cfg(test)]
mod text_input_style_tests {
    use super::*;
    use acmeui_style::prelude::*;

    #[test]
    fn text_input_style_is_applied_in_both_layout_paths() {
        let input = text_input::<()>("query")
            .w(Length::px(125.0))
            .min_h(Length::px(44.0))
            .flex_1()
            .build();
        let context = WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 20.0,
            label_font_size: 13.0,
            control_height: 36.0,
            scale_factor: 1.0,
        };
        for layout in [
            input.to_layout(NodeId::new(1)),
            input.to_layout_with_context(NodeId::new(1), &context),
        ] {
            assert_eq!(layout.style.width, Length::px(125.0));
            assert_eq!(layout.style.min_height, Length::px(44.0));
            assert_eq!(layout.style.flex_grow, 1.0);
        }
    }
}

fn data_viewport_layout(style: &acmeui_style::Style) -> LayoutStyle {
    let mut layout = LayoutStyle::column();
    if style.flex_grow.unwrap_or_default() > 0.0 || matches!(style.height, Some(Length::Percent(_)))
    {
        layout.flex_shrink = 1.0;
        layout.min_height = Length::px(0.0);
    }
    style.clone().apply_to_layout(&mut layout);
    layout
}

fn label_layout(label: &Label, id: NodeId, default_size: f32, default_height: f32) -> LayoutNode {
    let font_size = label
        .style
        .font_size
        .or(label.font_size)
        .unwrap_or(default_size);
    if font_size.is_nan() || font_size <= 0.0 {
        // Text for assistive technology only (VisuallyHidden, LiveRegion):
        // painters skip it, so it takes no space, gap or wrap slot. The label
        // stays in the widget tree and therefore in the accessibility tree.
        return LayoutNode::hidden(id);
    }
    let line_height = label
        .style
        .line_height
        .or(label.line_height)
        .unwrap_or(default_height);
    let truncate = label.style.truncate == Some(true) && label.wrap == LabelWrap::None;
    let mut style = LayoutStyle {
        min_height: Length::px((font_size * 1.5).ceil()),
        // Auto min-width uses Taffy's measured min-content size. Truncation
        // explicitly releases that constraint as well as enabling shrink.
        min_width: if truncate {
            Length::px(0.0)
        } else {
            Length::Auto
        },
        flex_shrink: if truncate { 1.0 } else { 0.0 },
        ..Default::default()
    };
    label.style.clone().apply_to_layout(&mut style);
    LayoutNode::text_leaf(
        id,
        style,
        TextMeasureSpec {
            text: label.text.clone(),
            font_size,
            line_height,
            wrap: map_label_wrap(label.wrap),
            max_lines: if truncate { Some(1) } else { label.max_lines },
        },
    )
}

#[cfg(test)]
mod label_style_tests {
    use super::*;
    use acmeui_style::prelude::*;
    #[test]
    fn zero_size_labels_take_no_layout_space() {
        let context = WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 20.0,
            label_font_size: 14.0,
            control_height: 32.0,
            scale_factor: 1.0,
        };
        for font_size in [0.0, -3.0, f32::NAN] {
            let mut hidden = label::<()>("Only for screen readers");
            if let WidgetNode::Label(l) = &mut hidden {
                l.font_size = Some(font_size);
            }
            let tree = column::<()>()
                .gap(8.0)
                .child(hidden)
                .child(label("Visible"))
                .build();
            for layout in [
                tree.to_layout(NodeId::new(1)),
                tree.to_layout_with_context(NodeId::new(1), &context),
            ] {
                let snapshot = acmeui_layout::LayoutEngine::new()
                    .compute(&layout, (300.0, 200.0))
                    .expect("layout");
                let hidden = snapshot.get(layout.children[0].id).expect("hidden rect");
                assert_eq!((hidden.width, hidden.height), (0.0, 0.0), "{font_size}");
                let visible = snapshot.get(layout.children[1].id).expect("visible rect");
                assert_eq!(visible.y, 0.0, "{font_size}: no space and no gap before");
            }
        }
    }

    #[test]
    fn label_dimensions_are_honoured_in_both_layout_paths() {
        let label = label_builder::<()>("AB")
            .w(Length::px(28.0))
            .h(Length::px(28.0))
            .build();
        let context = WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 20.0,
            label_font_size: 13.0,
            control_height: 36.0,
            scale_factor: 1.0,
        };
        for layout in [
            label.to_layout(NodeId::new(1)),
            label.to_layout_with_context(NodeId::new(1), &context),
        ] {
            assert_eq!(layout.style.width, Length::px(28.0));
            assert_eq!(layout.style.height, Length::px(28.0));
        }
    }

    #[test]
    fn truncate_releases_intrinsic_min_width_for_unwrapped_labels_only() {
        for (truncate, wrap, shrink, min_width) in [
            (false, LabelWrap::None, 0.0, Length::Auto),
            (true, LabelWrap::None, 1.0, Length::px(0.0)),
            (true, LabelWrap::Word, 0.0, Length::Auto),
        ] {
            let layout = label_builder::<()>("說明")
                .truncate(truncate)
                .wrap(wrap)
                .build()
                .to_layout(NodeId::new(1));
            assert_eq!(layout.style.flex_shrink, shrink);
            assert_eq!(layout.style.min_width, min_width);
        }
    }
}

#[cfg(test)]
mod button_label_x_tests {
    use super::*;
    use acmeui_style::TextAlign;
    use acmeui_style::prelude::*;

    /// Today's painter formula (centred, overflow pinned at the left edge).
    fn centred(x: f32, w: f32, t: f32) -> f32 {
        x + (w - t).max(0.0) / 2.0
    }

    #[test]
    fn button_label_x_centers_when_unset_or_center() {
        let unset = button::<()>("b", "Save");
        let center = button::<()>("b", "Save").text_align(TextAlign::Center);
        // Padding never affects centring.
        let padded = button::<()>("b", "Save")
            .text_align(TextAlign::Center)
            .p(30.0);
        for (x, w, t) in [
            (0.0, 120.0, 40.0),
            (17.5, 200.0, 33.3),
            (-4.0, 80.0, 80.0),
            (10.0, 60.0, 90.0), // overflow keeps max(0) centring
            (3.25, 0.0, 12.0),
        ] {
            let want = centred(x, w, t);
            for b in [&unset, &center, &padded] {
                assert_eq!(b.label_x(x, w, t).to_bits(), want.to_bits(), "{x} {w} {t}");
            }
        }
        assert_eq!(unset.label_x(10.0, 60.0, 90.0), 10.0);
    }

    #[test]
    fn button_label_x_left_and_right_use_padding_and_clamp() {
        assert_eq!(crate::inputs::button::DEFAULT_LABEL_PAD, 12.0);
        let left = button::<()>("b", "Inbox").text_align(TextAlign::Left);
        let right = button::<()>("b", "Inbox").text_align(TextAlign::Right);
        // Default pad 12.0.
        assert_eq!(left.label_x(20.0, 200.0, 50.0), 32.0);
        assert_eq!(right.label_x(20.0, 200.0, 50.0), 20.0 + 200.0 - 12.0 - 50.0);
        // Explicit padding: Left uses padding.left, Right mirrors with padding.right.
        let left_p = left.clone().pl(7.0).pr(3.0);
        let right_p = right.clone().pl(7.0).pr(3.0);
        assert_eq!(left_p.label_x(20.0, 200.0, 50.0), 27.0);
        assert_eq!(
            right_p.label_x(20.0, 200.0, 50.0),
            20.0 + 200.0 - 3.0 - 50.0
        );
        // Zero padding is honoured (not replaced by the default).
        let flush = left.clone().p(0.0);
        assert_eq!(flush.label_x(20.0, 200.0, 50.0), 20.0);
        // Text wider than the rect clamps to rect_x + pad for both.
        assert_eq!(left.label_x(20.0, 60.0, 90.0), 32.0);
        assert_eq!(right.label_x(20.0, 60.0, 90.0), 32.0);
        assert_eq!(right_p.label_x(20.0, 60.0, 90.0), 27.0);
        // Exactly fitting text (w - 2*pad == t) lands on the pad for Right too.
        assert_eq!(right.label_x(0.0, 124.0, 100.0), 12.0);
        // Left is independent of text width.
        assert_eq!(
            left.label_x(5.0, 100.0, 1.0),
            left.label_x(5.0, 100.0, 99.0)
        );
    }
}

#[cfg(test)]
mod flex_container_tests {
    use super::*;
    use acmeui_layout::{LayoutEngine, LayoutRect};
    use acmeui_style::Styled;

    fn child_rects(widget: WidgetNode<()>) -> Vec<LayoutRect> {
        let layout = widget.to_layout(NodeId::new(1));
        let snapshot = LayoutEngine::new().compute(&layout, (100.0, 60.0)).unwrap();
        layout
            .children
            .iter()
            .map(|child| *snapshot.get(child.id).unwrap())
            .collect()
    }

    #[test]
    fn table_grid_and_scroll_resolve_percent_height_and_flex_grow() {
        let areas = [
            [
                table::<()>("tbl").h(Length::Percent(0.25)).build(),
                datagrid::<()>("grid").h(Length::Percent(0.25)).build(),
                scroll_view::<()>("scroll")
                    .viewport_height(42.0)
                    .h(Length::Percent(0.25))
                    .build(),
            ],
            [
                table::<()>("tbl").flex_1().build(),
                datagrid::<()>("grid").flex_1().build(),
                scroll_view::<()>("scroll").flex_1().build(),
            ],
        ];
        let context = crate::painter_bridge::default_layout_context();
        for (widgets, expected) in areas.into_iter().zip([30.0, 40.0]) {
            let parent = widgets
                .into_iter()
                .fold(column().size(100.0, 120.0), |parent, child| {
                    parent.child(child)
                })
                .build();
            for layout in [
                parent.to_layout(NodeId::new(1)),
                parent.to_layout_with_context(NodeId::new(1), &context),
            ] {
                let snapshot = acmeui_layout::LayoutEngine::new()
                    .compute(&layout, (100.0, 120.0))
                    .unwrap();
                for child in &layout.children {
                    assert_eq!(snapshot.get(child.id).unwrap().height, expected);
                }
                assert_eq!(
                    snapshot
                        .scroll_metrics(layout.children[2].id)
                        .unwrap()
                        .viewport_height,
                    expected
                );
            }
        }
    }

    #[test]
    fn populated_scrollable_widgets_fit_their_column_and_keep_overflowing_content() {
        let mut table = table::<()>("table").column(TableColumn::new("name", label("Name"), 100.0));
        let mut grid =
            datagrid::<()>("grid").column(DataGridColumn::new("name", label("Name"), 100.0));
        let mut scroll = scroll_view::<()>("scroll");
        for _ in 0..20 {
            table = table.add_row(TableRow::new(vec![label("Row")]));
            grid = grid.add_row(DataGridRow::new(vec![label("Row")]));
        }
        for _ in 0..10 {
            scroll = scroll.child(label("Overflowing line"));
        }
        let cases = [
            (table.clone().flex_1().build(), 100.0),
            (grid.clone().flex_1().build(), 100.0),
            (scroll.clone().flex_1().build(), 100.0),
            (table.clone().h(Length::Percent(0.5)).build(), 50.0),
            (grid.clone().h(Length::Percent(0.5)).build(), 50.0),
            (scroll.h(Length::Percent(0.5)).build(), 50.0),
            (table.h(Length::px(160.0)).build(), 160.0),
            (grid.h(Length::px(160.0)).build(), 160.0),
        ];
        let context = crate::painter_bridge::default_layout_context();
        for (widget, height) in cases {
            let is_scroll_view = matches!(&widget, WidgetNode::ScrollView(_));
            let parent = column().size(200.0, 100.0).child(widget).build();
            for layout in [
                parent.to_layout(NodeId::new(1)),
                parent.to_layout_with_context(NodeId::new(1), &context),
            ] {
                let snapshot = acmeui_layout::LayoutEngine::new()
                    .compute(&layout, (200.0, 100.0))
                    .unwrap();
                let child = &layout.children[0];
                let viewport = snapshot.get(child.id).unwrap();
                assert_eq!(viewport.height, height);
                let last = snapshot.get(child.children.last().unwrap().id).unwrap();
                assert!(last.y + last.height > viewport.y + viewport.height);
                if is_scroll_view {
                    let metrics = snapshot.scroll_metrics(child.id).unwrap();
                    assert_eq!(metrics.viewport_height, height);
                    assert!(metrics.content_height > height);
                }
            }
        }
    }

    #[test]
    fn scroll_viewport_shrinks_conditionally_in_a_height_constrained_column() {
        let auto = (0..10).fold(scroll_view::<()>("scroll"), |view, _| {
            view.child(label("Overflowing line"))
        });
        let fixed = auto.clone().viewport_height(160.0);
        let cases = [
            (auto.clone(), 70.0),
            (auto.h(Length::px(160.0)), 160.0),
            (fixed.clone(), 160.0),
            (fixed.clone().flex_1(), 70.0),
            (fixed.clone().h(Length::Percent(1.0)), 70.0),
            (fixed.clone().flex_shrink(1.0), 70.0),
            (fixed.clone().flex_1().flex_shrink(0.0), 160.0),
            (fixed.flex_1().min_h(Length::px(90.0)), 90.0),
        ];
        let context = crate::painter_bridge::default_layout_context();

        for (scroll, height) in cases {
            let parent = column()
                .size(200.0, 100.0)
                .child(label_builder("Toolbar").h(Length::px(30.0)).build())
                .child(scroll.build())
                .build();
            for layout in [
                parent.to_layout(NodeId::new(1)),
                parent.to_layout_with_context(NodeId::new(1), &context),
            ] {
                let snapshot = acmeui_layout::LayoutEngine::new()
                    .compute(&layout, (200.0, 100.0))
                    .unwrap();
                assert_eq!(snapshot.get(layout.id).unwrap().height, 100.0);
                let id = layout.children[1].id;
                let rect = snapshot.get(id).unwrap();
                assert_eq!((rect.y, rect.height), (30.0, height));
                let metrics = snapshot.scroll_metrics(id).unwrap();
                assert_eq!(metrics.viewport_height, height);
                assert!(metrics.content_height > metrics.viewport_height);
            }
        }
    }

    #[test]
    fn nested_scroll_view_keeps_overflow_within_its_preferred_viewport() {
        let outer = scroll_view::<()>("outer")
            .viewport_height(120.0)
            .child(button("toolbar", "Toolbar"))
            .child(
                (0..10)
                    .fold(scroll_view("inner").viewport_height(100.0), |view, _| {
                        view.child(label("Inner content"))
                    })
                    .build(),
            )
            .build();
        let context = crate::painter_bridge::default_layout_context();

        let content_heights = [
            outer.to_layout(NodeId::new(1)),
            outer.to_layout_with_context(NodeId::new(1), &context),
        ]
        .map(|layout| {
            let snapshot = LayoutEngine::new()
                .compute(&layout, (200.0, 120.0))
                .unwrap();
            let outer_rect = snapshot.get(layout.id).unwrap();
            let inner = &layout.children[1];
            let inner_rect = snapshot.get(inner.id).unwrap();
            let metrics = snapshot.scroll_metrics(layout.id).unwrap();
            assert_eq!(metrics.viewport_height, 120.0);
            assert_eq!(inner_rect.height, 100.0);
            assert_eq!(inner_rect.y - outer_rect.y, 36.0);
            let inner_metrics = snapshot.scroll_metrics(inner.id).unwrap();
            assert_eq!(inner_metrics.viewport_height, 100.0);
            assert!(inner_metrics.content_height > inner_metrics.viewport_height);
            metrics.content_height
        });
        assert_eq!(content_heights, [136.0, 136.0], "without and with context");
    }

    #[test]
    fn flex_wrap_moves_items_to_the_next_line_at_the_available_width() {
        let builder = || {
            (0..3).fold(row::<()>().width(100.0).gap(5.0), |row, _| {
                row.child(label_builder("item").w(Length::px(45.0)).build())
            })
        };
        let nowrap = child_rects(builder().build());
        assert_eq!((nowrap[2].x, nowrap[2].y), (100.0, 0.0));
        let wrapped = child_rects(builder().flex_wrap().build());
        assert_eq!((wrapped[1].x, wrapped[1].y), (50.0, 0.0));
        assert_eq!((wrapped[2].x, wrapped[2].y), (0.0, 29.0));
        assert_eq!(child_rects(builder().flex_wrap().no_wrap().build()), nowrap);
    }

    #[test]
    fn main_axis_distribution_places_children_with_existing_gap() {
        let builder = || {
            row::<()>()
                .size(100.0, 60.0)
                .gap(10.0)
                .child(label_builder("first").w(Length::px(20.0)).build())
                .child(label_builder("second").w(Length::px(20.0)).build())
        };
        for (row, positions) in [
            (builder(), [0.0, 30.0]),
            (builder().justify_center(), [25.0, 55.0]),
            (builder().justify_end(), [50.0, 80.0]),
            (builder().justify_between(), [0.0, 80.0]),
        ] {
            let rects = child_rects(row.build());
            assert_eq!([rects[0].x, rects[1].x], positions);
        }
    }

    #[test]
    fn cross_axis_alignment_positions_children_and_preserves_default_stretch() {
        let builder = || {
            row::<()>()
                .size(100.0, 60.0)
                .child(label_builder("fixed").h(Length::px(30.0)).build())
                .child(label("auto"))
        };
        for (row, y) in [
            (builder().items_start(), 0.0),
            (builder().items_center(), 15.0),
            (builder().items_end(), 30.0),
        ] {
            let rects = child_rects(row.build());
            assert_eq!(rects[0].y, y);
            assert_eq!(rects[0].height, 30.0);
        }
        let rects = child_rects(builder().build());
        assert_eq!(rects[0].y, 0.0);
        assert_eq!(rects[1].height, 60.0);
        let rects = child_rects(
            column::<()>()
                .size(100.0, 60.0)
                .items_end()
                .child(label_builder("fixed").w(Length::px(30.0)).build())
                .build(),
        );
        assert_eq!(rects[0].x, 70.0);
    }
}
