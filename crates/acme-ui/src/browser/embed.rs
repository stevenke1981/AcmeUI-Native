//! Placeholder: Embed is not implemented. It renders a card containing a label with the `title`
//! and nothing else.
//!
//! It embeds no external content. It reserves the public name until a real embed
//! exists.

use crate::WidgetNode;
pub fn embed<M: Clone + 'static>(title: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(title)).build()
}
