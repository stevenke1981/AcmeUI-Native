//! Placeholder: DocumentViewer is not implemented. It renders a card containing a label with the `title`
//! and nothing else.
//!
//! It loads and renders no document. It reserves the public name until a real document viewer
//! exists.

use crate::WidgetNode;
pub fn document_viewer<M: Clone + 'static>(title: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(title)).build()
}
