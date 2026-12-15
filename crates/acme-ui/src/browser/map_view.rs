//! Placeholder: MapView is not implemented. It renders a card containing a label with the `location` text
//! and nothing else.
//!
//! It draws no map tiles, markers or controls. It reserves the public name until a real map view
//! exists.
//!
//! **Experimental:** outside the 0.3.0 compatibility promise; it may change
//! or be removed in any release (SDK guide, section 7).

use crate::WidgetNode;
/// **Experimental:** outside the 0.3.0 compatibility promise; it may change
/// or be removed in any release (SDK guide, section 7).
pub fn map_view<M: Clone + 'static>(location: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(location)).build()
}
