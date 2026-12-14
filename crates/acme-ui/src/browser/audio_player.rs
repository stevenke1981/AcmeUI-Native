//! Placeholder: AudioPlayer is not implemented. It renders a card containing a label with the `title`
//! and nothing else.
//!
//! It plays no audio and has no transport controls. It reserves the public name until a real audio player
//! exists.

use crate::WidgetNode;
pub fn audio_player<M: Clone + 'static>(title: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(title)).build()
}
