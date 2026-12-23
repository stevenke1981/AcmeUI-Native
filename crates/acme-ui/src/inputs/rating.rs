//! Rating component — star rating display/input (1–5 stars).
//!
//! Renders as a [`Row`](crate::WidgetNode::Row) of star symbols (★ = filled, ☆ = empty) with
//! an optional "{value}/{max}" text suffix.

use crate::ControlSize;
use acmeui_core::WidgetKey;
use acmeui_widgets::*;

/// Builder for a Rating component.
pub struct RatingBuilder<M> {
    pub id: WidgetKey,
    pub value: u32,
    pub max: u32,
    pub size: ControlSize,
    pub readonly: bool,
    pub show_value: bool,
    pub on_change: Option<M>,
    /// See [`Self::on_value`].
    pub on_value: Option<fn(u32) -> M>,
}

/// Create a new Rating builder.
pub fn rating<M: Clone + 'static>(id: impl Into<WidgetKey>) -> RatingBuilder<M> {
    RatingBuilder {
        id: id.into(),
        value: 0,
        max: 5,
        size: ControlSize::Md,
        readonly: false,
        show_value: false,
        on_change: None,
        on_value: None,
    }
}

impl<M: Clone + 'static> RatingBuilder<M> {
    /// Set the current rating value (clamped between 0 and max).
    pub fn value(mut self, v: u32) -> Self {
        self.value = v;
        self
    }

    /// Set the maximum number of stars (default 5).
    pub fn max(mut self, m: u32) -> Self {
        self.max = m;
        self
    }

    /// Set the control size for the star symbols.
    pub fn size(mut self, s: ControlSize) -> Self {
        self.size = s;
        self
    }

    /// Set whether the rating is read-only (display only).
    pub fn readonly(mut self, v: bool) -> Self {
        self.readonly = v;
        self
    }

    /// Set whether to show "{value}/{max}" text after the stars.
    pub fn show_value(mut self, v: bool) -> Self {
        self.show_value = v;
        self
    }

    /// Set the message dispatched when the rating is changed.
    pub fn on_change(mut self, msg: M) -> Self {
        self.on_change = Some(msg);
        self
    }

    /// Send `f(stars)` when a star is clicked, counting from 1 (ROADMAP 237).
    /// Each star is then wrapped in a clickable column keyed `{id}-star{n}`. It
    /// takes the place of `on_change`.
    pub fn on_value(mut self, f: fn(u32) -> M) -> Self {
        self.on_value = Some(f);
        self
    }
}

// ---------------------------------------------------------------------------
// From impl
// ---------------------------------------------------------------------------

impl<M: Clone + 'static> From<RatingBuilder<M>> for WidgetNode<M> {
    fn from(b: RatingBuilder<M>) -> Self {
        // ROADMAP 126: the row reads "Rating", value "3 of 5"; the stars are
        // drawn only, not read one glyph at a time.
        // ROADMAP 166: the value is clamped to `max`, the stars follow
        // `size`, and the row sends `on_change` unless `readonly`; size,
        // readonly and on_change were never applied. ROADMAP 237: `on_value`
        // says which star.
        use crate::style::Styled;
        let value = b.value.min(b.max);
        let star_size = star_size(b.size);
        let id = b.id.as_str().to_owned();
        let on_value = b.on_value.filter(|_| !b.readonly);
        let mut r = row::<M>()
            .key(b.id)
            .gap(2.0)
            .items_center()
            .access_name("Rating")
            .access_value(format!("{} of {}", value, b.max));

        // ROADMAP 147: drawn stars, solid Warning when given and a
        // MutedForeground outline otherwise, not "★" / "☆" glyphs.
        for i in 0..b.max {
            let star = if i < value {
                crate::dot_mark::star_mark::<M>(true, star_size, crate::style::ColorToken::Warning)
            } else {
                crate::dot_mark::star_mark::<M>(
                    false,
                    star_size,
                    crate::style::ColorToken::MutedForeground,
                )
            };
            let star = match on_value {
                Some(f) => column::<M>()
                    .key(format!("{id}-star{}", i + 1))
                    .access_name(format!("{} of {}", i + 1, b.max))
                    .on_click(f(i + 1))
                    .child(star)
                    .build(),
                None => star,
            };
            r = r.child(star);
        }

        if b.show_value {
            let value_text = format!("{}/{}", value, b.max);
            r = r.child(label::<M>(value_text));
        }
        if let Some(msg) = b.on_change.filter(|_| !b.readonly && on_value.is_none()) {
            r = r.on_click(msg);
        }

        r.build()
    }
}

/// The star edge for a control size (ROADMAP 166).
fn star_size(size: ControlSize) -> f32 {
    match size {
        ControlSize::Xs => 12.0,
        ControlSize::Sm => 14.0,
        ControlSize::Md => 16.0,
        ControlSize::Lg => 20.0,
        ControlSize::Xl => 24.0,
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {
        Changed,
    }

    #[test]
    fn rating_builder_defaults() {
        let r = rating::<TestMsg>("rate1");
        assert_eq!(r.value, 0);
        assert_eq!(r.max, 5);
        assert!(!r.readonly);
        assert!(!r.show_value);
        assert!(r.on_change.is_none());
    }

    #[test]
    fn rating_builds_into_row() {
        let node: WidgetNode<TestMsg> = rating("rate2").value(3).into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row");
        };
        // 5 stars (value=3, max=5, show_value=false)
        assert_eq!(container.children.len(), 5);
    }

    #[test]
    fn rating_star_count_matches_max() {
        let node: WidgetNode<TestMsg> = rating("rate3").max(3).value(1).into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row");
        };
        assert_eq!(container.children.len(), 3);
    }

    #[test]
    fn rating_filled_stars_match_value() {
        let node: WidgetNode<TestMsg> = rating("rate4").max(4).value(2).into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row");
        };
        assert_eq!(container.children.len(), 4);
        // ROADMAP 147: two solid Warning stars, then two muted outlines.
        let light = acmeui_theme::Theme::light();
        let ink = |c: acmeui_theme::ThemeColor| acmeui_widgets::painter_bridge::theme_color(c);
        let stars: Vec<_> = container
            .children
            .iter()
            .map(crate::dot_mark::star_fill)
            .collect();
        assert_eq!(
            stars,
            [
                Some((true, ink(light.colors.warning))),
                Some((true, ink(light.colors.warning))),
                Some((false, ink(light.colors.muted_foreground))),
                Some((false, ink(light.colors.muted_foreground))),
            ]
        );
    }

    #[test]
    fn rating_show_value_appends_text() {
        let node: WidgetNode<TestMsg> = rating("rate5").value(4).max(5).show_value(true).into();
        let WidgetNode::Row(container) = &node else {
            panic!("expected Row");
        };
        // 5 stars + 1 value text = 6 children
        assert_eq!(container.children.len(), 6);
        let WidgetNode::Label(last) = &container.children[5] else {
            panic!("expected Label at index 5 (value text)");
        };
        assert_eq!(last.text, "4/5");
    }

    /// ROADMAP 126: the rating reads "Rating", value "3 of 5"; stars are drawn only.
    #[test]
    fn the_rating_reports_a_value_instead_of_stars() {
        let node: WidgetNode<TestMsg> = rating("r").value(3).into();
        let state = node.access_state().expect("state");
        assert_eq!(state.name.as_deref(), Some("Rating"));
        assert_eq!(state.value.as_deref(), Some("3 of 5"));
        // ROADMAP 147: the stars are decorative drawn marks.
        assert!(
            node.children()
                .iter()
                .all(|c| crate::dot_mark::star_fill(c).is_some())
        );
    }

    /// ROADMAP 166: the value is clamped to `max`, the stars follow `size`,
    /// and the row sends `on_change` unless `readonly`.
    #[test]
    fn the_value_is_clamped_stars_follow_size_and_readonly_sends_nothing() {
        fn widths(node: &WidgetNode<TestMsg>) -> Vec<Option<f32>> {
            let WidgetNode::Row(row) = node else {
                panic!("expected Row");
            };
            row.children
                .iter()
                .filter_map(|c| match c {
                    WidgetNode::Canvas(star) => Some(star.width),
                    _ => None,
                })
                .collect()
        }
        let over: WidgetNode<TestMsg> = rating("r").max(3).value(9).show_value(true).into();
        let WidgetNode::Row(row) = &over else {
            panic!("expected Row");
        };
        assert_eq!(
            over.access_state().and_then(|s| s.value.clone()).as_deref(),
            Some("3 of 3")
        );
        let filled = row.children.iter().filter_map(crate::dot_mark::star_fill);
        assert_eq!(filled.filter(|(f, _)| *f).count(), 3);
        let WidgetNode::Label(text) = row.children.last().unwrap() else {
            panic!("expected the value label");
        };
        assert_eq!(text.text, "3/3");

        for (size, edge) in [
            (crate::ControlSize::Xs, 12.0),
            (crate::ControlSize::Sm, 14.0),
            (crate::ControlSize::Md, 16.0),
            (crate::ControlSize::Lg, 20.0),
            (crate::ControlSize::Xl, 24.0),
        ] {
            let node: WidgetNode<TestMsg> = rating("r").max(2).size(size).into();
            assert_eq!(widths(&node), [Some(edge), Some(edge)], "{size:?}");
        }

        for (readonly, sends) in [(false, true), (true, false)] {
            let node: WidgetNode<TestMsg> = rating("r")
                .readonly(readonly)
                .on_change(TestMsg::Changed)
                .into();
            let WidgetNode::Row(row) = &node else {
                panic!("expected Row");
            };
            assert_eq!(
                row.activation_message().is_some(),
                sends,
                "readonly {readonly}"
            );
        }
    }
}
