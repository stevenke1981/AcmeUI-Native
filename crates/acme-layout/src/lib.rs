//! Framework-owned facade over Taffy.
#![forbid(unsafe_op_in_unsafe_fn)]

mod id_hash;
mod retained;

use acmeui_core::NodeId;
use acmeui_text::{FontSystem, TextConstraints, TextStyle, TextWrap};
use id_hash::IdMap;
use retained::{Measure, RetainedTree, TextLeaf};
use taffy::prelude::{
    AvailableSpace, Dimension, Display, FlexDirection, Layout, Size, Style, TaffyTree, length,
    percent,
};
use taffy::style::Overflow as TaffyOverflow;

/// Controls how text wraps when measured during layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextWrapMode {
    /// No wrapping.
    None,
    /// Break between words; a word wider than the line breaks between
    /// characters, so it does not overflow (ROADMAP 229).
    Word,
    /// Break between any characters, inside words too.
    Character,
}

/// Specifies the text content and style for a node that should be intrinsically
/// measured during Taffy layout via `compute_layout_with_measure`.
#[derive(Clone, Debug, PartialEq)]
pub struct TextMeasureSpec {
    pub text: String,
    pub font_size: f32,
    pub line_height: f32,
    pub wrap: TextWrapMode,
    /// Optional line-count cap used when computing intrinsic text height in
    /// [`LayoutEngine::compute_with_text`]:
    /// - `None`: unlimited lines (full shaped height, floored by `line_height`).
    /// - `Some(0)`: unstyled measured height clamps to `0.0`.
    /// - `Some(n)` (`n >= 1`): measured height clamps to at most `n` lines
    ///   while keeping measured width (`shaped.width.ceil()`) and explicit
    ///   layout `height` overrides intact.
    pub max_lines: Option<usize>,
}

/// Typography and sizing context provided by the theme / application so that
/// widget‑to‑layout conversion can produce correct [`TextMeasureSpec`] values
/// without hard‑coding theme constants inside the widget library.
#[derive(Clone, Copy, Debug)]
pub struct WidgetLayoutContext {
    pub body_font_size: f32,
    pub body_line_height: f32,
    pub label_font_size: f32,
    pub control_height: f32,
    pub scale_factor: f32,
}

/// The per-node context stored inside TaffyTree for intrinsic measurement.
type NodeContext = Option<Box<TextLeaf>>;

fn map_wrap(mode: TextWrapMode) -> TextWrap {
    match mode {
        TextWrapMode::None => TextWrap::None,
        // ROADMAP 229: a word too wide for the line breaks rather than
        // overflowing it.
        TextWrapMode::Word => TextWrap::WordOrGlyph,
        TextWrapMode::Character => TextWrap::Glyph,
    }
}

/// Resolve the effective positive logical line height matching `acmeui-text`'s
/// `FontSystem::shape` fallback rules (`font_size` -> `16.0`, `line_height` -> `font_size * 1.25`).
fn effective_line_height(spec: &TextMeasureSpec) -> f32 {
    let font_size = if spec.font_size.is_finite() && spec.font_size > 0.0 {
        spec.font_size
    } else {
        16.0
    };
    if spec.line_height.is_finite() && spec.line_height > 0.0 {
        spec.line_height
    } else {
        font_size * 1.25
    }
}

/// Compute the unstyled intrinsic height of `shaped` honoring `spec.max_lines`.
fn measured_text_height(shaped: &acmeui_text::TextLayout, spec: &TextMeasureSpec) -> f32 {
    match spec.max_lines {
        None => shaped.height.max(spec.line_height).ceil(),
        Some(0) => 0.0,
        Some(max_lines) => {
            let line_h = effective_line_height(spec);
            let max_height = (max_lines as f64 * line_h as f64) as f32;
            let floor_line_h = if spec.line_height.is_finite() {
                spec.line_height
            } else {
                0.0
            };
            let clamped = if shaped.line_count > max_lines {
                // Use f64 intermediates so exact multiples (e.g. 7 lines * 21.0 * 3/7)
                // do not round up by 1px on `.ceil()`.
                let proportional =
                    ((shaped.height as f64) * (max_lines as f64 / shaped.line_count as f64)) as f32;
                proportional.max(floor_line_h).min(max_height)
            } else {
                shaped.height.max(floor_line_h).min(max_height)
            };
            clamped.ceil()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    Auto,
    Px(f32),
    /// Fraction of the containing block: `1.0` is 100%, `0.5` is 50%.
    Percent(f32),
}
impl Length {
    pub fn px(value: f32) -> Self {
        Self::Px(normalize(value))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edges {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}
impl Edges {
    pub fn all(value: f32) -> Self {
        let value = normalize(value);
        Self {
            left: value,
            right: value,
            top: value,
            bottom: value,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutKind {
    Row,
    Column,
    /// Block with overlapping children. Flex alignment, justification and wrapping do not apply.
    Stack,
    Leaf,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    Visible,
    Clip,
    Scroll,
}

/// Cross-axis placement of children in a flex container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlignItems {
    Start,
    Center,
    End,
    #[default]
    Stretch,
}

/// Main-axis distribution of spare space in a flex container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum JustifyContent {
    #[default]
    Start,
    Center,
    End,
    SpaceBetween,
}

/// Text alignment — analogous to CSS `text-align`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LayoutStyle {
    pub kind: LayoutKind,
    pub width: Length,
    pub height: Length,
    pub min_width: Length,
    pub min_height: Length,
    pub max_width: Length,
    pub max_height: Length,
    pub padding: Edges,
    pub margin: Edges,
    pub gap: f32,
    pub justify_content: JustifyContent,
    pub align_items: AlignItems,
    /// Allow flex items to flow onto additional lines.
    pub flex_wrap: bool,
    pub flex_grow: f32,
    pub flex_shrink: f32,
    pub overflow: Overflow,
    /// Explicit alignment for the renderer. Intrinsic measurement is alignment-independent.
    pub text_align: Option<TextAlign>,
}
impl Default for LayoutStyle {
    fn default() -> Self {
        Self {
            kind: LayoutKind::Leaf,
            width: Length::Auto,
            height: Length::Auto,
            min_width: Length::Auto,
            min_height: Length::Auto,
            max_width: Length::Auto,
            max_height: Length::Auto,
            padding: Edges::default(),
            margin: Edges::default(),
            gap: 0.0,
            justify_content: JustifyContent::default(),
            align_items: AlignItems::default(),
            flex_wrap: false,
            flex_grow: 0.0,
            flex_shrink: 0.0,
            overflow: Overflow::Visible,
            text_align: None,
        }
    }
}
impl LayoutStyle {
    pub fn row() -> Self {
        Self {
            kind: LayoutKind::Row,
            ..Self::default()
        }
    }
    pub fn column() -> Self {
        Self {
            kind: LayoutKind::Column,
            ..Self::default()
        }
    }
    pub fn stack() -> Self {
        Self {
            kind: LayoutKind::Stack,
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LayoutNode {
    pub id: NodeId,
    pub style: LayoutStyle,
    pub measure: Option<TextMeasureSpec>,
    pub children: Vec<LayoutNode>,
}
// A negative infinite maximum is outside the domain of layout dimensions.
// Keep the marker private so adding a hidden slot preserves LayoutNode/Style
// struct literals and exhaustive LayoutKind matches in existing clients.
const HIDDEN_MAX_WIDTH: Length = Length::Px(f32::NEG_INFINITY);

impl LayoutNode {
    /// An identity-preserving empty slot excluded from flex sizing, gaps and
    /// wrapping. Its snapshot rectangle has zero width and height.
    pub fn hidden(id: NodeId) -> Self {
        Self::leaf(
            id,
            LayoutStyle {
                width: Length::px(0.),
                height: Length::px(0.),
                max_width: HIDDEN_MAX_WIDTH,
                ..Default::default()
            },
        )
    }

    pub fn leaf(id: NodeId, style: LayoutStyle) -> Self {
        Self {
            id,
            style,
            measure: None,
            children: vec![],
        }
    }
    pub fn text_leaf(id: NodeId, style: LayoutStyle, spec: TextMeasureSpec) -> Self {
        Self {
            id,
            style,
            measure: Some(spec),
            children: vec![],
        }
    }
    pub fn container(id: NodeId, style: LayoutStyle, children: Vec<Self>) -> Self {
        Self {
            id,
            style,
            measure: None,
            children,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayoutRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollMetrics {
    pub viewport_width: f32,
    pub viewport_height: f32,
    pub content_width: f32,
    pub content_height: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayoutSnapshot {
    rects: IdMap<NodeId, LayoutRect>,
    scroll: IdMap<NodeId, ScrollMetrics>,
    text_align: IdMap<NodeId, TextAlign>,
}
impl LayoutSnapshot {
    /// An empty snapshot with room for `nodes` rectangles.
    fn with_capacity(nodes: usize) -> Self {
        Self {
            rects: IdMap::with_capacity_and_hasher(nodes, Default::default()),
            ..Self::default()
        }
    }

    /// Insert a rect for the given node (used by tests and incremental updates).
    pub fn insert(&mut self, id: NodeId, rect: LayoutRect) {
        self.rects.insert(id, rect);
    }

    pub fn get(&self, id: NodeId) -> Option<&LayoutRect> {
        self.rects.get(&id)
    }
    pub fn scroll_metrics(&self, id: NodeId) -> Option<&ScrollMetrics> {
        self.scroll.get(&id)
    }
    /// Explicit text alignment at this node. With no override the widget
    /// supplies its own default (left for Labels, center for Buttons).
    pub fn text_align(&self, id: NodeId) -> Option<TextAlign> {
        self.text_align.get(&id).copied()
    }
    /// Set or clear the alignment override of a node in a manually built snapshot.
    pub fn set_text_align(&mut self, id: NodeId, align: Option<TextAlign>) {
        if let Some(align) = align {
            self.text_align.insert(id, align);
        } else {
            self.text_align.remove(&id);
        }
    }
    pub fn len(&self) -> usize {
        self.rects.len()
    }
    pub fn is_empty(&self) -> bool {
        self.rects.is_empty()
    }
    /// Iterate over all `(id, rect)` pairs in the snapshot.
    pub fn iter(&self) -> impl Iterator<Item = (NodeId, &LayoutRect)> {
        self.rects.iter().map(|(id, rect)| (*id, rect))
    }
}

#[derive(Debug)]
pub enum LayoutError {
    DuplicateId(NodeId),
    InvalidViewport,
    Engine(String),
}
impl std::fmt::Display for LayoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(f, "duplicate layout id {}", id.get()),
            Self::InvalidViewport => f.write_str("viewport must be finite and non-negative"),
            Self::Engine(e) => f.write_str(e),
        }
    }
}
impl std::error::Error for LayoutError {}

/// Computes [`LayoutSnapshot`]s from [`LayoutNode`] trees.
///
/// The engine keeps its Taffy tree between calls and matches nodes by
/// [`NodeId`], so reuse one engine for every frame of a view. An unchanged tree
/// is not laid out again. After a change, unchanged subtrees without text keep
/// their cached layout and unchanged text keeps its measured sizes. The
/// snapshot is what a new engine would compute, except that Taffy's cache can
/// differ from that in rare combinations of sizes and size limits.
#[derive(Default)]
pub struct LayoutEngine {
    retained: RetainedTree,
}
impl LayoutEngine {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn compute(
        &mut self,
        root: &LayoutNode,
        viewport: (f32, f32),
    ) -> Result<LayoutSnapshot, LayoutError> {
        if !viewport.0.is_finite()
            || !viewport.1.is_finite()
            || viewport.0 < 0.0
            || viewport.1 < 0.0
        {
            return Err(LayoutError::InvalidViewport);
        }
        let root_node = self.retained.sync(root, Measure::None, viewport)?;
        if self.retained.needs_layout() {
            let tree = self.retained.tree_mut();
            tree.compute_layout(
                root_node,
                Size {
                    width: AvailableSpace::Definite(viewport.0),
                    height: AvailableSpace::Definite(viewport.1),
                },
            )
            .map_err(|e| LayoutError::Engine(e.to_string()))?;
            self.retained.finish_layout();
        }
        let mut out = LayoutSnapshot::with_capacity(self.retained.len());
        collect(
            self.retained.tree(),
            root,
            root_node,
            (0.0, 0.0),
            false,
            &mut out,
        )?;
        Ok(out)
    }

    /// Run layout with intrinsic text measurement.
    ///
    /// Nodes that carry a [`TextMeasureSpec`] (created via [`LayoutNode::text_leaf`])
    /// are measured by actually shaping the text with `fonts` inside Taffy's measure
    /// function, so wrapping and font metrics are accounted for during layout.
    ///
    /// Layout uses Taffy's pixel rounding for every font family. Unspecified
    /// text dimensions round up to whole logical pixels before layout so an
    /// intrinsically sized leaf can fit the shaped run.
    ///
    /// A leaf is shaped when it is new, its spec changed or it is asked for a
    /// wrap width it does not remember, so an unchanged tree shapes nothing.
    /// Every leaf is measured again when `fonts` has another
    /// [`measurement_id`](FontSystem::measurement_id) than in the last call, or
    /// the last call was [`compute`](Self::compute).
    pub fn compute_with_text(
        &mut self,
        root: &LayoutNode,
        viewport: (f32, f32),
        fonts: &mut FontSystem,
        scale_factor: f32,
    ) -> Result<LayoutSnapshot, LayoutError> {
        if !viewport.0.is_finite()
            || !viewport.1.is_finite()
            || viewport.0 < 0.0
            || viewport.1 < 0.0
        {
            return Err(LayoutError::InvalidViewport);
        }
        let measure = Measure::Text(fonts.measurement_id());
        let root_node = self.retained.sync(root, measure, viewport)?;
        if self.retained.needs_layout() {
            let tree = self.retained.tree_mut();
            tree.compute_layout_with_measure(
                root_node,
                Size {
                    width: AvailableSpace::Definite(viewport.0),
                    height: AvailableSpace::Definite(viewport.1),
                },
                |known: Size<Option<f32>>,
                 available: Size<AvailableSpace>,
                 _node_id: taffy::NodeId,
                 ctx: Option<&mut NodeContext>,
                 _style: &Style| {
                    // Only provide intrinsic size for text-leaf nodes.
                    let Some(Some(leaf)) = ctx else {
                        return Size::ZERO;
                    };
                    let spec = &leaf.spec;
                    // Derive the maximum width from available / known dimensions.
                    let max_width = match (spec.wrap, available.width) {
                        // An unwrapped run's min-content width is its natural
                        // shaped width, including when the row offers less space.
                        (TextWrapMode::None, _) => None,
                        (_, AvailableSpace::Definite(w)) => Some(w),
                        _ => known.width,
                    };
                    let measured = leaf.sizes.get_or_measure(max_width, || {
                        let text_style = TextStyle {
                            font_size: spec.font_size,
                            line_height: spec.line_height,
                            ..TextStyle::default()
                        };
                        let constraints = TextConstraints {
                            max_width,
                            wrap: map_wrap(spec.wrap),
                        };
                        let shaped =
                            fonts.shape(&spec.text, &text_style, constraints, scale_factor);
                        Size {
                            width: shaped.width.ceil(),
                            height: measured_text_height(&shaped, spec),
                        }
                    });
                    Size {
                        width: known.width.unwrap_or(measured.width),
                        height: known.height.unwrap_or(measured.height),
                    }
                },
            )
            .map_err(|e| LayoutError::Engine(e.to_string()))?;
            self.retained.finish_layout();
        }

        let mut out = LayoutSnapshot::with_capacity(self.retained.len());
        collect(
            self.retained.tree(),
            root,
            root_node,
            (0.0, 0.0),
            false,
            &mut out,
        )?;
        Ok(out)
    }
}

fn collect(
    tree: &TaffyTree<NodeContext>,
    node: &LayoutNode,
    tid: taffy::NodeId,
    parent: (f32, f32),
    below_hidden: bool,
    out: &mut LayoutSnapshot,
) -> Result<(), LayoutError> {
    // Everything below a hidden node has no size. Taffy zeroes it when it lays
    // the hidden node out again, but stops dirty propagation before reaching
    // that node, so a subtree moved down there keeps its old geometry.
    let none = Layout::new();
    let l = if below_hidden {
        &none
    } else {
        tree.layout(tid)
            .map_err(|e| LayoutError::Engine(e.to_string()))?
    };
    let x = parent.0 + l.location.x;
    let y = parent.1 + l.location.y;
    out.rects.insert(
        node.id,
        LayoutRect {
            x,
            y,
            width: l.size.width,
            height: l.size.height,
        },
    );
    if let Some(alignment) = node.style.text_align {
        out.set_text_align(node.id, Some(alignment));
    }
    let mut max_x = 0.0f32;
    let mut max_y = 0.0f32;
    let hides_children = below_hidden || node.style.max_width == HIDDEN_MAX_WIDTH;
    // Indexed reads: `TaffyTree::children` would copy the list for every node.
    for (index, child) in node.children.iter().enumerate() {
        let ctid = tree
            .child_at_index(tid, index)
            .map_err(|e| LayoutError::Engine(e.to_string()))?;
        collect(tree, child, ctid, (x, y), hides_children, out)?;
        if hides_children {
            continue;
        }
        let cl = tree
            .layout(ctid)
            .map_err(|e| LayoutError::Engine(e.to_string()))?;
        max_x = max_x.max(cl.location.x + cl.size.width);
        max_y = max_y.max(cl.location.y + cl.size.height);
    }
    if node.style.overflow == Overflow::Scroll {
        let (descendant_right, descendant_bottom) = descendant_extent(node, out, x, y);
        // Scrollable extent: the direct children's far edge (their locations
        // already include the leading padding) plus the trailing padding, so
        // the last child keeps its padding at maximum scroll. Every direct
        // child counts, including absolutely positioned Stack children.
        // Overflowing Visible descendants are measured as-is, with no extra
        // padding. The viewport size is the floor, so content that fits
        // (padding included) never creates a scroll range.
        let padded_right = max_x + l.padding.right;
        let padded_bottom = max_y + l.padding.bottom;
        out.scroll.insert(
            node.id,
            ScrollMetrics {
                viewport_width: l.size.width,
                viewport_height: l.size.height,
                content_width: padded_right.max(descendant_right).max(l.size.width),
                content_height: padded_bottom.max(descendant_bottom).max(l.size.height),
            },
        );
    }
    Ok(())
}
fn descendant_extent(node: &LayoutNode, snapshot: &LayoutSnapshot, x: f32, y: f32) -> (f32, f32) {
    let mut right = 0.0_f32;
    let mut bottom = 0.0_f32;
    for child in &node.children {
        if let Some(rect) = snapshot.get(child.id) {
            right = right.max(rect.x + rect.width - x);
            bottom = bottom.max(rect.y + rect.height - y);
        }
        // Clipped and scrolling children contribute only their own viewport.
        if child.style.overflow == Overflow::Visible {
            let (nested_right, nested_bottom) = descendant_extent(child, snapshot, x, y);
            right = right.max(nested_right);
            bottom = bottom.max(nested_bottom);
        }
    }
    (right, bottom)
}
fn to_taffy(s: &LayoutStyle) -> Style {
    let mut style = Style {
        display: Display::Flex,
        flex_direction: match s.kind {
            LayoutKind::Row => FlexDirection::Row,
            _ => FlexDirection::Column,
        },
        size: Size {
            width: dim(s.width),
            height: dim(s.height),
        },
        min_size: Size {
            width: dim(s.min_width),
            height: dim(s.min_height),
        },
        max_size: Size {
            width: dim(s.max_width),
            height: dim(s.max_height),
        },
        padding: taffy::Rect {
            left: length(s.padding.left),
            right: length(s.padding.right),
            top: length(s.padding.top),
            bottom: length(s.padding.bottom),
        },
        margin: taffy::Rect {
            left: length(s.margin.left),
            right: length(s.margin.right),
            top: length(s.margin.top),
            bottom: length(s.margin.bottom),
        },
        gap: Size {
            width: length(s.gap),
            height: length(s.gap),
        },
        align_items: Some(match s.align_items {
            AlignItems::Start => taffy::AlignItems::Start,
            AlignItems::Center => taffy::AlignItems::Center,
            AlignItems::End => taffy::AlignItems::End,
            AlignItems::Stretch => taffy::AlignItems::Stretch,
        }),
        justify_content: Some(match s.justify_content {
            JustifyContent::Start => taffy::JustifyContent::Start,
            JustifyContent::Center => taffy::JustifyContent::Center,
            JustifyContent::End => taffy::JustifyContent::End,
            JustifyContent::SpaceBetween => taffy::JustifyContent::SpaceBetween,
        }),
        flex_wrap: if s.flex_wrap {
            taffy::FlexWrap::Wrap
        } else {
            taffy::FlexWrap::NoWrap
        },
        flex_grow: normalize(s.flex_grow),
        flex_shrink: normalize(s.flex_shrink),
        overflow: taffy::Point {
            x: map_overflow(s.overflow),
            y: map_overflow(s.overflow),
        },
        ..Default::default()
    };
    if s.max_width == HIDDEN_MAX_WIDTH {
        style.display = Display::None;
    } else if s.kind == LayoutKind::Stack {
        style.display = Display::Block;
    }
    style
}
fn map_overflow(value: Overflow) -> TaffyOverflow {
    match value {
        Overflow::Visible => TaffyOverflow::Visible,
        Overflow::Clip => TaffyOverflow::Clip,
        Overflow::Scroll => TaffyOverflow::Scroll,
    }
}
fn dim(v: Length) -> Dimension {
    match v {
        Length::Auto => Dimension::auto(),
        Length::Px(v) => length(normalize(v)),
        Length::Percent(v) => percent(normalize(v)),
    }
}
fn normalize(v: f32) -> f32 {
    if v.is_finite() { v.max(0.0) } else { 0.0 }
}

// ---------------------------------------------------------------------------
// Text shaping utilities (intrinsic text layout — P0-02)
// ---------------------------------------------------------------------------

/// A positioned glyph with bounding-box info.
///
/// This is a cache-friendly, simplified representation of a shaped glyph.
/// Coordinates are in logical pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct PositionedGlyph {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Cached shaped text that survives across frames.
///
/// Created by [`measure_text`] and intended to be stored by callers (widgets,
/// text input) so that shaping only runs when the text or style changes.
#[derive(Clone, Debug)]
pub struct ShapedText {
    pub glyphs: Vec<PositionedGlyph>,
    pub width: f32,
    pub height: f32,
    pub text: String,
    pub font_size: f32,
}

/// Measure (shape) text and return a [`ShapedText`] that can be cached.
///
/// Wraps [`FontSystem::shape`] into a reusable, cache-friendly form.
/// The caller is responsible for storing the result and only calling this
/// again when text or style changes.
pub fn measure_text(
    text: &str,
    fonts: &mut acmeui_text::FontSystem,
    style: &acmeui_text::TextStyle,
    scale: f32,
    max_width: Option<f32>,
) -> ShapedText {
    use acmeui_text::TextConstraints;
    let constraints = TextConstraints {
        max_width,
        wrap: acmeui_text::TextWrap::None,
    };
    let layout = fonts.shape(text, style, constraints, scale);
    let line_h = style.line_height;
    let glyphs: Vec<PositionedGlyph> = layout
        .glyphs
        .iter()
        .map(|g| PositionedGlyph {
            id: g.byte_range.start as u32,
            x: g.x,
            y: g.y,
            w: g.advance,
            h: line_h,
        })
        .collect();
    ShapedText {
        glyphs,
        width: layout.width,
        height: layout.height,
        text: text.to_string(),
        font_size: style.font_size,
    }
}

#[cfg(test)]
mod retained_tests;

#[cfg(test)]
mod tests {
    use super::*;
    fn fixed(id: u64, w: f32, h: f32) -> LayoutNode {
        LayoutNode::leaf(
            NodeId::new(id),
            LayoutStyle {
                width: Length::px(w),
                height: Length::px(h),
                ..Default::default()
            },
        )
    }
    #[test]
    fn row_and_column_snapshots() {
        let root = LayoutNode::container(
            NodeId::new(1),
            LayoutStyle {
                width: Length::px(100.0),
                height: Length::px(100.0),
                gap: 10.0,
                ..LayoutStyle::column()
            },
            vec![fixed(2, 20.0, 20.0), fixed(3, 20.0, 20.0)],
        );
        let s = LayoutEngine::new().compute(&root, (100.0, 100.0)).unwrap();
        assert_eq!(s.get(NodeId::new(2)).unwrap().y, 0.0);
        assert_eq!(s.get(NodeId::new(3)).unwrap().y, 30.0);
    }
    #[test]
    fn row_places_children_horizontally() {
        let root = LayoutNode::container(
            NodeId::new(1),
            LayoutStyle {
                width: Length::px(100.0),
                height: Length::px(20.0),
                gap: 5.0,
                ..LayoutStyle::row()
            },
            vec![fixed(2, 20.0, 20.0), fixed(3, 20.0, 20.0)],
        );
        let s = LayoutEngine::new().compute(&root, (100.0, 20.0)).unwrap();
        assert_eq!(s.get(NodeId::new(3)).unwrap().x, 25.0);
    }
    #[test]
    fn flex_alignment_values_map_to_taffy() {
        let mut row = LayoutStyle::row();
        for (setting, expected) in [
            (AlignItems::Start, taffy::AlignItems::Start),
            (AlignItems::Center, taffy::AlignItems::Center),
            (AlignItems::End, taffy::AlignItems::End),
            (AlignItems::Stretch, taffy::AlignItems::Stretch),
        ] {
            row.align_items = setting;
            assert_eq!(to_taffy(&row).align_items, Some(expected));
        }
        for (setting, expected) in [
            (JustifyContent::Start, taffy::JustifyContent::Start),
            (JustifyContent::Center, taffy::JustifyContent::Center),
            (JustifyContent::End, taffy::JustifyContent::End),
            (
                JustifyContent::SpaceBetween,
                taffy::JustifyContent::SpaceBetween,
            ),
        ] {
            row.justify_content = setting;
            assert_eq!(to_taffy(&row).justify_content, Some(expected));
        }
    }

    #[test]
    fn wrap_setting_changes_the_second_child_line() {
        for (flex_wrap, second_position) in [(false, (30.0, 0.0)), (true, (0.0, 10.0))] {
            let root = LayoutNode::container(
                NodeId::new(1),
                LayoutStyle {
                    width: Length::px(50.0),
                    flex_wrap,
                    ..LayoutStyle::row()
                },
                vec![fixed(2, 30.0, 10.0), fixed(3, 30.0, 10.0)],
            );
            let snapshot = LayoutEngine::new().compute(&root, (50.0, 40.0)).unwrap();
            let child = snapshot.get(NodeId::new(3)).unwrap();
            assert_eq!((child.x, child.y), second_position);
        }
    }

    #[test]
    fn text_alignment_is_mapped_to_snapshot_without_changing_geometry() {
        let mut node = fixed(1, 50.0, 10.0);
        let mut engine = LayoutEngine::new();
        let baseline = engine.compute(&node, (100.0, 100.0)).unwrap();
        assert_eq!(baseline.text_align(node.id), None);
        for value in [TextAlign::Left, TextAlign::Center, TextAlign::Right] {
            node.style.text_align = Some(value);
            let mut snapshot = engine.compute(&node, (100.0, 100.0)).unwrap();
            assert_eq!(snapshot.text_align(node.id), Some(value));
            snapshot.set_text_align(node.id, None);
            assert_eq!(snapshot, baseline);
        }
    }

    #[test]
    fn stack_overlaps_children() {
        let root = LayoutNode::container(
            NodeId::new(1),
            LayoutStyle {
                width: Length::px(100.0),
                height: Length::px(100.0),
                align_items: AlignItems::End,
                justify_content: JustifyContent::End,
                flex_wrap: true,
                ..LayoutStyle::stack()
            },
            vec![fixed(2, 20.0, 30.0), fixed(3, 40.0, 50.0)],
        );
        assert_eq!(to_taffy(&root.style).display, Display::Block);
        let snapshot = LayoutEngine::new().compute(&root, (100.0, 100.0)).unwrap();
        assert_eq!(
            (
                snapshot.get(NodeId::new(2)).unwrap().x,
                snapshot.get(NodeId::new(2)).unwrap().y
            ),
            (0.0, 0.0)
        );
        assert_eq!(
            (
                snapshot.get(NodeId::new(3)).unwrap().x,
                snapshot.get(NodeId::new(3)).unwrap().y
            ),
            (0.0, 0.0)
        );
    }
    #[test]
    fn scroll_reports_overflow() {
        let root = LayoutNode::container(
            NodeId::new(1),
            LayoutStyle {
                width: Length::px(50.0),
                height: Length::px(40.0),
                overflow: Overflow::Scroll,
                ..LayoutStyle::column()
            },
            vec![fixed(2, 50.0, 90.0)],
        );
        let s = LayoutEngine::new().compute(&root, (50.0, 40.0)).unwrap();
        let m = s.scroll_metrics(NodeId::new(1)).unwrap();
        assert_eq!(m.viewport_height, 40.0);
        assert_eq!(m.content_height, 90.0);
    }

    fn padded_scroll(id: u64, w: f32, h: f32, pad: f32, children: Vec<LayoutNode>) -> LayoutNode {
        LayoutNode::container(
            NodeId::new(id),
            LayoutStyle {
                width: Length::px(w),
                height: Length::px(h),
                padding: Edges::all(pad),
                overflow: Overflow::Scroll,
                ..LayoutStyle::column()
            },
            children,
        )
    }

    #[test]
    fn scroll_extent_includes_trailing_padding() {
        let root = padded_scroll(1, 100.0, 100.0, 10.0, vec![fixed(2, 200.0, 200.0)]);
        let s = LayoutEngine::new().compute(&root, (100.0, 100.0)).unwrap();
        let m = s.scroll_metrics(NodeId::new(1)).unwrap();
        assert_eq!(m.content_height, 220.0);
        assert_eq!(m.content_width, 220.0);
    }

    #[test]
    fn padded_scroll_stack_extent_follows_absolute_children() {
        let mut root = padded_scroll(
            1,
            100.0,
            80.0,
            0.0,
            vec![fixed(2, 140.0, 20.0), fixed(3, 20.0, 120.0)],
        );
        root.style.kind = LayoutKind::Stack;
        root.style.padding = Edges {
            left: 3.0,
            right: 11.0,
            top: 5.0,
            bottom: 17.0,
        };
        let s = LayoutEngine::new().compute(&root, (100.0, 80.0)).unwrap();
        let wide = s.get(NodeId::new(2)).unwrap();
        let tall = s.get(NodeId::new(3)).unwrap();
        assert_eq!((wide.x, wide.y), (3.0, 5.0));
        assert_eq!((wide.x, wide.y), (tall.x, tall.y));
        let m = s.scroll_metrics(root.id).unwrap();
        assert_eq!(
            (m.content_width, m.content_height),
            (wide.x + wide.width + 11.0, tall.y + tall.height + 17.0)
        );
    }

    #[test]
    fn scroll_extent_with_padding_and_fitting_content_has_no_scroll_range() {
        let root = padded_scroll(1, 100.0, 100.0, 10.0, vec![fixed(2, 80.0, 80.0)]);
        let s = LayoutEngine::new().compute(&root, (100.0, 100.0)).unwrap();
        let m = s.scroll_metrics(NodeId::new(1)).unwrap();
        assert_eq!((m.content_width, m.content_height), (100.0, 100.0));
    }

    #[test]
    fn scroll_extent_padding_combines_with_visible_descendant_overflow() {
        // The Visible wrapper is 30 tall but its child overflows to y = 10 + 250.
        // Overflowing descendants get no trailing padding; the in-flow wrapper does.
        let wrapper = LayoutNode::container(
            NodeId::new(3),
            LayoutStyle {
                width: Length::px(50.0),
                height: Length::px(30.0),
                ..LayoutStyle::column()
            },
            vec![fixed(4, 50.0, 250.0)],
        );
        let root = padded_scroll(1, 100.0, 100.0, 10.0, vec![wrapper]);
        let s = LayoutEngine::new().compute(&root, (100.0, 100.0)).unwrap();
        let m = s.scroll_metrics(NodeId::new(1)).unwrap();
        // max(in-flow 10 + 30 + 10 = 50, descendant 10 + 250 = 260, viewport 100)
        assert_eq!(m.content_height, 260.0);
        // Horizontal: in-flow 10 + 50 + 10 = 70 < viewport.
        assert_eq!(m.content_width, 100.0);
    }

    #[test]
    fn scroll_counts_nested_overflow_only_when_visible() {
        for (overflow, expected_extent) in [
            (Overflow::Visible, (180.0, 246.0)),
            (Overflow::Clip, (90.0, 136.0)),
            (Overflow::Scroll, (90.0, 136.0)),
        ] {
            let inner = LayoutNode::container(
                NodeId::new(4),
                LayoutStyle {
                    width: Length::px(90.0),
                    height: Length::px(100.0),
                    overflow,
                    ..LayoutStyle::column()
                },
                vec![fixed(5, 180.0, 210.0)],
            );
            let wrapper = LayoutNode::container(
                NodeId::new(3),
                LayoutStyle {
                    width: Length::px(60.0),
                    height: Length::px(60.0),
                    ..LayoutStyle::column()
                },
                vec![inner],
            );
            let outer = LayoutNode::container(
                NodeId::new(1),
                LayoutStyle {
                    width: Length::px(80.0),
                    height: Length::px(120.0),
                    overflow: Overflow::Scroll,
                    ..LayoutStyle::column()
                },
                vec![fixed(2, 80.0, 36.0), wrapper],
            );
            let snapshot = LayoutEngine::new().compute(&outer, (80.0, 120.0)).unwrap();
            let metrics = snapshot.scroll_metrics(outer.id).unwrap();
            assert_eq!(
                (metrics.content_width, metrics.content_height),
                expected_extent,
                "{overflow:?}"
            );
            assert!(snapshot.get(NodeId::new(5)).is_some());
            if overflow == Overflow::Scroll {
                let inner_metrics = snapshot.scroll_metrics(NodeId::new(4)).unwrap();
                assert_eq!(
                    (inner_metrics.content_width, inner_metrics.content_height),
                    (180.0, 210.0)
                );
            }
        }
    }

    #[test]
    fn duplicate_ids_fail_closed() {
        let root =
            LayoutNode::container(NodeId::new(1), LayoutStyle::row(), vec![fixed(1, 1.0, 1.0)]);
        assert!(matches!(
            LayoutEngine::new().compute(&root, (10.0, 10.0)),
            Err(LayoutError::DuplicateId(id)) if id.get() == 1
        ));
    }

    #[test]
    fn intrinsic_text_fits_in_pixel_rounded_layout_with_either_family_setting() {
        let samples = [
            "版本 QBoss 0.1.0",
            "臺灣 ABC 123",
            "名稱 Name",
            "繁體中文字",
            "設定",
            "Typography",
            "AcmeUI Native",
            "iiiiiiiiiiii",
            "WWWWWWWWWWWW",
            "Row 42 / 128",
            "1,234.56",
            "ＡＢＣ１２３",
            "（全形標點）",
            "９００１：啟用",
        ];
        let mut fonts = FontSystem::new();
        let mut engine = LayoutEngine::new();
        for family in [None, Some("monospace")] {
            fonts.set_default_family(family);
            for size in [10.0, 12.0, 14.0, 16.0, 18.0, 24.0, 28.0] {
                let style = TextStyle {
                    font_size: size,
                    line_height: size * 1.25,
                    ..Default::default()
                };
                for text in samples {
                    let label = LayoutNode::text_leaf(
                        NodeId::new(2),
                        LayoutStyle::default(),
                        TextMeasureSpec {
                            text: text.into(),
                            font_size: size,
                            line_height: style.line_height,
                            wrap: TextWrapMode::None,
                            max_lines: None,
                        },
                    );
                    let row = LayoutNode::container(
                        NodeId::new(1),
                        LayoutStyle {
                            align_items: AlignItems::Start,
                            gap: 8.25,
                            padding: Edges::all(0.25),
                            ..LayoutStyle::row()
                        },
                        vec![label, fixed(3, 31.25, 17.25)],
                    );
                    let snapshot = engine
                        .compute_with_text(&row, (960.0, 80.0), &mut fonts, 1.0)
                        .unwrap();
                    let shaped = measure_text(text, &mut fonts, &style, 1.0, None);
                    assert!(shaped.width > 0.0 && !shaped.glyphs.is_empty());
                    let rect = snapshot.get(NodeId::new(2)).unwrap();
                    assert!(
                        rect.width >= shaped.width && rect.width - shaped.width < 1.0,
                        "{family:?}, {size}px, {text:?}: width {} < shaped {} or spare >= 1px",
                        rect.width,
                        shaped.width,
                    );
                    assert!(
                        rect.height >= shaped.height && rect.height - shaped.height < 1.0,
                        "{family:?}, {size}px, {text:?}: height {} < shaped {} or spare >= 1px",
                        rect.height,
                        shaped.height,
                    );
                    for (id, rect) in snapshot.iter() {
                        assert!(
                            [rect.x, rect.y, rect.width, rect.height]
                                .into_iter()
                                .all(|value| value.fract() == 0.0),
                            "{family:?}, {size}px, {text:?}, node {}: {rect:?}",
                            id.get(),
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn changing_the_configured_family_updates_intrinsic_width() {
        let mut fonts = FontSystem::new();
        let mut engine = LayoutEngine::new();
        let style = TextStyle {
            font_size: 24.0,
            line_height: 30.0,
            ..Default::default()
        };
        let text = "iiiiiiiiiiii";
        let label = LayoutNode::text_leaf(
            NodeId::new(1),
            LayoutStyle::default(),
            TextMeasureSpec {
                text: text.into(),
                font_size: style.font_size,
                line_height: style.line_height,
                wrap: TextWrapMode::None,
                max_lines: None,
            },
        );
        let families = if cfg!(any(windows, target_os = "macos")) {
            ["Courier New", "Times New Roman"]
        } else {
            ["DejaVu Sans Mono", "DejaVu Serif"]
        };
        let [first, second, restored] = [families[0], families[1], families[0]].map(|family| {
            fonts.set_default_family(Some(family));
            let snapshot = engine
                .compute_with_text(&label, (960.0, 80.0), &mut fonts, 1.0)
                .unwrap();
            let width = snapshot.get(label.id).unwrap().width;
            let shaped = measure_text(
                text,
                &mut fonts,
                &TextStyle {
                    family: family.into(),
                    ..style.clone()
                },
                1.0,
                None,
            );
            assert_eq!(width, shaped.width.ceil(), "{family}");
            width
        });
        assert_ne!(first, second, "{families:?} must produce different widths");
        assert_eq!(first, restored);
    }

    #[test]
    fn label_has_non_zero_intrinsic_height() {
        let mut fonts = FontSystem::new();
        let style = TextStyle {
            font_size: 24.0,
            line_height: 28.0,
            ..TextStyle::default()
        };
        let result = measure_text("Typography", &mut fonts, &style, 1.0, None);
        assert!(
            result.height >= 24.0,
            "expected height >= 24, got {}",
            result.height
        );
    }

    #[test]
    fn larger_font_has_larger_intrinsic_height() {
        let mut fonts = FontSystem::new();
        let small = TextStyle {
            font_size: 12.0,
            line_height: 16.0,
            ..TextStyle::default()
        };
        let large = TextStyle {
            font_size: 24.0,
            line_height: 28.0,
            ..TextStyle::default()
        };
        let small_result = measure_text("Text", &mut fonts, &small, 1.0, None);
        let large_result = measure_text("Text", &mut fonts, &large, 1.0, None);
        assert!(
            large_result.height > small_result.height,
            "expected 24px height ({}) > 12px height ({})",
            large_result.height,
            small_result.height
        );
    }

    #[test]
    fn constrained_text_wraps_to_more_lines() {
        let mut fonts = FontSystem::new();
        // Keep this integration test independent of optional system font
        // coverage. Script-specific fallback is tested in acmeui-text.
        let text = "AcmeUI native components wrap consistently across platforms";
        let style = TextStyle {
            font_size: 16.0,
            line_height: 20.0,
            ..TextStyle::default()
        };
        let narrow = fonts.shape(
            text,
            &style,
            TextConstraints {
                max_width: Some(100.0),
                wrap: TextWrap::WordOrGlyph,
            },
            1.0,
        );
        let wide = fonts.shape(
            text,
            &style,
            TextConstraints {
                max_width: Some(1_000.0),
                wrap: TextWrap::WordOrGlyph,
            },
            1.0,
        );
        assert!(
            narrow.line_count > wide.line_count,
            "expected narrow line count ({}) > wide line count ({})",
            narrow.line_count,
            wide.line_count,
        );
        assert!(
            narrow.height > wide.height,
            "expected narrow height ({}) > wide height ({})",
            narrow.height,
            wide.height,
        );
    }

    fn measure_leaf_layout(
        text: &str,
        font_size: f32,
        line_height: f32,
        wrap: TextWrapMode,
        max_lines: Option<usize>,
        container_width: f32,
        scale_factor: f32,
    ) -> LayoutRect {
        let mut fonts = FontSystem::new();
        let mut engine = LayoutEngine::new();
        let leaf = LayoutNode::text_leaf(
            NodeId::new(2),
            LayoutStyle::default(),
            TextMeasureSpec {
                text: text.into(),
                font_size,
                line_height,
                wrap,
                max_lines,
            },
        );
        let root = LayoutNode::container(
            NodeId::new(1),
            LayoutStyle {
                width: Length::px(container_width),
                align_items: AlignItems::Start,
                ..LayoutStyle::column()
            },
            vec![leaf],
        );
        let snapshot = engine
            .compute_with_text(&root, (container_width, 1000.0), &mut fonts, scale_factor)
            .unwrap();
        *snapshot.get(NodeId::new(2)).unwrap()
    }

    fn shape_for_test(
        text: &str,
        font_size: f32,
        line_height: f32,
        wrap: TextWrapMode,
        max_width: Option<f32>,
    ) -> acmeui_text::TextLayout {
        let mut fonts = FontSystem::new();
        fonts.shape(
            text,
            &TextStyle {
                font_size,
                line_height,
                ..TextStyle::default()
            },
            TextConstraints {
                max_width: match wrap {
                    TextWrapMode::None => None,
                    _ => max_width,
                },
                wrap: map_wrap(wrap),
            },
            1.0,
        )
    }

    #[test]
    fn max_lines_none_and_zero_and_n_on_explicit_newlines() {
        let text = "line one\nline two\nline three\nline four";
        let font_size = 16.0;
        let line_height = 20.0;
        let shaped = shape_for_test(text, font_size, line_height, TextWrapMode::None, None);
        assert_eq!(shaped.line_count, 4);

        let unlimited = measure_leaf_layout(
            text,
            font_size,
            line_height,
            TextWrapMode::None,
            None,
            400.0,
            1.0,
        );
        assert_eq!(unlimited.height, shaped.height.ceil());
        assert_eq!(unlimited.height, 80.0);
        assert_eq!(unlimited.width, shaped.width.ceil());

        let zero = measure_leaf_layout(
            text,
            font_size,
            line_height,
            TextWrapMode::None,
            Some(0),
            400.0,
            1.0,
        );
        assert_eq!(zero.height, 0.0);
        assert_eq!(zero.width, shaped.width.ceil());

        let one = measure_leaf_layout(
            text,
            font_size,
            line_height,
            TextWrapMode::None,
            Some(1),
            400.0,
            1.0,
        );
        assert_eq!(one.height, 20.0);
        assert_eq!(one.width, shaped.width.ceil());

        let two = measure_leaf_layout(
            text,
            font_size,
            line_height,
            TextWrapMode::None,
            Some(2),
            400.0,
            1.0,
        );
        assert_eq!(two.height, 40.0);
        assert_eq!(two.width, shaped.width.ceil());

        let higher_cap = measure_leaf_layout(
            text,
            font_size,
            line_height,
            TextWrapMode::None,
            Some(10),
            400.0,
            1.0,
        );
        assert_eq!(higher_cap.height, 80.0);
    }

    #[test]
    fn max_lines_clamps_narrow_width_wrapped_text() {
        let text = "AcmeUI native components wrap consistently across narrow containers";
        let font_size = 16.0;
        let line_height = 22.0;
        let narrow_w = 90.0;
        let shaped = shape_for_test(
            text,
            font_size,
            line_height,
            TextWrapMode::Word,
            Some(narrow_w),
        );
        assert!(
            shaped.line_count >= 4,
            "precondition: expected >= 4 wrapped lines, got {}",
            shaped.line_count
        );

        let unlimited = measure_leaf_layout(
            text,
            font_size,
            line_height,
            TextWrapMode::Word,
            None,
            narrow_w,
            1.0,
        );
        assert_eq!(unlimited.height, shaped.height.ceil());

        let zero = measure_leaf_layout(
            text,
            font_size,
            line_height,
            TextWrapMode::Word,
            Some(0),
            narrow_w,
            1.0,
        );
        assert_eq!(zero.height, 0.0);

        let one = measure_leaf_layout(
            text,
            font_size,
            line_height,
            TextWrapMode::Word,
            Some(1),
            narrow_w,
            1.0,
        );
        assert_eq!(one.height, line_height);

        let two = measure_leaf_layout(
            text,
            font_size,
            line_height,
            TextWrapMode::Word,
            Some(2),
            narrow_w,
            1.0,
        );
        assert_eq!(two.height, line_height * 2.0);
    }

    /// ROADMAP 229: Word mode starts every line at a word, and splits only a
    /// word wider than the line; Character mode splits words.
    #[test]
    fn word_wrap_breaks_between_words_and_splits_only_long_words() {
        let text = "Loading the next page. Please wait while the request finishes.";
        let line_starts = |wrap, width| {
            let shaped = shape_for_test(text, 14.0, 20.0, wrap, Some(width));
            assert!(
                shaped.line_count >= 3,
                "{wrap:?} {width}: {}",
                shaped.line_count
            );
            let mut starts = vec![];
            for (i, g) in shaped.glyphs.iter().enumerate() {
                // A visual line starts where the glyphs move down a line.
                if i > 0 && g.y > shaped.glyphs[i - 1].y + 1.0 {
                    starts.push(g.byte_range.start);
                }
            }
            assert_eq!(starts.len() + 1, shaped.line_count, "{wrap:?} {width}");
            starts
        };
        let at_word = |start: usize| text[..start].ends_with(' ');
        let widths = [100.0, 120.0, 140.0, 155.0, 170.0];
        for width in widths {
            let starts = line_starts(TextWrapMode::Word, width);
            assert!(starts.iter().all(|&s| at_word(s)), "{width}: {starts:?}");
        }
        assert!(
            widths.iter().any(|&w| {
                !line_starts(TextWrapMode::Character, w)
                    .into_iter()
                    .all(at_word)
            }),
            "Character mode splits a word at some width"
        );

        let long = "LongUnbrokenMessageLongUnbrokenMessage";
        let shaped = shape_for_test(long, 14.0, 20.0, TextWrapMode::Word, Some(100.0));
        assert!(shaped.line_count >= 2, "{}", shaped.line_count);
        assert!(shaped.width <= 100.0, "{}", shaped.width);
    }

    #[test]
    fn max_lines_clamps_cjk_wrapping_and_emoji() {
        let cjk = "繁體中文長段落測試窄寬自動換行與最大行數限制功能驗證";
        let font_size = 16.0;
        let line_height = 24.0;
        let narrow_w = 60.0;
        let cjk_shaped = shape_for_test(
            cjk,
            font_size,
            line_height,
            TextWrapMode::Character,
            Some(narrow_w),
        );
        assert!(
            cjk_shaped.line_count >= 4,
            "precondition: CJK should wrap to >= 4 lines, got {}",
            cjk_shaped.line_count
        );

        assert_eq!(
            measure_leaf_layout(
                cjk,
                font_size,
                line_height,
                TextWrapMode::Character,
                None,
                narrow_w,
                1.0,
            )
            .height,
            cjk_shaped.height.ceil()
        );
        assert_eq!(
            measure_leaf_layout(
                cjk,
                font_size,
                line_height,
                TextWrapMode::Character,
                Some(0),
                narrow_w,
                1.0,
            )
            .height,
            0.0
        );
        assert_eq!(
            measure_leaf_layout(
                cjk,
                font_size,
                line_height,
                TextWrapMode::Character,
                Some(1),
                narrow_w,
                1.0,
            )
            .height,
            line_height
        );
        assert_eq!(
            measure_leaf_layout(
                cjk,
                font_size,
                line_height,
                TextWrapMode::Character,
                Some(2),
                narrow_w,
                1.0,
            )
            .height,
            line_height * 2.0
        );
        // Logical height under max_lines must remain scale-independent.
        assert_eq!(
            measure_leaf_layout(
                cjk,
                font_size,
                line_height,
                TextWrapMode::Character,
                Some(2),
                narrow_w,
                2.0,
            )
            .height,
            line_height * 2.0
        );

        // Emoji both via narrow wrapping and explicit newlines.
        let emoji_wrapped = "😀🎉🚀✨🌟🔥💡🧩🎯📌🚀✨";
        let emoji_shaped = shape_for_test(
            emoji_wrapped,
            font_size,
            line_height,
            TextWrapMode::Character,
            Some(48.0),
        );
        assert!(
            emoji_shaped.line_count >= 3,
            "precondition: emoji should wrap to >= 3 lines, got {}",
            emoji_shaped.line_count
        );
        assert_eq!(
            measure_leaf_layout(
                emoji_wrapped,
                font_size,
                line_height,
                TextWrapMode::Character,
                Some(0),
                48.0,
                1.0,
            )
            .height,
            0.0
        );
        assert_eq!(
            measure_leaf_layout(
                emoji_wrapped,
                font_size,
                line_height,
                TextWrapMode::Character,
                Some(1),
                48.0,
                1.0,
            )
            .height,
            line_height
        );
        assert_eq!(
            measure_leaf_layout(
                emoji_wrapped,
                font_size,
                line_height,
                TextWrapMode::Character,
                Some(2),
                48.0,
                1.0,
            )
            .height,
            line_height * 2.0
        );

        let emoji_lines = "😀\n🎉\n🚀\n✨";
        assert_eq!(
            measure_leaf_layout(
                emoji_lines,
                font_size,
                line_height,
                TextWrapMode::None,
                Some(2),
                200.0,
                1.0,
            )
            .height,
            line_height * 2.0
        );

        // Word-wrap mode also wraps CJK cleanly and honors max_lines.
        let cjk_word_shaped = shape_for_test(
            cjk,
            font_size,
            line_height,
            TextWrapMode::Word,
            Some(narrow_w),
        );
        assert!(cjk_word_shaped.line_count >= 4);
        assert_eq!(
            measure_leaf_layout(
                cjk,
                font_size,
                line_height,
                TextWrapMode::Word,
                Some(2),
                narrow_w,
                1.0,
            )
            .height,
            line_height * 2.0
        );
    }

    #[test]
    fn max_lines_handles_empty_text_fractional_and_fallback_line_heights() {
        // Empty text: Some(0) clamps to 0.0, while Some(1)/Some(3)/None reserve one line.
        assert_eq!(
            measure_leaf_layout("", 16.0, 20.0, TextWrapMode::None, Some(0), 200.0, 1.0).height,
            0.0
        );
        for cap in [None, Some(1), Some(3)] {
            assert_eq!(
                measure_leaf_layout("", 16.0, 20.0, TextWrapMode::None, cap, 200.0, 1.0).height,
                20.0,
                "cap={cap:?}"
            );
        }

        // Exact integer multiples like 7 lines * 21.0 clamped to 3 lines must stay 63.0 (no ceil drift).
        let seven_lines = "1\n2\n3\n4\n5\n6\n7";
        assert_eq!(
            measure_leaf_layout(
                seven_lines,
                16.0,
                21.0,
                TextWrapMode::None,
                Some(3),
                200.0,
                1.0,
            )
            .height,
            63.0
        );

        // Fractional line height matches 3 lines shaped directly.
        assert_eq!(
            measure_leaf_layout(
                seven_lines,
                16.0,
                20.3,
                TextWrapMode::None,
                Some(3),
                200.0,
                1.0,
            )
            .height,
            61.0
        );

        // Zero spec.line_height falls back in acmeui-text to font_size * 1.25 (= 20.0).
        assert_eq!(
            measure_leaf_layout(
                seven_lines,
                16.0,
                0.0,
                TextWrapMode::None,
                Some(2),
                200.0,
                1.0,
            )
            .height,
            40.0
        );
        assert_eq!(
            measure_leaf_layout(
                seven_lines,
                16.0,
                0.0,
                TextWrapMode::None,
                Some(0),
                200.0,
                1.0,
            )
            .height,
            0.0
        );
    }

    #[test]
    fn max_lines_respects_explicit_style_height_and_stretch_known_height() {
        let mut fonts = FontSystem::new();
        let mut engine = LayoutEngine::new();
        let text = "one\ntwo\nthree\nfour";

        for (max_lines, unstretched_h) in [(Some(0), 0.0), (Some(1), 20.0), (Some(2), 40.0)] {
            // Explicit style.height overrides measured height.
            let fixed_leaf = LayoutNode::text_leaf(
                NodeId::new(1),
                LayoutStyle {
                    height: Length::px(72.0),
                    ..Default::default()
                },
                TextMeasureSpec {
                    text: text.into(),
                    font_size: 16.0,
                    line_height: 20.0,
                    wrap: TextWrapMode::None,
                    max_lines,
                },
            );
            let snapshot = engine
                .compute_with_text(&fixed_leaf, (300.0, 300.0), &mut fonts, 1.0)
                .unwrap();
            assert_eq!(snapshot.get(NodeId::new(1)).unwrap().height, 72.0);

            // Parent Row with AlignItems::Stretch supplies known.height = 90.0.
            let stretched_row = LayoutNode::container(
                NodeId::new(1),
                LayoutStyle {
                    width: Length::px(300.0),
                    height: Length::px(90.0),
                    align_items: AlignItems::Stretch,
                    ..LayoutStyle::row()
                },
                vec![LayoutNode::text_leaf(
                    NodeId::new(2),
                    LayoutStyle::default(),
                    TextMeasureSpec {
                        text: text.into(),
                        font_size: 16.0,
                        line_height: 20.0,
                        wrap: TextWrapMode::None,
                        max_lines,
                    },
                )],
            );
            let stretched_snap = engine
                .compute_with_text(&stretched_row, (300.0, 300.0), &mut fonts, 1.0)
                .unwrap();
            assert_eq!(stretched_snap.get(NodeId::new(2)).unwrap().height, 90.0);

            // Parent Row with AlignItems::Start does not stretch; measured max_lines height wins.
            let start_row = LayoutNode::container(
                NodeId::new(1),
                LayoutStyle {
                    width: Length::px(300.0),
                    height: Length::px(90.0),
                    align_items: AlignItems::Start,
                    ..LayoutStyle::row()
                },
                vec![LayoutNode::text_leaf(
                    NodeId::new(2),
                    LayoutStyle::default(),
                    TextMeasureSpec {
                        text: text.into(),
                        font_size: 16.0,
                        line_height: 20.0,
                        wrap: TextWrapMode::None,
                        max_lines,
                    },
                )],
            );
            let start_snap = engine
                .compute_with_text(&start_row, (300.0, 300.0), &mut fonts, 1.0)
                .unwrap();
            assert_eq!(
                start_snap.get(NodeId::new(2)).unwrap().height,
                unstretched_h
            );
        }
    }
}
