//! Placeholder: CodeViewer is not implemented. It renders a card containing a label with the `code` as plain text
//! and nothing else.
//!
//! It has no monospace font, highlighting or line numbers. It reserves the public name until a real code viewer
//! exists.
//!
//! **Experimental:** outside the 0.3.0 compatibility promise; it may change
//! or be removed in any release (SDK guide, section 7).

use crate::WidgetNode;
/// **Experimental:** outside the 0.3.0 compatibility promise; it may change
/// or be removed in any release (SDK guide, section 7).
pub fn code_viewer<M: Clone + 'static>(code: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(code)).build()
}
