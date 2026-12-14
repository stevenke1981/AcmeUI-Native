//! Placeholder: WebPreview is not implemented. It renders a card containing a label with the `title`
//! and nothing else.
//!
//! It loads and renders no web page. It reserves the public name until a real web preview
//! exists.

use crate::WidgetNode;
pub fn web_preview<M: Clone + 'static>(title: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(title)).build()
}
