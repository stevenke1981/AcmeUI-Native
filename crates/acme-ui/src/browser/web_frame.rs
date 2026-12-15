//! Placeholder: WebFrame is not implemented. It renders a card containing a label with the `url`
//! and nothing else.
//!
//! It loads and renders no web page. It reserves the public name until a real web frame
//! exists.
//!
//! **Experimental:** outside the 0.3.0 compatibility promise; it may change
//! or be removed in any release (SDK guide, section 7).

use crate::WidgetNode;
/// **Experimental:** outside the 0.3.0 compatibility promise; it may change
/// or be removed in any release (SDK guide, section 7).
pub fn web_frame<M: Clone + 'static>(url: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(url)).build()
}
