//! Timeline component — vertical timeline of events with markers.
//!
//! Each item renders as a Row with a dot marker in its kind's colour on the
//! left and a Column of title, description, and timestamp on the right.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;
use std::marker::PhantomData;

/// Kind of timeline item marker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimelineItemKind {
    Default,
    Success,
    Warning,
    Danger,
    Info,
}

/// A single timeline event.
#[derive(Clone, Debug)]
pub struct TimelineItem {
    pub kind: TimelineItemKind,
    pub title: String,
    pub description: Option<String>,
    pub timestamp: Option<String>,
}

/// Builder for a Timeline component.
pub struct TimelineBuilder<M> {
    pub id: WidgetKey,
    pub items: Vec<TimelineItem>,
    pub reverse: bool,
    pub phantom: PhantomData<M>,
}

/// Create a new Timeline builder.
pub fn timeline<M: Clone + 'static>(id: impl Into<WidgetKey>) -> TimelineBuilder<M> {
    TimelineBuilder {
        id: id.into(),
        items: vec![],
        reverse: false,
        phantom: PhantomData,
    }
}

/// Create a timeline event item.
pub fn timeline_item(title: impl Into<String>, kind: TimelineItemKind) -> TimelineItem {
    TimelineItem {
        kind,
        title: title.into(),
        description: None,
        timestamp: None,
    }
}

impl TimelineItem {
    /// Set the optional description text.
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Set the optional timestamp text.
    pub fn timestamp(mut self, value: impl Into<String>) -> Self {
        self.timestamp = Some(value.into());
        self
    }
}

impl<M: Clone + 'static> TimelineBuilder<M> {
    /// Add a single timeline item.
    pub fn item(mut self, item: TimelineItem) -> Self {
        self.items.push(item);
        self
    }

    /// Set all items at once.
    pub fn items(mut self, items: Vec<TimelineItem>) -> Self {
        self.items = items;
        self
    }

    /// Reverse the display order of items.
    pub fn reverse(mut self, value: bool) -> Self {
        self.reverse = value;
        self
    }
}

/// Map a TimelineItemKind to the appropriate CardVariant.
/// The marker dot's colour for each kind (ROADMAP 213). Kinds mapped to
/// card variants before, so Success and Danger both drew a blue focus-like
/// border and no marker showed its kind.
fn kind_to_token(kind: TimelineItemKind) -> crate::style::ColorToken {
    use crate::style::ColorToken;
    match kind {
        TimelineItemKind::Default => ColorToken::MutedForeground,
        TimelineItemKind::Success => ColorToken::Success,
        TimelineItemKind::Warning => ColorToken::Warning,
        TimelineItemKind::Danger => ColorToken::Danger,
        TimelineItemKind::Info => ColorToken::Info,
    }
}

/// Render a single timeline item as a Row.
fn render_item<M: Clone + 'static>(_index: usize, item: &TimelineItem) -> WidgetNode<M> {
    let mut right = column::<M>().gap(2.0).child(label::<M>(item.title.clone()));

    // ROADMAP 213: the description and timestamp are muted.
    let muted = |text: &String| {
        crate::style::Styled::text_color(
            label_builder::<M>(text.clone()),
            crate::style::ColorToken::MutedForeground,
        )
        .build()
    };
    if let Some(desc) = &item.description {
        right = right.child(muted(desc));
    }
    if let Some(ts) = &item.timestamp {
        right = right.child(muted(ts));
    }

    row::<M>()
        .gap(8.0)
        .child(
            // ROADMAP 213: a plain padded column, so the marker draws only its
            // dot; the 6 px padding keeps the dot on the title's first line.
            column::<M>()
                .padding(6.0)
                // ROADMAP 146: a drawn bullet, not a "●" glyph.
                .child(crate::dot_mark::dot_mark::<M>(
                    crate::dot_mark::DotFill::Solid,
                    8.0,
                    kind_to_token(item.kind),
                ))
                .build(),
        )
        .child(right)
        .build()
}

impl<M: Clone + 'static> From<TimelineBuilder<M>> for WidgetNode<M> {
    fn from(b: TimelineBuilder<M>) -> Self {
        let mut col = column::<M>().gap(8.0);

        let items: Vec<&TimelineItem> = if b.reverse {
            let mut rev: Vec<&TimelineItem> = b.items.iter().collect();
            rev.reverse();
            rev
        } else {
            b.items.iter().collect()
        };

        for (i, item) in items.into_iter().enumerate() {
            col = col.child(render_item::<M>(i, item));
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
    fn timeline_builder_defaults() {
        let tl = timeline::<TestMsg>("tl");
        assert!(tl.items.is_empty());
        assert!(!tl.reverse);
    }

    #[test]
    fn timeline_renders_column() {
        let node: WidgetNode<TestMsg> = timeline("tl")
            .item(timeline_item("Event 1", TimelineItemKind::Default))
            .item(timeline_item("Event 2", TimelineItemKind::Success))
            .into();
        let WidgetNode::Column(col) = &node else {
            panic!("expected Column");
        };
        assert_eq!(col.children.len(), 2);
    }

    #[test]
    fn timeline_with_description_and_timestamp() {
        let node: WidgetNode<TestMsg> = timeline("tl")
            .item(
                timeline_item("Release", TimelineItemKind::Info)
                    .description("v2.0 deployed")
                    .timestamp("2025-06-01"),
            )
            .into();
        let WidgetNode::Column(col) = &node else {
            panic!("expected Column");
        };
        // Each item is a Row with Card + inner Column
        let WidgetNode::Row(row) = &col.children[0] else {
            panic!("expected Row");
        };
        assert_eq!(row.children.len(), 2); // marker + content column
    }

    #[test]
    fn timeline_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = timeline("tl")
            .item(timeline_item("A", TimelineItemKind::Default))
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.style.kind, LayoutKind::Column);
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn timeline_reverse_order() {
        let tl = timeline::<TestMsg>("tl")
            .item(timeline_item("First", TimelineItemKind::Default))
            .item(timeline_item("Second", TimelineItemKind::Success))
            .reverse(true);
        assert!(tl.reverse);
        assert_eq!(tl.items.len(), 2);
    }

    /// ROADMAP 146: each item's bullet is a drawn disc, not a "●" glyph.
    #[test]
    fn timeline_bullets_are_drawn_discs() {
        // ROADMAP 213: each disc takes its kind's colour, in a plain column.
        let colors = acmeui_theme::Theme::light().colors;
        let kinds = [
            (TimelineItemKind::Default, colors.muted_foreground),
            (TimelineItemKind::Success, colors.success),
            (TimelineItemKind::Warning, colors.warning),
            (TimelineItemKind::Danger, colors.danger),
            (TimelineItemKind::Info, colors.info),
        ];
        let mut b = timeline("t");
        for (kind, _) in kinds {
            b = b.item(timeline_item("Step", kind));
        }
        let node: WidgetNode<()> = b.into();
        for (item, (kind, color)) in node.children().iter().zip(kinds) {
            let WidgetNode::Column(bullet) = &item.children()[0] else {
                panic!("expected the bullet column");
            };
            assert_eq!(bullet.padding, acmeui_layout::Edges::all(6.0), "{kind:?}");
            assert_eq!(
                crate::dot_mark::dot_fill(&bullet.children[0]),
                Some((
                    crate::dot_mark::DotFill::Solid,
                    acmeui_widgets::painter_bridge::theme_color(color)
                )),
                "{kind:?}"
            );
        }
    }

    /// ROADMAP 213: the title is plain; the description and timestamp muted.
    #[test]
    fn descriptions_and_timestamps_are_muted() {
        use crate::style::ColorToken;
        let node: WidgetNode<()> = timeline("t")
            .item(
                timeline_item("Shipped", TimelineItemKind::Info)
                    .description("On its way")
                    .timestamp("09:00"),
            )
            .into();
        let WidgetNode::Column(text) = &node.children()[0].children()[1] else {
            panic!("expected the text column");
        };
        let ink: Vec<_> = text
            .children
            .iter()
            .map(|n| match n {
                WidgetNode::Label(l) => l.style.text_color,
                other => panic!("expected a label, got {other:?}"),
            })
            .collect();
        assert_eq!(
            ink,
            [
                None,
                Some(ColorToken::MutedForeground),
                Some(ColorToken::MutedForeground)
            ]
        );
    }
}
