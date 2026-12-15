//! Code — inline and block code display.
//! Aligns with Radix Themes Code component.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// Code display variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeVariant {
    #[default]
    Soft,
    Solid,
    Outline,
    Ghost,
}

/// Builder for a code display.
pub struct CodeBuilder<M> {
    pub id: WidgetKey,
    pub text: String,
    pub variant: CodeVariant,
    pub block: bool,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a code builder.
pub fn code<M: Clone + 'static>(text: impl Into<String>) -> CodeBuilder<M> {
    CodeBuilder {
        id: WidgetKey::from("code"),
        text: text.into(),
        variant: CodeVariant::default(),
        block: false,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> CodeBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn variant(mut self, value: CodeVariant) -> Self {
        self.variant = value;
        self
    }

    pub fn block(mut self, value: bool) -> Self {
        self.block = value;
        self
    }
}

impl<M: Clone + 'static> From<CodeBuilder<M>> for WidgetNode<M> {
    fn from(b: CodeBuilder<M>) -> Self {
        if b.block {
            crate::card::<M>()
                .key(b.id)
                .variant(acmeui_widgets::CardVariant::Muted)
                .padding(12.0)
                .child(crate::label(b.text))
                .build()
        } else {
            // ROADMAP 123: inline code is a small chip around the text. It
            // painted, and exposed, literal backticks.
            let mut text = crate::label(b.text);
            if let WidgetNode::Label(ref mut l) = text {
                l.font_size = Some(13.0);
            }
            let card_variant = match b.variant {
                CodeVariant::Ghost => return text,
                CodeVariant::Outline => acmeui_widgets::CardVariant::Outlined,
                CodeVariant::Soft | CodeVariant::Solid => acmeui_widgets::CardVariant::Muted,
            };
            crate::card::<M>()
                .key(b.id)
                .variant(card_variant)
                .padding(4.0)
                .child(text)
                .build()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    fn texts(node: &WidgetNode<Msg>, out: &mut Vec<String>) {
        if let WidgetNode::Label(l) = node {
            out.push(l.text.clone());
        }
        for child in node.children() {
            texts(child, out);
        }
    }

    /// ROADMAP 123: inline code is a keyed chip whose text has no backticks.
    #[test]
    fn code_inline_is_a_chip_without_backticks() {
        let node: WidgetNode<Msg> = code("foo").key("snippet").into();
        assert!(matches!(node, WidgetNode::Card(_)));
        assert_eq!(node.key().map(|k| k.as_str()), Some("snippet"));
        let mut out = Vec::new();
        texts(&node, &mut out);
        assert_eq!(out, ["foo"]);
    }

    /// ROADMAP 123: the variant picks the chip; ghost code is bare text.
    #[test]
    fn code_variants_pick_the_chip() {
        let ghost: WidgetNode<Msg> = code("x").variant(CodeVariant::Ghost).into();
        assert!(matches!(&ghost, WidgetNode::Label(l) if l.text == "x"));
        let outline: WidgetNode<Msg> = code("x").variant(CodeVariant::Outline).into();
        assert!(matches!(
            &outline,
            WidgetNode::Card(c) if c.variant == acmeui_widgets::CardVariant::Outlined
        ));
    }

    #[test]
    fn code_block_produces_card() {
        let node: WidgetNode<Msg> = code("fn main() {}").block(true).into();
        assert!(matches!(node, WidgetNode::Card(_)));
    }

    #[test]
    fn code_default_variant_soft() {
        let b = code::<Msg>("x");
        assert_eq!(b.variant, CodeVariant::Soft);
    }
}
