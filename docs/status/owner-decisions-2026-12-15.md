# Owner decisions — 2026-12-15

The owner settled the open decisions on 2026-12-15. Each is implemented in its own ROADMAP batch and PR; this file records the decision and, once done, the batch that implemented it.

## Release

| ID | Decision | Status |
|---|---|---|
| D2 | All 14 library crates take the `acmeui-` prefix (`acme-core` → `acmeui-core`, and so on). | Done in ROADMAP 125 |
| D5 | The next version is 0.3.0. The CHANGELOG keeps its text, with a note that the v0.2.x headings were never actually released. `DESIGN_SYSTEM_VERSION` stays 0.2.0. `TextInputState::move_cursor_to_offset` becomes character-based in 0.3.0. Git tag commands are prepared only: no tag is created or pushed, and nothing is published to crates.io. | Done in ROADMAP 135 (version `0.3.0`; tag commands in RELEASE.md section 7, not run) |

## API and visuals

| Area | Decision | Status |
|---|---|---|
| Button icons | Lucide by default, with names mapped by an enum. Platform templates may later swap in Fluent. | Done in ROADMAP 131 (`IconSet::Lucide`; Fluent not yet added) |
| `backdrop` | A new scrim token, with one translucent value each for light, dark and high contrast. | Done in ROADMAP 128 |
| `status_tray` | A foreground token, with the computed contrast colour as the fallback. | Done in ROADMAP 128 |
| Default builders | `badge`, `alert`, `banner` and `watermark` default builders follow the current theme. | Done in ROADMAP 129 |
| Label | Strikethrough and underline. Mark is a tinted chip like inline code. | Done in ROADMAP 130 |
| `command_bar` | `.id()`; without it, the current keys are kept. | Done in ROADMAP 127 |
| `accordion` | `.id()`, and its expanded state goes to the accessibility tree. | Done in ROADMAP 127 |
| `carousel`, `zoom_view` | `on_prev` / `on_next` and `on_zoom_in` / `on_zoom_out`. | Done in ROADMAP 127 |
| `action_sheet` | `on_cancel`. | Done in ROADMAP 127 |
| Accessibility state | Nodes gain checked, selected, current and value state fields. `radio`, `carousel`, `rating`, `stepper`, `toggle_group` and `date_range_picker` use them, and their names lose glyph prefixes. | Done in ROADMAP 126 |
| Roles | `button_group` becomes a radio group, and `taskbar` items become buttons with a pressed state. | Done in ROADMAP 126 |
| `qr_code` | Only the error-correction level (L/M/Q/H) is exposed; the encoding mode is chosen automatically. | Done in ROADMAP 132 (`QrErrorCorrection`, default M) |
| Placeholders | The 24 placeholders are marked experimental and are outside the 0.3.0 promise. The line and bar chart data APIs come first afterwards. | Marked experimental in ROADMAP 133; line and bar chart data API (`ChartSeries`) in ROADMAP 134 |
