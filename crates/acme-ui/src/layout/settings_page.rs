//! SettingsPage component — a column of titled groups with label-widget rows.

use crate::WidgetNode;

/// A group of settings rows with a title.
pub struct SettingsGroup<M> {
    pub title: String,
    pub rows: Vec<SettingsRow<M>>,
}

/// A single settings row with a label and a widget.
pub struct SettingsRow<M> {
    pub label: String,
    pub widget: WidgetNode<M>,
}

/// Builder for a settings page.
pub struct SettingsPageBuilder<M> {
    pub groups: Vec<SettingsGroup<M>>,
}

/// Create a settings page builder.
pub fn settings_page<M: Clone + 'static>() -> SettingsPageBuilder<M> {
    SettingsPageBuilder { groups: vec![] }
}

impl<M: Clone> SettingsPageBuilder<M> {
    /// Add a settings group.
    pub fn group(mut self, group: SettingsGroup<M>) -> Self {
        self.groups.push(group);
        self
    }

    /// Build the widget node tree.
    ///
    /// Each group is a `Column` with a title `Label` followed by rows.
    /// Each row is a `Row` with a label and its widget.
    pub fn build(self) -> WidgetNode<M> {
        let mut outer = crate::column::<M>().gap(16.0);

        for group in self.groups {
            let mut group_col = crate::column::<M>().gap(4.0);

            // ROADMAP 226: the group title is a small muted heading, and each
            // row centres its items with the label taking the free room, so
            // the control sits at the end. The title looked like a row label,
            // and each control followed its label.
            use crate::style::{ColorToken, Styled};
            group_col = group_col.child(
                crate::label_builder::<M>(group.title)
                    .font_size(GROUP_TITLE_SIZE)
                    .text_color(ColorToken::MutedForeground)
                    .build(),
            );

            // Rows
            for row_item in group.rows {
                let row_node = crate::row::<M>()
                    .child(crate::label_builder::<M>(row_item.label).flex_1().build())
                    .child(row_item.widget)
                    .gap(8.0)
                    .items_center()
                    .build();
                group_col = group_col.child(row_node);
            }

            outer = outer.child(group_col.build());
        }

        outer.build()
    }
}

/// A group title's font size (ROADMAP 226).
const GROUP_TITLE_SIZE: f32 = 13.0;

impl<M: Clone + 'static> From<SettingsPageBuilder<M>> for WidgetNode<M> {
    fn from(b: SettingsPageBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{WidgetNode, label};
    use acmeui_core::NodeId;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn settings_page_has_non_zero_layout_rect() {
        let node: WidgetNode<Msg> = settings_page::<Msg>()
            .group(SettingsGroup {
                title: "General".into(),
                rows: vec![
                    SettingsRow {
                        label: "Name".into(),
                        widget: label("Alice"),
                    },
                    SettingsRow {
                        label: "Email".into(),
                        widget: label("alice@example.com"),
                    },
                ],
            })
            .into();
        let layout = node.to_layout(NodeId::new(1));
        // Outer column with 1 group
        assert_eq!(layout.children.len(), 1);
        // Group column: title + 2 rows = 3 children
        assert_eq!(layout.children[0].children.len(), 3);
    }

    /// ROADMAP 226: in a 400 px page the group title is a 13 px muted
    /// heading, and each row's control ends at the right edge, centred on
    /// its label.
    #[test]
    fn controls_sit_at_the_end_of_their_rows() {
        let context = acmeui_layout::WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 21.0,
            label_font_size: 13.0,
            control_height: 36.0,
            scale_factor: 1.0,
        };
        let mut fonts = acmeui_text::FontSystem::new();
        let root: WidgetNode<Msg> = crate::column::<Msg>()
            .width(400.0)
            .child(settings_page::<Msg>().group(SettingsGroup {
                title: "Privacy".into(),
                rows: vec![SettingsRow {
                    label: "Share usage data".into(),
                    widget: crate::button::<Msg>("share", "Off").into(),
                }],
            }))
            .build();
        let group = &root.children()[0].children()[0];
        let WidgetNode::Label(title) = &group.children()[0] else {
            panic!("expected the group title");
        };
        assert_eq!(title.font_size, Some(13.0));
        assert_eq!(
            title.style.text_color,
            Some(crate::style::ColorToken::MutedForeground)
        );
        let layout = root.to_layout_with_context(NodeId::new(1), &context);
        let snapshot = acmeui_layout::LayoutEngine::new()
            .compute_with_text(&layout, (400.0, 400.0), &mut fonts, 1.0)
            .unwrap();
        let row = &layout.children[0].children[0].children[1];
        let text = snapshot.get(row.children[0].id).unwrap();
        let control = snapshot.get(row.children[1].id).unwrap();
        assert!(
            (control.x + control.width - 400.0).abs() < 1.0,
            "{control:?}"
        );
        let middle = |r: &acmeui_layout::LayoutRect| r.y + r.height / 2.0;
        assert!(
            (middle(text) - middle(control)).abs() < 1.0,
            "{text:?} {control:?}"
        );
        assert!(text.height < control.height, "the label is not stretched");
    }

    #[test]
    fn settings_page_multiple_groups() {
        let node: WidgetNode<Msg> = settings_page::<Msg>()
            .group(SettingsGroup {
                title: "Profile".into(),
                rows: vec![SettingsRow {
                    label: "Name".into(),
                    widget: label("Bob"),
                }],
            })
            .group(SettingsGroup {
                title: "Notifications".into(),
                rows: vec![],
            })
            .into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.children.len(), 2);
    }

    #[test]
    fn settings_page_empty() {
        let node: WidgetNode<Msg> = settings_page::<Msg>().build();
        let layout = node.to_layout(NodeId::new(1));
        assert!(layout.children.is_empty());
    }
}
