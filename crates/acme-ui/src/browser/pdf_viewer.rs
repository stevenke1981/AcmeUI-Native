//! Placeholder: PdfViewer is not implemented. It renders a card containing a label with the `title`
//! and nothing else.
//!
//! It loads and renders no PDF. It reserves the public name until a real PDF viewer
//! exists.
//!
//! **Experimental:** outside the 0.3.0 compatibility promise; it may change
//! or be removed in any release (SDK guide, section 7).

use crate::WidgetNode;
/// **Experimental:** outside the 0.3.0 compatibility promise; it may change
/// or be removed in any release (SDK guide, section 7).
pub fn pdf_viewer<M: Clone + 'static>(title: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(title)).build()
}
