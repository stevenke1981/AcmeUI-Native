//! Placeholder: MapView is not implemented. It renders a card containing a label with the `location` text
//! and nothing else.
//!
//! It draws no map tiles, markers or controls. It reserves the public name until a real map view
//! exists.

use crate::WidgetNode;
pub fn map_view<M: Clone + 'static>(location: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(location)).build()
}
