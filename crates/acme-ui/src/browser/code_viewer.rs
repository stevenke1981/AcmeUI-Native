//! Placeholder: CodeViewer is not implemented. It renders a card containing a label with the `code` as plain text
//! and nothing else.
//!
//! It has no monospace font, highlighting or line numbers. It reserves the public name until a real code viewer
//! exists.

use crate::WidgetNode;
pub fn code_viewer<M: Clone + 'static>(code: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(code)).build()
}
