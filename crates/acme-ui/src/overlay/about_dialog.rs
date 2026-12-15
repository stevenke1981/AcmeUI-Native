//! AboutDialog component.
//!
//! A simple about dialog with app icon, name, version, and credits.
//! Renders as a Column with an icon placeholder, app name, version,
//! optional description, optional credits, and a close button.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

/// Builder for an AboutDialog component.
pub struct AboutDialogBuilder<M> {
    pub id: WidgetKey,
    pub app_name: String,
    pub version: String,
    pub description: Option<String>,
    pub credits: Option<String>,
    pub open: bool,
    pub on_close: Option<M>,
}

/// Create a new AboutDialog builder.
pub fn about_dialog<M: Clone + 'static>(
    id: impl Into<WidgetKey>,
    app_name: impl Into<String>,
) -> AboutDialogBuilder<M> {
    AboutDialogBuilder {
        id: id.into(),
        app_name: app_name.into(),
        version: String::new(),
        description: None,
        credits: None,
        open: false,
        on_close: None,
    }
}

impl<M: Clone + 'static> AboutDialogBuilder<M> {
    /// Set the version string.
    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = value.into();
        self
    }

    /// Set the description text.
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Set the credits text.
    pub fn credits(mut self, value: impl Into<String>) -> Self {
        self.credits = Some(value.into());
        self
    }

    /// Set whether the dialog is open.
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }

    /// Set the message dispatched when the close button is clicked.
    pub fn on_close(mut self, msg: M) -> Self {
        self.on_close = Some(msg);
        self
    }
}

/// The app icon tile's side, corner radius and letter size (ROADMAP 190).
const ICON_SIZE: f32 = 48.0;
const ICON_RADIUS: f32 = 12.0;
const ICON_LETTER_SIZE: f32 = 20.0;

impl<M: Clone + 'static> From<AboutDialogBuilder<M>> for WidgetNode<M> {
    fn from(b: AboutDialogBuilder<M>) -> Self {
        // ROADMAP 176: a closed dialog is an empty keyed column that takes no
        // space. `open` was never applied, so a closed dialog showed.
        if !b.open {
            return column::<M>().key(b.id).build();
        }
        let close_key = format!("{}_close", b.id.as_str());

        // App icon placeholder: first letter of app name in a Card
        let icon_letter = b
            .app_name
            .chars()
            .next()
            .map(|c| c.to_string())
            .unwrap_or_default();
        // ROADMAP 190: a 48 px Muted tile with the letter centred, as an
        // avatar's. It was an Interactive card, stretched across the column
        // with a focus-like border, so it read as a text field.
        use crate::style::{ColorToken, Styled};
        let mut letter = label::<M>(icon_letter);
        if let WidgetNode::Label(ref mut l) = letter {
            l.font_size = Some(ICON_LETTER_SIZE);
        }
        let icon = card::<M>()
            .variant(CardVariant::Muted)
            .padding(0.0)
            .border_radius(ICON_RADIUS)
            .w(crate::Length::Px(ICON_SIZE))
            .h(crate::Length::Px(ICON_SIZE))
            .items_center()
            .justify_center()
            .child(letter);
        // The version is secondary text.
        let version = crate::label_builder::<M>(&b.version)
            .text_color(ColorToken::MutedForeground)
            .build();

        let mut dialog_content = column::<M>()
            .key(b.id)
            .gap(12.0)
            .child(icon)
            .child(label(&b.app_name))
            .child(version);

        if let Some(ref desc) = b.description {
            dialog_content = dialog_content.child(label(desc));
        }

        if let Some(ref credits_text) = b.credits {
            dialog_content = dialog_content.child(label(credits_text));
        }

        let close = button::<M>(close_key.as_str(), "Close");
        let close = match b.on_close {
            Some(message) => close.on_click(message),
            None => close.into(),
        };
        dialog_content = dialog_content.child(close);

        // Wrap in a Card to give the dialog a container appearance
        card::<M>()
            .gap(8.0)
            .padding(16.0)
            .child(dialog_content)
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
    fn about_dialog_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = about_dialog("about1", "MyApp")
            .version("1.0.0")
            .description("A great app")
            .open(true)
            .into();
        let layout = node.to_layout(NodeId::new(1));
        // AboutDialog builds into a Card wrapping a Column
        assert!(!layout.children.is_empty());
    }

    #[test]
    fn about_dialog_builder_defaults() {
        let a = about_dialog::<TestMsg>("a", "App");
        assert_eq!(a.app_name, "App");
        assert!(a.version.is_empty());
        assert!(a.description.is_none());
        assert!(a.credits.is_none());
        assert!(!a.open);
        assert!(a.on_close.is_none());
    }

    #[test]
    fn about_dialog_shows_app_name_and_version() {
        let node: WidgetNode<TestMsg> = about_dialog("about", "MyApp")
            .version("2.0.0")
            .open(true)
            .into();
        // Root is a Card
        let WidgetNode::Card(outer) = &node else {
            panic!("expected Card");
        };
        // First child is the inner Column
        let WidgetNode::Column(col) = &outer.children[0] else {
            panic!("expected Column");
        };
        // Column has: icon, app_name label, version label, close button
        assert_eq!(col.children.len(), 4);
        // Second child = app name label
        let WidgetNode::Label(name) = &col.children[1] else {
            panic!("expected Label for app name");
        };
        assert_eq!(name.text, "MyApp");
        // Third child = version label
        let WidgetNode::Label(ver) = &col.children[2] else {
            panic!("expected Label for version");
        };
        assert_eq!(ver.text, "2.0.0");
    }

    /// ROADMAP 190: the app icon is a 48 px Muted tile with a centred,
    /// larger letter, not a stretched Interactive card; the version is muted.
    #[test]
    fn the_app_icon_is_a_muted_tile_and_the_version_is_muted() {
        use crate::style::ColorToken;
        let node: WidgetNode<TestMsg> = about_dialog("about", "MyApp")
            .version("2.0.0")
            .open(true)
            .into();
        let col = &node.children()[0];
        let WidgetNode::Card(icon) = &col.children()[0] else {
            panic!("expected the icon card");
        };
        assert_eq!(icon.variant, CardVariant::Muted);
        assert_eq!(icon.style.width, Some(crate::Length::Px(48.0)));
        assert_eq!(icon.style.height, Some(crate::Length::Px(48.0)));
        assert_eq!(icon.border_radius, Some(12.0));
        assert_eq!(
            icon.style.justify_content,
            Some(acmeui_layout::JustifyContent::Center)
        );
        let WidgetNode::Label(letter) = &icon.children[0] else {
            panic!("expected the letter");
        };
        assert_eq!((letter.text.as_str(), letter.font_size), ("M", Some(20.0)));
        let WidgetNode::Label(version) = &col.children()[2] else {
            panic!("expected the version");
        };
        assert_eq!(version.style.text_color, Some(ColorToken::MutedForeground));
    }

    #[test]
    fn about_dialog_shows_close_button() {
        let node: WidgetNode<TestMsg> = about_dialog("about", "App")
            .version("1.0")
            .open(true)
            .into();
        let WidgetNode::Card(outer) = &node else {
            panic!("expected Card");
        };
        let WidgetNode::Column(col) = &outer.children[0] else {
            panic!("expected Column");
        };
        // Last child should be a Button
        let WidgetNode::Button(btn) = &col.children[col.children.len() - 1] else {
            panic!("expected Button as last child");
        };
        assert_eq!(btn.label, "Close");
    }

    #[test]
    fn about_dialog_shows_description_and_credits() {
        let node: WidgetNode<TestMsg> = about_dialog("about", "App")
            .version("1.0")
            .description("Description text")
            .credits("Credits text")
            .open(true)
            .into();
        let WidgetNode::Card(outer) = &node else {
            panic!("expected Card");
        };
        let WidgetNode::Column(col) = &outer.children[0] else {
            panic!("expected Column");
        };
        // Children: icon, app_name, version, description, credits, close button = 6
        assert_eq!(col.children.len(), 6);
        // Description is at index 3
        let WidgetNode::Label(desc) = &col.children[3] else {
            panic!("expected Label for description");
        };
        assert_eq!(desc.text, "Description text");
        // Credits is at index 4
        let WidgetNode::Label(cred) = &col.children[4] else {
            panic!("expected Label for credits");
        };
        assert_eq!(cred.text, "Credits text");
    }

    /// ROADMAP 176: a closed dialog is an empty keyed column.
    #[test]
    fn a_closed_about_dialog_shows_nothing() {
        let node: WidgetNode<TestMsg> = about_dialog("about", "App").version("1.0").into();
        let WidgetNode::Column(c) = &node else {
            panic!("expected the empty column");
        };
        assert!(c.children.is_empty());
        assert_eq!(node.key().map(|k| k.as_str()), Some("about"));
    }
}

#[cfg(test)]
#[path = "about_dialog_tests.rs"]
mod conversion_tests;
