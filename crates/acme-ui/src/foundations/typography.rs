//! Typography — text formatting components (Title, Paragraph, Text).
//! Aligns with Ant Design Typography component.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// Title level (h1–h5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitleLevel {
    H1,
    #[default]
    H2,
    H3,
    H4,
    H5,
}

impl TitleLevel {
    pub fn font_size(&self) -> f32 {
        match self {
            Self::H1 => 38.0,
            Self::H2 => 30.0,
            Self::H3 => 24.0,
            Self::H4 => 20.0,
            Self::H5 => 16.0,
        }
    }
}

/// Builder for a typography title.
pub struct TitleBuilder<M> {
    pub id: WidgetKey,
    pub text: String,
    pub level: TitleLevel,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a title builder.
pub fn title<M: Clone + 'static>(text: impl Into<String>) -> TitleBuilder<M> {
    TitleBuilder {
        id: WidgetKey::from("title"),
        text: text.into(),
        level: TitleLevel::default(),
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> TitleBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn level(mut self, value: TitleLevel) -> Self {
        self.level = value;
        self
    }
}

impl<M: Clone + 'static> From<TitleBuilder<M>> for WidgetNode<M> {
    fn from(b: TitleBuilder<M>) -> Self {
        let mut node = crate::label(b.text);
        if let WidgetNode::Label(ref mut l) = node {
            l.font_size = Some(b.level.font_size());
        }
        node
    }
}

/// Builder for a typography paragraph.
pub struct ParagraphBuilder<M> {
    pub id: WidgetKey,
    pub text: String,
    pub ellipsis: bool,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a paragraph builder.
pub fn paragraph<M: Clone + 'static>(text: impl Into<String>) -> ParagraphBuilder<M> {
    ParagraphBuilder {
        id: WidgetKey::from("paragraph"),
        text: text.into(),
        ellipsis: false,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> ParagraphBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn ellipsis(mut self, value: bool) -> Self {
        self.ellipsis = value;
        self
    }
}

impl<M: Clone + 'static> From<ParagraphBuilder<M>> for WidgetNode<M> {
    fn from(b: ParagraphBuilder<M>) -> Self {
        crate::label(if b.ellipsis {
            ellipsize(b.text, 80)
        } else {
            b.text
        })
    }
}

/// Shorten `text` to at most `max` grapheme clusters, ending it with "…".
///
/// ROADMAP 123: counts grapheme clusters, not bytes. The byte slice it
/// replaced panicked inside a multi-byte character, such as any Chinese
/// paragraph over 80 bytes.
fn ellipsize(text: String, max: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    if text.graphemes(true).nth(max).is_none() {
        return text;
    }
    let mut short: String = text.graphemes(true).take(max - 1).collect();
    short.push('…');
    short
}

/// Text type for inline text styling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextType {
    #[default]
    Default,
    Secondary,
    Success,
    Warning,
    Danger,
    Disabled,
    Mark,
    Code,
    Underline,
    Delete,
    Strong,
}

/// Builder for inline text.
pub struct TextBuilder<M> {
    pub id: WidgetKey,
    pub text: String,
    pub text_type: TextType,
    _phantom: std::marker::PhantomData<M>,
}

/// Create an inline text builder.
pub fn text<M: Clone + 'static>(content: impl Into<String>) -> TextBuilder<M> {
    TextBuilder {
        id: WidgetKey::from("text"),
        text: content.into(),
        text_type: TextType::default(),
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> TextBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn text_type(mut self, value: TextType) -> Self {
        self.text_type = value;
        self
    }

    pub fn strong(mut self) -> Self {
        self.text_type = TextType::Strong;
        self
    }

    pub fn code(mut self) -> Self {
        self.text_type = TextType::Code;
        self
    }
}

impl<M: Clone + 'static> From<TextBuilder<M>> for WidgetNode<M> {
    fn from(b: TextBuilder<M>) -> Self {
        // ROADMAP 123: code is a chip like [`crate::foundations::code`], and
        // secondary or disabled text takes the muted ink. ROADMAP 130: delete
        // and underline draw a line, and mark is a tinted chip like code;
        // they painted, and exposed, `~~`, `_` and `==` markers.
        use crate::style::{ColorToken, Styled};
        let plain = acmeui_widgets::label_builder::<M>(b.text.clone());
        match b.text_type {
            TextType::Code => crate::foundations::code(b.text).key(b.id).into(),
            TextType::Secondary | TextType::Disabled => {
                plain.text_color(ColorToken::MutedForeground).build()
            }
            TextType::Delete => plain.strikethrough().build(),
            TextType::Underline => plain.underline().build(),
            TextType::Mark => crate::card::<M>()
                .key(b.id)
                .variant(acmeui_widgets::CardVariant::Plain)
                .padding(4.0)
                .border_radius(4.0)
                .bg(MARK_FILL)
                .child(plain.text_color(MARK_INK).build())
                .build(),
            _ => crate::label(b.text),
        }
    }
}

/// The mark chip's fill and ink (ROADMAP 130): theme tokens, so the chip
/// follows the current theme; the ink reaches AA on the fill in every pack.
const MARK_FILL: crate::style::ColorToken = crate::style::ColorToken::WarningSoft;
const MARK_INK: crate::style::ColorToken = crate::style::ColorToken::Foreground;

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn title_produces_label() {
        let node: WidgetNode<Msg> = title("Hello").into();
        assert!(matches!(node, WidgetNode::Label(_)));
    }

    #[test]
    fn title_level_font_sizes() {
        assert_eq!(TitleLevel::H1.font_size(), 38.0);
        assert_eq!(TitleLevel::H5.font_size(), 16.0);
    }

    #[test]
    fn paragraph_produces_label() {
        let node: WidgetNode<Msg> = paragraph("Some text").into();
        assert!(matches!(node, WidgetNode::Label(_)));
    }

    #[test]
    fn paragraph_ellipsis_truncates() {
        let long = "a".repeat(100);
        let node: WidgetNode<Msg> = paragraph(long).ellipsis(true).into();
        let WidgetNode::Label(l) = &node else {
            panic!("expected Label");
        };
        assert_eq!(l.text.chars().count(), 80);
        assert!(l.text.ends_with('…'));
    }

    /// ROADMAP 123: a long Chinese paragraph is shortened by characters. The
    /// byte slice panicked inside a three-byte character.
    #[test]
    fn paragraph_ellipsis_cuts_between_characters() {
        let long = "繁體中文段落".repeat(20);
        let node: WidgetNode<Msg> = paragraph(long).ellipsis(true).into();
        let WidgetNode::Label(l) = &node else {
            panic!("expected Label");
        };
        assert_eq!(l.text.chars().count(), 80);
        assert!(l.text.starts_with("繁體中文段落繁") && l.text.ends_with('…'));
        let short: WidgetNode<Msg> = paragraph("短句").ellipsis(true).into();
        assert!(matches!(&short, WidgetNode::Label(l) if l.text == "短句"));
    }

    /// ROADMAP 123: a family emoji is one grapheme and is never split.
    #[test]
    fn paragraph_ellipsis_keeps_graphemes_whole() {
        let family = "👨‍👩‍👧";
        let node: WidgetNode<Msg> = paragraph(family.repeat(90)).ellipsis(true).into();
        let WidgetNode::Label(l) = &node else {
            panic!("expected Label");
        };
        assert_eq!(l.text, format!("{}…", family.repeat(79)));
    }

    /// ROADMAP 123: code text is a chip without backticks.
    #[test]
    fn text_code_is_a_chip_without_backticks() {
        let node: WidgetNode<Msg> = text("foo").code().key("t").into();
        assert!(matches!(node, WidgetNode::Card(_)));
        assert_eq!(node.key().map(|k| k.as_str()), Some("t"));
        let WidgetNode::Label(l) = &node.children()[0] else {
            panic!("expected Label");
        };
        assert_eq!(l.text, "foo");
    }

    /// ROADMAP 123: secondary and disabled text take the muted ink.
    #[test]
    fn secondary_and_disabled_text_are_muted() {
        for kind in [TextType::Secondary, TextType::Disabled] {
            let node: WidgetNode<Msg> = text("note").text_type(kind).into();
            let WidgetNode::Label(l) = &node else {
                panic!("expected Label");
            };
            assert_eq!(l.text, "note");
            assert_eq!(
                l.style.text_color,
                Some(acmeui_widgets::style::ColorToken::MutedForeground),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn text_strong_type() {
        let b = text::<Msg>("bold").strong();
        assert_eq!(b.text_type, TextType::Strong);
    }

    fn decorated(node: &WidgetNode<Msg>) -> (String, acmeui_widgets::style::TextDecoration) {
        let WidgetNode::Label(l) = node else {
            panic!("expected Label");
        };
        (l.text.clone(), l.decoration)
    }

    /// ROADMAP 130: delete and underline draw a line instead of markers.
    #[test]
    fn delete_and_underline_are_decorations_without_markers() {
        use acmeui_widgets::style::TextDecoration;
        let delete: WidgetNode<Msg> = text("old").text_type(TextType::Delete).into();
        let underline: WidgetNode<Msg> = text("link").text_type(TextType::Underline).into();
        let strong: WidgetNode<Msg> = text("bold").strong().into();
        assert_eq!(
            decorated(&delete),
            ("old".into(), TextDecoration::Strikethrough)
        );
        assert_eq!(
            decorated(&underline),
            ("link".into(), TextDecoration::Underline)
        );
        assert_eq!(decorated(&strong), ("bold".into(), TextDecoration::None));
    }

    /// ROADMAP 130: mark is a keyed tinted chip, readable in every pack.
    #[test]
    fn mark_is_a_tinted_chip_readable_in_every_theme() {
        use acmeui_theme::{ThemeMode, packs};
        let node: WidgetNode<Msg> = text("new").key("hl").text_type(TextType::Mark).into();
        let WidgetNode::Card(card) = &node else {
            panic!("expected the mark chip");
        };
        assert_eq!(node.key().map(|k| k.as_str()), Some("hl"));
        assert_eq!(card.style.background, Some(MARK_FILL));
        let WidgetNode::Label(label) = &card.children[0] else {
            panic!("expected the chip text");
        };
        assert_eq!(label.text, "new", "no == markers");
        for &pack in packs::available_themes() {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let theme = packs::theme_by_name(pack, mode).unwrap();
                let ratio = theme.contrast(label.text_color_in(&theme), MARK_FILL.resolve(&theme));
                assert!(ratio >= 4.5, "{pack}/{mode:?}: {ratio}");
            }
        }
    }
}
