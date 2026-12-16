//! Accordion component — collapsible sections with title Button and content.

use crate::WidgetNode;

/// A single accordion section.
pub struct AccordionSection<M> {
    pub title: String,
    pub open: bool,
    pub content: WidgetNode<M>,
}

impl<M> AccordionSection<M> {
    /// Create a new accordion section.
    pub fn new(title: impl Into<String>, content: WidgetNode<M>) -> Self {
        Self {
            title: title.into(),
            open: false,
            content,
        }
    }

    /// Set the section to be open by default.
    pub fn open(mut self) -> Self {
        self.open = true;
        self
    }
}

/// Builder for an accordion widget.
pub struct AccordionBuilder<M> {
    pub sections: Vec<AccordionSection<M>>,
    /// The accordion id (ROADMAP 127); see [`AccordionBuilder::id`].
    pub id: Option<acmeui_core::WidgetKey>,
    /// Builds the message a section's title sends, from the section's index
    /// (ROADMAP 215); see [`AccordionBuilder::on_toggle`].
    pub on_toggle: Option<fn(usize) -> M>,
}

/// Create an accordion builder.
pub fn accordion<M>() -> AccordionBuilder<M> {
    AccordionBuilder {
        sections: vec![],
        id: None,
        on_toggle: None,
    }
}

impl<M: Clone + 'static> AccordionBuilder<M> {
    /// Add a section to the accordion.
    pub fn section(mut self, section: AccordionSection<M>) -> Self {
        self.sections.push(section);
        self
    }

    /// Give the accordion an id (ROADMAP 127). The column takes it as its
    /// key and the titles are keyed `{id}_title_{index}`, so two accordions
    /// on one page keep apart. Without it, titles keep `accordion-title-{index}`.
    pub fn id(mut self, id: impl Into<acmeui_core::WidgetKey>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Each section's title sends `toggle(index)` when clicked (ROADMAP 215).
    /// The host flips that section's `open`; without it the titles send
    /// nothing.
    pub fn on_toggle(mut self, toggle: fn(usize) -> M) -> Self {
        self.on_toggle = Some(toggle);
        self
    }

    /// Build the accordion widget.
    pub fn build(self) -> WidgetNode<M> {
        use crate::style::Styled;
        let mut col = crate::column().gap(0.0);
        if let Some(id) = &self.id {
            col = col.key(id.clone());
        }
        // Each title gets its own key: one shared key gave every section the
        // same retained identity.
        for (index, section) in self.sections.into_iter().enumerate() {
            let key = match &self.id {
                Some(id) => format!("{}_title_{index}", id.as_str()),
                None => format!("accordion-title-{index}"),
            };
            // ROADMAP 127: each title reports whether its section is expanded.
            // ROADMAP 178: a chevron shows the state, as collapsible's: down
            // when open, right when closed; the open content is inset by 8.
            let chevron = if section.open {
                acmeui_widgets::IconName::ChevronDown
            } else {
                acmeui_widgets::IconName::ChevronRight
            };
            // ROADMAP 216: the title starts at the left edge, as a
            // collapsible's header; it was centred in the full-width button.
            let title_btn = acmeui_widgets::style::Styled::text_align(
                crate::button(key, &section.title)
                    .leading_icon(chevron)
                    .access_expanded(section.open),
                acmeui_widgets::style::TextAlign::Left,
            );
            col = col.child(match self.on_toggle {
                Some(toggle) => title_btn.on_click(toggle(index)),
                None => title_btn.into(),
            });
            if section.open {
                col = col.child(
                    crate::column::<M>()
                        .padding(8.0)
                        .child(section.content)
                        .build(),
                );
            }
        }
        col.build()
    }
}

impl<M: Clone + 'static> From<AccordionBuilder<M>> for WidgetNode<M> {
    fn from(b: AccordionBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_button<'a, N>(
        node: &'a WidgetNode<N>,
        key: &str,
    ) -> Option<&'a acmeui_widgets::Button<N>> {
        if let WidgetNode::Button(b) = node
            && b.key.as_str() == key
        {
            return Some(b);
        }
        node.children().iter().find_map(|c| find_button(c, key))
    }

    /// ROADMAP 215: each title sends `on_toggle(index)`; without it the
    /// titles send nothing.
    #[test]
    fn on_toggle_titles_send_their_section_index() {
        let build = |toggle: Option<fn(usize) -> String>| -> WidgetNode<String> {
            let mut b = accordion::<String>()
                .id("faq")
                .section(AccordionSection::new("A", label("a")).open())
                .section(AccordionSection::new("B", label("b")))
                .section(AccordionSection::new("C", label("c")));
            if let Some(toggle) = toggle {
                b = b.on_toggle(toggle);
            }
            b.build()
        };
        let node = build(Some(|index| format!("toggle {index}")));
        for index in 0..3 {
            let title = find_button(&node, &format!("faq_title_{index}")).expect("title");
            assert_eq!(title.activate(), Some(&format!("toggle {index}")));
        }
        let node = build(None);
        for index in 0..3 {
            let title = find_button(&node, &format!("faq_title_{index}")).expect("title");
            assert_eq!(title.activate(), None);
            // ROADMAP 216: titles start at the left edge.
            assert_eq!(
                title.style.text_align,
                Some(acmeui_widgets::style::TextAlign::Left)
            );
        }
    }
    use crate::*;
    use acmeui_core::NodeId;
    use acmeui_layout::{LayoutEngine, WidgetLayoutContext};

    fn test_context() -> WidgetLayoutContext {
        WidgetLayoutContext {
            body_font_size: 16.0,
            body_line_height: 22.0,
            label_font_size: 14.0,
            control_height: 32.0,
            scale_factor: 1.0,
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn accordion_has_non_zero_layout_rect() {
        let content = crate::label("Details go here");
        let section = AccordionSection::new("Section 1", content).open();
        let node: WidgetNode<TestMsg> = accordion().section(section).build();
        let ctx = test_context();
        let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
        let mut fonts = acmeui_text::FontSystem::new();
        let snapshot = LayoutEngine::new()
            .compute_with_text(&layout, (800.0, 600.0), &mut fonts, 1.0)
            .unwrap();
        let rect = snapshot.get(NodeId::new(1)).unwrap();
        assert!(rect.width > 0.0, "accordion width should be > 0");
        assert!(rect.height > 0.0, "accordion height should be > 0");
    }

    #[test]
    fn accordion_displays_label_text() {
        let content = crate::label("Details go here");
        let section = AccordionSection::new("Section 1", content).open();
        let node: WidgetNode<TestMsg> = accordion().section(section).build();
        let WidgetNode::Column(c) = &node else {
            panic!("expected Column variant");
        };
        // Title button + open content = 2 children
        assert_eq!(c.children.len(), 2);
    }

    #[test]
    fn accordion_closed_section_hides_content() {
        let content = crate::label("Hidden content");
        let section = AccordionSection::new("Section 1", content);
        let node: WidgetNode<TestMsg> = accordion().section(section).build();
        let WidgetNode::Column(c) = &node else {
            panic!("expected Column variant");
        };
        // Only the title button, content is hidden
        assert_eq!(c.children.len(), 1);
    }

    /// ROADMAP 115: section titles carry distinct keys.
    #[test]
    fn section_titles_have_distinct_keys() {
        #[derive(Clone, Debug, PartialEq)]
        enum Msg {}
        let node: WidgetNode<Msg> = accordion()
            .section(AccordionSection::new("A", label("a")).open())
            .section(AccordionSection::new("B", label("b")))
            .section(AccordionSection::new("C", label("c")))
            .build();
        let keys: Vec<&str> = node
            .children()
            .iter()
            .filter_map(|child| child.key().map(|key| key.as_str()))
            .collect();
        assert_eq!(
            keys,
            [
                "accordion-title-0",
                "accordion-title-1",
                "accordion-title-2"
            ]
        );
    }

    #[test]
    fn an_id_keys_the_accordion_and_its_titles() {
        let node: WidgetNode<()> = accordion()
            .id("faq")
            .section(AccordionSection::new("A", label("a")).open())
            .section(AccordionSection::new("B", label("b")))
            .build();
        assert_eq!(node.key().map(|key| key.as_str()), Some("faq"));
        let keys: Vec<&str> = node
            .children()
            .iter()
            .filter_map(|child| child.key().map(|key| key.as_str()))
            .collect();
        assert_eq!(keys, ["faq_title_0", "faq_title_1"]);
    }

    #[test]
    fn each_title_reports_whether_its_section_is_expanded() {
        let node: WidgetNode<()> = accordion()
            .section(AccordionSection::new("A", label("a")).open())
            .section(AccordionSection::new("B", label("b")))
            .build();
        let expanded: Vec<Option<bool>> = node
            .children()
            .iter()
            .filter(|child| matches!(child, WidgetNode::Button(_)))
            .map(|child| child.access_state().and_then(|state| state.expanded))
            .collect();
        assert_eq!(expanded, [Some(true), Some(false)]);
    }

    /// ROADMAP 178: the title's chevron points down when open and right when
    /// closed; the open content sits in an 8 px inset.
    #[test]
    fn titles_show_a_chevron_and_open_content_is_inset() {
        let node: WidgetNode<TestMsg> = accordion()
            .section(AccordionSection::new("Open", crate::label("Body")).open())
            .section(AccordionSection::new("Closed", crate::label("Hidden")))
            .build();
        let kids = node.children();
        let chevron = |i: usize| match &kids[i] {
            WidgetNode::Button(b) => b.leading_icon,
            _ => panic!("expected a title button"),
        };
        assert_eq!(chevron(0), Some(acmeui_widgets::IconName::ChevronDown));
        assert_eq!(chevron(2), Some(acmeui_widgets::IconName::ChevronRight));
        let WidgetNode::Column(inset) = &kids[1] else {
            panic!("expected the content inset");
        };
        assert_eq!(inset.padding, acmeui_layout::Edges::all(8.0));
        assert!(matches!(&inset.children[0], WidgetNode::Label(l) if l.text == "Body"));
    }
}
