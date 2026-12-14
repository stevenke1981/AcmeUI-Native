//! Placeholder: MediaGrid is not implemented. It renders a card containing a label with the `title`
//! and nothing else.
//!
//! It lays out no media items. It reserves the public name until a real media grid
//! exists.

use crate::WidgetNode;
pub fn media_grid<M: Clone + 'static>(title: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(title)).build()
}
