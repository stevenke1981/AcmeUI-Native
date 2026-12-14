//! Placeholder: WebFrame is not implemented. It renders a card containing a label with the `url`
//! and nothing else.
//!
//! It loads and renders no web page. It reserves the public name until a real web frame
//! exists.

use crate::WidgetNode;
pub fn web_frame<M: Clone + 'static>(url: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(url)).build()
}
