//! Placeholder: ParallelCoordinates is not implemented. It renders a plain card containing
//! a single label with the title and nothing else.
//!
//! It takes no data and draws no marks, axes or legend; it only reserves the
//! public name until a real parallel-coordinates chart exists. Do not use it to visualise data.
//!
//! **Experimental:** outside the 0.3.0 compatibility promise; it may change
//! or be removed in any release (SDK guide, section 7).

use crate::WidgetNode;

/// Placeholder: renders a card containing only the `title` label; it is not a parallel-coordinates chart.
///
/// No data is accepted and nothing is drawn; see the module documentation.
///
/// **Experimental:** outside the 0.3.0 compatibility promise; it may change
/// or be removed in any release (SDK guide, section 7).
pub fn parallel_coordinates<M: Clone + 'static>(title: impl Into<String>) -> WidgetNode<M> {
    crate::card::<M>().child(crate::label(title)).build()
}
