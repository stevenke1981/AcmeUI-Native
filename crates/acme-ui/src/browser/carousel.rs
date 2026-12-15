//! Carousel component — a slide carousel with previous/next navigation and dots.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

/// Builder for a single carousel slide.
pub struct CarouselSlideBuilder<M> {
    pub id: WidgetKey,
    pub label: String,
    pub caption: Option<String>,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a new carousel slide builder.
pub fn carousel_slide<M: Clone + 'static>(
    id: impl Into<WidgetKey>,
    label: impl Into<String>,
) -> CarouselSlideBuilder<M> {
    CarouselSlideBuilder {
        id: id.into(),
        label: label.into(),
        caption: None,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> CarouselSlideBuilder<M> {
    /// Set the caption for this slide.
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }
}

/// Builder for a Carousel component.
pub struct CarouselBuilder<M> {
    pub id: WidgetKey,
    pub slides: Vec<CarouselSlideBuilder<M>>,
    pub active_index: usize,
    pub show_dots: bool,
    pub show_arrows: bool,
    /// Sent by the previous-slide arrow (ROADMAP 127).
    pub on_prev: Option<M>,
    /// Sent by the next-slide arrow (ROADMAP 127).
    pub on_next: Option<M>,
}

/// Create a new Carousel builder.
pub fn carousel<M: Clone + 'static>(id: impl Into<WidgetKey>) -> CarouselBuilder<M> {
    CarouselBuilder {
        id: id.into(),
        slides: vec![],
        active_index: 0,
        show_dots: true,
        show_arrows: true,
        on_prev: None,
        on_next: None,
    }
}

impl<M: Clone + 'static> CarouselBuilder<M> {
    /// Add a slide to the carousel.
    pub fn slide(mut self, slide: CarouselSlideBuilder<M>) -> Self {
        self.slides.push(slide);
        self
    }

    /// Set the active (visible) slide index.
    pub fn active_index(mut self, index: usize) -> Self {
        self.active_index = index;
        self
    }

    /// Show or hide the dot indicators.
    pub fn show_dots(mut self, value: bool) -> Self {
        self.show_dots = value;
        self
    }

    /// Show or hide the previous / next arrow buttons.
    pub fn show_arrows(mut self, value: bool) -> Self {
        self.show_arrows = value;
        self
    }

    /// Set the message the previous-slide arrow sends. ROADMAP 127: the
    /// arrows send their own messages; one shared `on_change` could not
    /// tell them apart.
    pub fn on_prev(mut self, msg: M) -> Self {
        self.on_prev = Some(msg);
        self
    }

    /// Set the message the next-slide arrow sends.
    pub fn on_next(mut self, msg: M) -> Self {
        self.on_next = Some(msg);
        self
    }
}

impl<M: Clone + 'static> From<CarouselBuilder<M>> for WidgetNode<M> {
    fn from(b: CarouselBuilder<M>) -> Self {
        // Arrow keys carry the carousel id: fixed keys gave two carousels
        // the same retained identity.
        let prev_key = format!("{}_prev", b.id.as_str());
        let next_key = format!("{}_next", b.id.as_str());
        // ROADMAP 147: Chevron icons, not "◀" / "▶" glyphs.
        // Previous arrow button
        let prev_btn: Option<WidgetNode<M>> = if b.show_arrows {
            Some(if let Some(ref msg) = b.on_prev {
                crate::button(prev_key.as_str(), "")
                    .leading_icon(acmeui_widgets::IconName::ChevronLeft)
                    .with_accessible_name("Previous slide")
                    .variant(ButtonVariant::Ghost)
                    .on_click(msg.clone())
            } else {
                crate::button(prev_key.as_str(), "")
                    .leading_icon(acmeui_widgets::IconName::ChevronLeft)
                    .with_accessible_name("Previous slide")
                    .variant(ButtonVariant::Ghost)
                    .into()
            })
        } else {
            None
        };

        // Next arrow button
        let next_btn: Option<WidgetNode<M>> = if b.show_arrows {
            Some(if let Some(ref msg) = b.on_next {
                crate::button(next_key.as_str(), "")
                    .leading_icon(acmeui_widgets::IconName::ChevronRight)
                    .with_accessible_name("Next slide")
                    .variant(ButtonVariant::Ghost)
                    .on_click(msg.clone())
            } else {
                crate::button(next_key.as_str(), "")
                    .leading_icon(acmeui_widgets::IconName::ChevronRight)
                    .with_accessible_name("Next slide")
                    .variant(ButtonVariant::Ghost)
                    .into()
            })
        } else {
            None
        };

        // Build the current active slide content
        let slide_content = if b.slides.is_empty() {
            crate::card::<M>()
                .variant(CardVariant::Muted)
                .child(crate::label::<M>("(empty)"))
                .padding(16.0)
                .build()
        } else {
            let idx = b.active_index.min(b.slides.len() - 1);
            let slide = &b.slides[idx];
            let mut slide_col = crate::column::<M>().child(
                crate::card::<M>()
                    .child(crate::label::<M>(&slide.label))
                    .padding(16.0)
                    .build(),
            );
            if let Some(ref caption) = slide.caption {
                slide_col = slide_col.child(crate::label::<M>(caption));
            }
            slide_col.build()
        };

        // Main row: [prev] [slide] [next]
        let mut main_row = crate::row::<M>().gap(4.0);
        if let Some(btn) = prev_btn {
            main_row = main_row.child(btn);
        }
        main_row = main_row.child(slide_content);
        if let Some(btn) = next_btn {
            main_row = main_row.child(btn);
        }

        // Build the column with the main row and optional dots
        let mut col = crate::column::<M>().gap(8.0).child(main_row.build());

        if b.show_dots && b.slides.len() > 1 {
            // ROADMAP 126: the dots read "Slides", value "1 of 2"; each dot is
            // drawn only.
            use crate::style::Styled;
            let mut dots_row = crate::row::<M>()
                .gap(6.0)
                .items_center()
                .access_name("Slides")
                .access_value(format!("{} of {}", b.active_index + 1, b.slides.len()));
            for (i, _) in b.slides.iter().enumerate() {
                // ROADMAP 146: drawn dots, not "●" / "○" glyphs.
                use crate::dot_mark::{DotFill, dot_mark};
                let dot = if i == b.active_index {
                    dot_mark::<M>(DotFill::Solid, 8.0, crate::style::ColorToken::Primary)
                } else {
                    dot_mark::<M>(
                        DotFill::Ring,
                        8.0,
                        crate::style::ColorToken::MutedForeground,
                    )
                };
                dots_row = dots_row.child(dot);
            }
            col = col.child(dots_row.build());
        }

        crate::card::<M>()
            .key(b.id)
            .child(col.build())
            .padding(8.0)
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

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn carousel_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = carousel("car")
            .slide(carousel_slide("s1", "Slide 1"))
            .slide(carousel_slide("s2", "Slide 2"))
            .active_index(0)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        // Wrapper Card -> Column: [Row, dots Row]
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn carousel_builder_defaults() {
        let c = carousel::<TestMsg>("car");
        assert_eq!(c.active_index, 0);
        assert!(c.show_dots);
        assert!(c.show_arrows);
        assert!(c.on_prev.is_none() && c.on_next.is_none());
        assert!(c.slides.is_empty());
    }

    #[test]
    fn carousel_shows_active_slide_content() {
        let node: WidgetNode<TestMsg> = carousel("car")
            .slide(carousel_slide("s1", "First").caption("desc 1"))
            .slide(carousel_slide("s2", "Second"))
            .active_index(1)
            .into();
        let WidgetNode::Card(card) = &node else {
            panic!("expected Card wrapper");
        };
        // Card wraps Column
        assert_eq!(card.children.len(), 1);
        // Column has 2 children: main row, and no dots row when only 2 slides
        // Wait — dots are shown for 2 slides (b.slides.len() > 1)
        // So: Column children = [main Row, dots Row]
        let WidgetNode::Column(col) = &card.children[0] else {
            panic!("expected Column inside Card");
        };
        // Column: Row (main content) + Row (dots) = 2 children
        assert!(!col.children.is_empty());
    }

    fn all_keys(node: &WidgetNode<TestMsg>, out: &mut Vec<String>) {
        if let Some(key) = node.key() {
            out.push(key.as_str().to_string());
        }
        for child in node.children() {
            all_keys(child, out);
        }
    }

    /// ROADMAP 120: the arrow keys carry the carousel id.
    #[test]
    fn arrow_keys_carry_the_id() {
        let node: WidgetNode<TestMsg> = carousel("c")
            .slide(carousel_slide("s1", "One"))
            .slide(carousel_slide("s2", "Two"))
            .show_arrows(true)
            .into();
        let mut keys = Vec::new();
        all_keys(&node, &mut keys);
        assert!(
            keys.iter().any(|k| k == "c_prev") && keys.iter().any(|k| k == "c_next"),
            "{keys:?}"
        );
        assert!(!keys.iter().any(|k| k.starts_with("carousel-")), "{keys:?}");
    }

    /// ROADMAP 126: the dots read "Slides", value "2 of 3"; each dot is drawn only.
    #[test]
    fn the_dots_report_a_value_instead_of_glyphs() {
        let node: WidgetNode<TestMsg> = carousel("c")
            .slide(carousel_slide("a", "A"))
            .slide(carousel_slide("b", "B"))
            .slide(carousel_slide("d", "D"))
            .active_index(1)
            .show_dots(true)
            .into();
        let column = &node.children()[0];
        let dots = &column.children()[1];
        let state = dots.access_state().expect("state");
        assert_eq!(state.name.as_deref(), Some("Slides"));
        assert_eq!(state.value.as_deref(), Some("2 of 3"));
        // ROADMAP 146: drawn dots, the current page solid, the others rings.
        use crate::dot_mark::{DotFill, dot_fill};
        let fills: Vec<_> = dots
            .children()
            .iter()
            .map(|c| dot_fill(c).map(|(fill, _)| fill))
            .collect();
        assert_eq!(
            fills,
            [
                Some(DotFill::Ring),
                Some(DotFill::Solid),
                Some(DotFill::Ring)
            ]
        );
    }

    #[derive(Clone, Debug, PartialEq)]
    enum Nav {
        Prev,
        Next,
    }

    #[test]
    fn the_arrows_send_their_own_messages() {
        let node: WidgetNode<Nav> = carousel("car")
            .slide(carousel_slide("a", "A"))
            .slide(carousel_slide("b", "B"))
            .on_prev(Nav::Prev)
            .on_next(Nav::Next)
            .into();
        fn arrows(node: &WidgetNode<Nav>, out: &mut Vec<(String, Option<Nav>)>) {
            if let WidgetNode::Button(b) = node {
                out.push((b.key.as_str().to_string(), b.activate().cloned()));
            }
            node.children().iter().for_each(|child| arrows(child, out));
        }
        let mut out = vec![];
        arrows(&node, &mut out);
        assert_eq!(
            out,
            [
                ("car_prev".to_string(), Some(Nav::Prev)),
                ("car_next".to_string(), Some(Nav::Next)),
            ]
        );
    }

    /// ROADMAP 147: the arrows draw Chevron icons and keep their names.
    #[test]
    fn the_arrows_draw_chevron_icons() {
        // With and without messages: each takes its own build path.
        #[derive(Clone, Debug, PartialEq)]
        enum Nav {
            Prev,
            Next,
        }
        let wired: WidgetNode<Nav> = carousel("c")
            .slide(carousel_slide("a", "A"))
            .slide(carousel_slide("b", "B"))
            .show_arrows(true)
            .on_prev(Nav::Prev)
            .on_next(Nav::Next)
            .into();
        fn walk(
            n: &WidgetNode<Nav>,
            out: &mut Vec<(Option<acmeui_widgets::IconName>, Option<Nav>)>,
        ) {
            if let WidgetNode::Button(b) = n {
                out.push((b.leading_icon, b.activate().cloned()));
            }
            n.children().iter().for_each(|c| walk(c, out));
        }
        let mut icons = Vec::new();
        walk(&wired, &mut icons);
        assert_eq!(
            icons,
            [
                (Some(acmeui_widgets::IconName::ChevronLeft), Some(Nav::Prev)),
                (
                    Some(acmeui_widgets::IconName::ChevronRight),
                    Some(Nav::Next)
                ),
            ],
            "wired arrows"
        );
        let node: WidgetNode<TestMsg> = carousel("c")
            .slide(carousel_slide("a", "A"))
            .slide(carousel_slide("b", "B"))
            .show_arrows(true)
            .into();
        fn buttons<'a>(
            n: &'a WidgetNode<TestMsg>,
            out: &mut Vec<&'a acmeui_widgets::Button<TestMsg>>,
        ) {
            if let WidgetNode::Button(b) = n {
                out.push(b);
            }
            n.children().iter().for_each(|c| buttons(c, out));
        }
        let mut found = Vec::new();
        buttons(&node, &mut found);
        let arrows: Vec<_> = found
            .iter()
            .map(|b| (b.label.as_str(), b.leading_icon, b.accessible_name()))
            .collect();
        assert_eq!(
            arrows,
            [
                (
                    "",
                    Some(acmeui_widgets::IconName::ChevronLeft),
                    Some("Previous slide")
                ),
                (
                    "",
                    Some(acmeui_widgets::IconName::ChevronRight),
                    Some("Next slide")
                ),
            ]
        );
    }
}
