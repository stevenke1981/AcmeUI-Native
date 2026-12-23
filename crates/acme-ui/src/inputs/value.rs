//! Shared parts of the inputs' value messages (ROADMAP 237).

use acmeui_widgets::*;

/// What a clickable part reports to assistive technology besides its name.
#[derive(Clone, Copy)]
pub(super) enum Part {
    Plain,
    /// It opens a list, which is open or not.
    Opens(bool),
    /// It is chosen or not.
    Option(bool),
}

/// `node` in a clickable column keyed `key`, or unchanged without a message.
pub(super) fn clickable<M: Clone + 'static>(
    node: WidgetNode<M>,
    key: String,
    part: Part,
    message: Option<M>,
) -> WidgetNode<M> {
    use crate::style::Styled;
    let Some(message) = message else {
        return node;
    };
    let wrapper = column::<M>().key(key).on_click(message).child(node);
    match part {
        Part::Plain => wrapper,
        Part::Opens(open) => wrapper.access_expanded(open),
        Part::Option(chosen) => wrapper.access_selected(chosen),
    }
    .build()
}

/// A closed input: `card`, keyed `id`. With a toggle message the root keeps
/// the key `id`, as when open, and the toggle inside is keyed `{id}-toggle`.
pub(super) fn closed<M: Clone + 'static>(
    card: acmeui_widgets::card::CardBuilder<M>,
    id: acmeui_core::WidgetKey,
    toggle: Option<M>,
) -> WidgetNode<M> {
    if toggle.is_none() {
        return card.key(id).build();
    }
    let key = format!("{}-toggle", id.as_str());
    let toggle = clickable(card.build(), key, Part::Opens(false), toggle);
    column::<M>().key(id).child(toggle).build()
}

/// `button` with its message, if any.
pub(super) fn send<M: Clone + 'static>(button: Button<M>, message: Option<M>) -> WidgetNode<M> {
    match message {
        Some(message) => button.on_click(message),
        None => button.into(),
    }
}

/// `values` without `value`, or with it added last.
pub(super) fn toggled(values: &[String], value: &str) -> Vec<String> {
    let mut next = values.to_vec();
    if values.iter().any(|v| v == value) {
        next.retain(|v| v != value);
    } else {
        next.push(value.to_owned());
    }
    next
}
