//! IconButton component — a compact square button showing only an icon.
//!
//! Renders as a [`Button`] with an empty label and a vector leading icon
//! (ROADMAP 131), named after the icon.
//! The parent app manages selected state via `on_click`.

use crate::{ControlSize, IconName};
use acmeui_core::WidgetKey;
use acmeui_widgets::*;

/// Builder for an IconButton component.
pub struct IconButtonBuilder<M> {
    pub id: WidgetKey,
    pub icon: IconName,
    pub variant: ButtonVariant,
    pub size: ControlSize,
    pub disabled: bool,
    pub selected: bool,
    pub on_click: Option<M>,
}

/// Create a new IconButton builder.
pub fn icon_button<M: Clone + 'static>(
    id: impl Into<WidgetKey>,
    icon: IconName,
) -> IconButtonBuilder<M> {
    IconButtonBuilder {
        id: id.into(),
        icon,
        variant: ButtonVariant::Secondary,
        size: ControlSize::Md,
        disabled: false,
        selected: false,
        on_click: None,
    }
}

impl<M: Clone + 'static> IconButtonBuilder<M> {
    /// Set the button style variant.
    pub fn variant(mut self, value: ButtonVariant) -> Self {
        self.variant = value;
        self
    }

    /// Set the control size.
    pub fn size(mut self, value: ControlSize) -> Self {
        self.size = value;
        self
    }

    /// Set whether the icon button is disabled.
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    /// Set whether the icon button is selected (toggled on).
    pub fn selected(mut self, value: bool) -> Self {
        self.selected = value;
        self
    }

    /// Set the message dispatched when the icon button is clicked.
    pub fn on_click(mut self, msg: M) -> Self {
        self.on_click = Some(msg);
        self
    }
}

// ---------------------------------------------------------------------------
// Conversion helpers
// ---------------------------------------------------------------------------

/// The button size for a control size; shared by the inputs that hold
/// buttons (ROADMAP 171).
pub(crate) fn control_size_to_button_size(s: ControlSize) -> ButtonSize {
    match s {
        ControlSize::Xs => ButtonSize::XS,
        ControlSize::Sm => ButtonSize::Small,
        ControlSize::Md => ButtonSize::Medium,
        ControlSize::Lg => ButtonSize::Large,
        ControlSize::Xl => ButtonSize::Large,
    }
}

// ---------------------------------------------------------------------------
// From impl
// ---------------------------------------------------------------------------

impl<M: Clone + 'static> From<IconButtonBuilder<M>> for WidgetNode<M> {
    fn from(b: IconButtonBuilder<M>) -> Self {
        // ROADMAP 169: `selected` was never applied. A selected
        // icon button is drawn Primary and reports itself pressed; an
        // unselected one keeps its variant and no toggle state, since a
        // plain `bool` cannot tell an ordinary button from an unpressed
        // toggle.
        // ROADMAP 207: the button is a square of its size's height, with no
        // padding, so the icon sits centred; it took any width its parent
        // gave, filling a column's row.
        use acmeui_widgets::style::Styled;
        let btn_size = control_size_to_button_size(b.size);
        let side = acmeui_layout::Length::Px(btn_size.px());
        let mut btn = button::<M>(b.id, "")
            .leading_icon(b.icon)
            .with_accessible_name(b.icon.accessible_name())
            .variant(if b.selected {
                ButtonVariant::Primary
            } else {
                b.variant
            })
            .size(btn_size)
            .w(side)
            .h(side)
            .p(0.0)
            .disabled(b.disabled);
        if b.selected {
            btn = btn.with_accessibility_toggled(true);
        }
        if let Some(msg) = b.on_click {
            btn.on_click(msg)
        } else {
            btn.into()
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    /// ROADMAP 207: an icon button is a square of its size's height.
    #[test]
    fn an_icon_button_is_a_square_of_its_size() {
        for (size, side) in [
            (ControlSize::Sm, 30.0),
            (ControlSize::Md, 36.0),
            (ControlSize::Lg, 42.0),
        ] {
            let node: WidgetNode<TestMsg> = icon_button("i", IconName::Search).size(size).into();
            let WidgetNode::Button(b) = &node else {
                panic!("expected a button");
            };
            assert_eq!(
                b.style.width,
                Some(acmeui_layout::Length::Px(side)),
                "{size:?}"
            );
            assert_eq!(
                b.style.height,
                Some(acmeui_layout::Length::Px(side)),
                "{size:?}"
            );
            assert_eq!(
                b.style.padding,
                Some(acmeui_layout::Edges::all(0.0)),
                "{size:?}"
            );
        }
    }

    #[test]
    fn icon_button_builder_defaults() {
        let btn = icon_button::<TestMsg>("icon1", IconName::Search);
        assert!(!btn.disabled);
        assert!(!btn.selected);
        assert_eq!(btn.variant, ButtonVariant::Secondary);
        assert_eq!(btn.size, ControlSize::Md);
        assert!(btn.on_click.is_none());
    }

    #[test]
    fn icon_button_builds_into_button_widget() {
        let node: WidgetNode<TestMsg> = icon_button("icon2", IconName::Close).into();
        let WidgetNode::Button(b) = &node else {
            panic!("expected Button");
        };
        // ROADMAP 131: no glyph in the label; a vector icon, named after it.
        assert_eq!(b.label, "");
        assert_eq!(b.leading_icon, Some(IconName::Close));
        assert_eq!(b.accessible_name(), Some("Close"));
    }

    #[test]
    fn icon_button_variant_is_set() {
        let node: WidgetNode<TestMsg> = icon_button("icon3", IconName::Settings)
            .variant(ButtonVariant::Primary)
            .into();
        let WidgetNode::Button(b) = &node else {
            panic!("expected Button");
        };
        assert_eq!(b.variant, ButtonVariant::Primary);
    }

    #[test]
    fn icon_button_disabled_state() {
        let node: WidgetNode<TestMsg> = icon_button("icon4", IconName::Plus).disabled(true).into();
        let WidgetNode::Button(b) = &node else {
            panic!("expected Button");
        };
        assert!(b.disabled);
    }

    /// ROADMAP 169: a selected icon button is Primary and reports itself
    /// pressed; an unselected one keeps its variant and no toggle state.
    #[test]
    fn selected_draws_primary_and_reports_pressed() {
        for (selected, variant, toggled) in [
            (false, ButtonVariant::Ghost, None),
            (true, ButtonVariant::Primary, Some(true)),
        ] {
            let node: WidgetNode<TestMsg> = icon_button("i", IconName::Search)
                .variant(ButtonVariant::Ghost)
                .selected(selected)
                .into();
            let WidgetNode::Button(btn) = &node else {
                panic!("expected Button");
            };
            assert_eq!(btn.variant, variant);
            assert_eq!(btn.accessibility_toggled(), toggled);
            assert_eq!(btn.accessible_name(), Some("Search"));
        }
    }
}
