# ADR 0007: Text entry components use the real TextInput

2026-12-14. Accepted for ROADMAP 090 before implementation (checklist C1).

`text_field` and `input_group` looked like inputs but built a Label
(`[ placeholder ]`, or the bare placeholder). `disabled` and `on_change` were
stored and ignored. `textarea` showed its value in a Card. None of them could
receive focus, a caret or IME text. `mobile_search` (ROADMAP 022) already embeds
the foundation `TextInput`, whose editing state the host owns by widget key.

Decision:

- `text_field` builds a `TextInput` keyed `{key}__input` between its visible
  label and its helper or error text. The input takes the label as its
  accessible name, the placeholder, a new controlled `value`, `disabled`, a new
  `readonly`, and `on_change` as its input-change message. An error sets
  `invalid` and the validation message, which assistive technology reads as the
  description; the visible label and error Labels become decorative so they are
  not read twice. The helper Label stays readable. `TextFieldSize::Small` lowers
  the minimum height to 32 px. The three variants keep the shared outline
  chrome; no painter draws a filled or underlined field yet.
- `input_group` puts a flexible `TextInput` keyed `{key}__input` between its
  prefix and suffix, with new `value`, `disabled`, `readonly` and `on_input`.
  The placeholder is the accessible name.
- `textarea` stays a read-only multi-line display. `acme-textinput` edits a
  single line (no line navigation, no vertical caret), so wiring it would
  accept typing but break Enter and arrow keys. Its module doc starts with
  `Placeholder:` and the source guard lists it; `on_input` is documented as
  never sent. Renaming it would break callers for no behaviour gained; a real
  multi-line editor is a separate item.

Compatibility: the builder function signatures and existing methods are
unchanged. The builders gain public fields (`value`, `readonly`, `disabled`,
`on_input`), which breaks code that builds them with a struct literal; no code
in this repository does. The produced `WidgetNode` tree changes: the middle
child is a `TextInput` instead of a `Label`, and apps that paint or hit-test
by child type see a focusable text input. Hosts that want editing route
events for `{key}__input` to a `TextInputState`, as for `mobile_search`; the
components never call platform APIs.
