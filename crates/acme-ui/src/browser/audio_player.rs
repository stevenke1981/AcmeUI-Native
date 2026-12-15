//! Placeholder: AudioPlayer is not implemented. It renders a card containing a label with the `title`
//! and nothing else.
//!
//! It plays no audio and has no transport controls. It reserves the public name until a real audio player
//! exists.
//!
//! **Experimental:** outside the 0.3.0 compatibility promise; it may change
//! or be removed in any release (SDK guide, section 7).

use crate::WidgetNode;
/// **Experimental:** outside the 0.3.0 compatibility promise; it may change
/// or be removed in any release (SDK guide, section 7).
pub fn audio_player<M: Clone + 'static>(title: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(title)).build()
}
