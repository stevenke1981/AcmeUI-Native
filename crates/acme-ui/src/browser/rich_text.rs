//! Placeholder: RichText is not implemented. It renders the `text` as one
//! plain label and nothing else.
//!
//! It parses no formatting. It reserves the public name until a real rich text view
//! exists.

use crate::WidgetNode;
pub fn rich_text<M: Clone + 'static>(text: impl Into<String>) -> WidgetNode<M> {
    crate::label(text)
}
