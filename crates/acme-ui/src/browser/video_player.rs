//! Placeholder: VideoPlayer is not implemented. It renders a card containing a label with the `title`
//! and nothing else.
//!
//! It plays no video and has no transport controls. It reserves the public name until a real video player
//! exists.

use crate::WidgetNode;
pub fn video_player<M: Clone + 'static>(title: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(title)).build()
}
