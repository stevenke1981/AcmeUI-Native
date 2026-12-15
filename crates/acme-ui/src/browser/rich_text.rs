//! Placeholder: RichText is not implemented. It renders the `text` as one
//! plain label and nothing else.
//!
//! It parses no formatting. It reserves the public name until a real rich text view
//! exists.
//!
//! **Experimental:** outside the 0.3.0 compatibility promise; it may change
//! or be removed in any release (SDK guide, section 7).

use crate::WidgetNode;
/// **Experimental:** outside the 0.3.0 compatibility promise; it may change
/// or be removed in any release (SDK guide, section 7).
pub fn rich_text<M: Clone + 'static>(text: impl Into<String>) -> WidgetNode<M> {
    crate::label(text)
}
