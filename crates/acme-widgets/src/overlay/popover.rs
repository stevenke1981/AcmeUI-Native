use crate::WidgetNode;
use acmeui_core::WidgetKey;

// Only a submenu constructed here owns the suffix on its anchor.
struct SubmenuScope;
const SUBMENU_INDICATOR: &str = "  ▸";

/// Popover placement relative to anchor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PopoverPlacement {
    Bottom,
    Top,
    Left,
    Right,
}

/// A popover attached to an anchor element.
#[derive(Clone, Debug, PartialEq)]
pub struct Popover<M> {
    pub key: WidgetKey,
    /// First element is anchor, second is content.
    pub children: Vec<WidgetNode<M>>,
    pub open: bool,
    pub placement: PopoverPlacement,
}

/// Create a popover builder.
pub fn popover<M>(key: impl Into<WidgetKey>, anchor: impl Into<WidgetNode<M>>) -> Popover<M> {
    Popover {
        key: key.into(),
        children: vec![anchor.into()],
        open: false,
        placement: PopoverPlacement::Bottom,
    }
}

impl<M> Popover<M> {
    /// Create a right-hand submenu for a Button or Label row. Its anchor
    /// paints a trailing indicator in both states. Add content and call
    /// `open(true)` when the host selects this parent.
    pub fn submenu(key: impl Into<WidgetKey>, mut anchor: WidgetNode<M>) -> Self {
        match &mut anchor {
            WidgetNode::Button(b) => b.label.push_str(SUBMENU_INDICATOR),
            WidgetNode::Label(l) => {
                l.text.push_str(SUBMENU_INDICATOR);
                l.cached = None;
            }
            _ => {}
        }
        popover(key.into().scoped::<SubmenuScope>(), anchor).placement(PopoverPlacement::Right)
    }

    /// The submenu anchor's accessible name, including any glyphs supplied
    /// by the caller. Ordinary popovers have no submenu name override.
    pub fn submenu_label(&self) -> Option<&str> {
        if !self.key.is_scoped_to::<SubmenuScope>() {
            return None;
        }
        match self.children.first()? {
            WidgetNode::Button(b) => b.label.strip_suffix(SUBMENU_INDICATOR),
            WidgetNode::Label(l) => l.text.strip_suffix(SUBMENU_INDICATOR),
            _ => None,
        }
    }

    pub fn content(mut self, content: impl Into<WidgetNode<M>>) -> Self {
        self.children.push(content.into());
        self
    }
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }
    pub fn placement(mut self, value: PopoverPlacement) -> Self {
        self.placement = value;
        self
    }
    /// Resolve open content for a custom painter using the same logical
    /// geometry as the widget paint and hit bridges. Node IDs in the returned
    /// snapshot are local to this detached layout.
    pub fn overlay_layout(
        &self,
        anchor: &acmeui_layout::LayoutNode,
        snapshot: &acmeui_layout::LayoutSnapshot,
        context: &acmeui_layout::WidgetLayoutContext,
    ) -> Option<(acmeui_layout::LayoutNode, acmeui_layout::LayoutSnapshot)> {
        let mut next = crate::painter_bridge::OVERLAY_SYNTHETIC_BASE;
        crate::painter_bridge::resolve_popover_overlay(self, anchor, snapshot, context, &mut next)
            .map(|(_, layout, snapshot)| (layout, snapshot))
    }

    pub fn build(self) -> WidgetNode<M> {
        WidgetNode::Popover(self)
    }
}

impl<M> From<Popover<M>> for WidgetNode<M> {
    fn from(value: Popover<M>) -> Self {
        WidgetNode::Popover(value)
    }
}
