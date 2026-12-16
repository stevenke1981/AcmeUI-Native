//! Pagination component — prev / page labels / next controls.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// Builder for pagination controls.
pub struct PaginationBuilder<M> {
    pub id: WidgetKey,
    pub current: usize,
    pub total: usize,
    pub size: crate::ControlSize,
    pub show_first_last: bool,
    pub on_page_change: Option<M>,
}

/// Create a pagination builder.
pub fn pagination<M: Clone + 'static>(id: impl Into<WidgetKey>) -> PaginationBuilder<M> {
    PaginationBuilder {
        id: id.into(),
        current: 1,
        total: 1,
        size: crate::ControlSize::Md,
        show_first_last: false,
        on_page_change: None,
    }
}

impl<M: Clone> PaginationBuilder<M> {
    /// Set the current page (1-indexed).
    pub fn current(mut self, page: usize) -> Self {
        self.current = page;
        self
    }

    /// Set the total number of pages.
    pub fn total(mut self, n: usize) -> Self {
        self.total = n.max(1);
        self
    }

    /// Set the pagination control size.
    pub fn size(mut self, value: crate::ControlSize) -> Self {
        self.size = value;
        self
    }

    /// Show or hide the first / last page buttons.
    pub fn show_first_last(mut self, value: bool) -> Self {
        self.show_first_last = value;
        self
    }

    /// Set the message fired on page change.
    pub fn on_page_change(mut self, msg: M) -> Self {
        self.on_page_change = Some(msg);
        self
    }

    /// Build the widget node tree.
    pub fn build(self) -> WidgetNode<M> {
        let id_prefix = self.id.as_str().to_string();
        // ROADMAP 203: centred, so the page numbers sit level with the
        // arrow buttons; they sat at the row's top. The 8 px gap keeps the
        // numbers apart; at 4 px they ran together.
        let mut row = crate::style::Styled::items_center(crate::row::<M>().gap(8.0));

        // First page button
        if self.show_first_last {
            let first_key = format!("{id_prefix}_first");
            let first_disabled = self.current <= 1;
            if let Some(ref msg) = self.on_page_change {
                let mut b =
                    crate::button(first_key.as_str(), "«").with_accessible_name("First page");
                if first_disabled {
                    b = b.disabled(true);
                }
                row = row.child(b.on_click(msg.clone()));
            } else {
                row = row.child(
                    crate::button(first_key.as_str(), "«")
                        .with_accessible_name("First page")
                        .disabled(first_disabled),
                );
            }
        }

        // Previous button. ROADMAP 149: the arrows draw Chevron icons, not
        // "◂" / "▸" glyphs.
        let prev_key = format!("{id_prefix}_prev");
        let prev_disabled = self.current <= 1;
        if let Some(ref msg) = self.on_page_change {
            let mut b = crate::button(prev_key.as_str(), "")
                .leading_icon(acmeui_widgets::IconName::ChevronLeft)
                .with_accessible_name("Previous page");
            if prev_disabled {
                b = b.disabled(true);
            }
            row = row.child(b.on_click(msg.clone()));
        } else {
            row = row.child(
                crate::button(prev_key.as_str(), "")
                    .leading_icon(acmeui_widgets::IconName::ChevronLeft)
                    .with_accessible_name("Previous page")
                    .disabled(prev_disabled),
            );
        }

        // Page labels. ROADMAP 203: the current page is in the primary token
        // and reports current; it read "[3]".
        for p in 1..=self.total {
            let page = crate::label_builder::<M>(p.to_string());
            row = row.child(if p == self.current {
                use crate::style::{AccessCurrent, ColorToken, Styled};
                page.text_color(ColorToken::Primary)
                    .access_current(AccessCurrent::Page)
                    .build()
            } else {
                page.build()
            });
        }

        // Next button
        let next_key = format!("{id_prefix}_next");
        let next_disabled = self.current >= self.total;
        if let Some(ref msg) = self.on_page_change {
            let mut b = crate::button(next_key.as_str(), "")
                .leading_icon(acmeui_widgets::IconName::ChevronRight)
                .with_accessible_name("Next page");
            if next_disabled {
                b = b.disabled(true);
            }
            row = row.child(b.on_click(msg.clone()));
        } else {
            row = row.child(
                crate::button(next_key.as_str(), "")
                    .leading_icon(acmeui_widgets::IconName::ChevronRight)
                    .with_accessible_name("Next page")
                    .disabled(next_disabled),
            );
        }

        // Last page button
        if self.show_first_last {
            let last_key = format!("{id_prefix}_last");
            let last_disabled = self.current >= self.total;
            if let Some(ref msg) = self.on_page_change {
                let mut b = crate::button(last_key.as_str(), "»").with_accessible_name("Last page");
                if last_disabled {
                    b = b.disabled(true);
                }
                row = row.child(b.on_click(msg.clone()));
            } else {
                row = row.child(
                    crate::button(last_key.as_str(), "»")
                        .with_accessible_name("Last page")
                        .disabled(last_disabled),
                );
            }
        }

        row.build()
    }
}

impl<M: Clone + 'static> From<PaginationBuilder<M>> for WidgetNode<M> {
    fn from(b: PaginationBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WidgetNode;
    use acmeui_core::NodeId;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        ChangePage,
    }

    /// ROADMAP 203: the current page is a plain number in the primary token
    /// that reports current, and the row centres its children.
    #[test]
    fn the_current_page_is_primary_and_reports_current() {
        use crate::style::{AccessCurrent, ColorToken};
        let node: WidgetNode<Msg> = pagination::<Msg>("p").current(2).total(3).build();
        let WidgetNode::Row(row) = &node else {
            panic!("expected a row");
        };
        assert_eq!(row.style.align_items, Some(crate::AlignItems::Center));
        assert_eq!(row.gap, 8.0);
        let pages: Vec<_> = row
            .children
            .iter()
            .filter_map(|n| match n {
                WidgetNode::Label(l) => Some((
                    l.text.as_str(),
                    l.style.text_color,
                    l.style.access.as_ref().and_then(|a| a.current),
                )),
                _ => None,
            })
            .collect();
        assert_eq!(
            pages,
            [
                ("1", None, None),
                ("2", Some(ColorToken::Primary), Some(AccessCurrent::Page)),
                ("3", None, None),
            ]
        );
    }

    #[test]
    fn pagination_has_non_zero_layout_rect() {
        let node: WidgetNode<Msg> = pagination::<Msg>("pages")
            .current(2)
            .total(5)
            .on_page_change(Msg::ChangePage)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        // Row: prev + 5 page labels + next = 7 children
        assert_eq!(layout.children.len(), 7);
    }

    #[test]
    fn pagination_single_page() {
        let node: WidgetNode<Msg> = pagination::<Msg>("p").current(1).total(1).into();
        let layout = node.to_layout(NodeId::new(1));
        assert_eq!(layout.children.len(), 3); // prev + 1 label + next
    }

    #[test]
    fn pagination_key_is_stored() {
        let b = pagination::<Msg>("my-paginator");
        assert_eq!(b.id.as_str(), "my-paginator");
    }

    /// ROADMAP 149: the page arrows draw Chevron icons and keep their
    /// names, with or without a handler.
    #[test]
    fn the_page_arrows_draw_chevron_icons() {
        fn buttons<M>(
            n: &WidgetNode<M>,
            out: &mut Vec<(String, Option<acmeui_widgets::IconName>, Option<String>)>,
        ) {
            if let WidgetNode::Button(b) = n {
                out.push((
                    b.label.clone(),
                    b.leading_icon,
                    b.accessible_name().map(str::to_string),
                ));
            }
            n.children().iter().for_each(|c| buttons(c, out));
        }
        use acmeui_widgets::IconName::{ChevronLeft, ChevronRight};
        let expected = [
            (
                String::new(),
                Some(ChevronLeft),
                Some("Previous page".into()),
            ),
            (String::new(), Some(ChevronRight), Some("Next page".into())),
        ];
        let wired: WidgetNode<Msg> = pagination::<Msg>("p")
            .current(2)
            .total(3)
            .on_page_change(Msg::ChangePage)
            .into();
        let plain: WidgetNode<Msg> = pagination::<Msg>("p").current(2).total(3).into();
        for node in [wired, plain] {
            let mut found = Vec::new();
            buttons(&node, &mut found);
            assert_eq!(found, expected);
        }
    }
}
