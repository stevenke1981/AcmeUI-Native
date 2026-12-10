pub mod dialog;
pub mod menu;
pub mod popover;
pub mod tooltip;

pub use dialog::*;
pub use menu::*;
pub use popover::*;
pub use tooltip::*;

// A private namespace distinguishes generated backdrop containers even when
// an application assigns the same textual key to an ordinary clickable row.
struct BackdropScope;

/// Wrap a panel in an unpainted, viewport-wide outside-click target.
/// Its child retains normal layout, painting and interaction inside the panel.
pub fn dismissible_backdrop<M>(
    key: impl Into<crate::WidgetKey>,
    panel: impl Into<crate::WidgetNode<M>>,
    message: M,
) -> crate::WidgetNode<M> {
    crate::column()
        .key(key.into().scoped::<BackdropScope>())
        .child(panel)
        .on_click(message)
        .build()
}

pub(crate) fn is_backdrop<M>(container: &crate::Container<M>) -> bool {
    container
        .key
        .as_ref()
        .is_some_and(|k| k.is_scoped_to::<BackdropScope>())
}
