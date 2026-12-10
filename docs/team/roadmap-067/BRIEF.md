# ROADMAP 067 — Brief: Overlay dismissal, ContextMenu placement, Sidebar accessibility & safe Cut

- **Date:** 2026-12-10
- **Base Branch / SHA:** `master` @ `9f5254a`
- **Working Branch:** `sdk/roadmap-067-overlay-interactions`
- **Execution Mode Target:** `single-writer-external-agent` — Codex CLI 0.174 (`gpt-6.2-astra`, reasoning `high`, OpenAI API key auth) as the only writer; Claude (Opus 5.5) as Lead/supervisor and reviewer. Role files are not independent-agent evidence.

## Goal
Close four component-library follow-ups left open by ROADMAP 065/066 so that overlays can be dismissed the way users expect, a ContextMenu opens where the pointer was, Sidebar exposes clean accessible names and selection, and Cut never loses text.

## Tasks & Acceptance Criteria

### A — `acme-textinput`: Ctrl+X without a clipboard keeps the text
1. `handle_keyboard_shortcut(state, "x", None)` and a clipboard whose `set_text` fails leave `text`, `cursor`, `selection` and undo history unchanged and return `false`.
2. Successful cut behaviour and its undo transaction are unchanged. The rustdoc table states the new rule.
3. RED -> GREEN unit tests for: no clipboard, a failing clipboard if it can be simulated without a platform type in public API (otherwise document why only `None` is covered), and successful cut.

### B — `acme-ui` `ContextMenu`: pointer placement and dismissal
1. Additive `ContextMenuBuilder::position(x, y)` (logical px, relative to the anchor's origin) that places the open dropdown at that point. If the existing layout primitives cannot place a child at an offset without expanding `acme-widgets` public API, stop and record it as BLOCKED in the report instead of inventing API.
2. Additive `ContextMenuBuilder::on_dismiss(msg)`: when open, a click outside the dropdown emits `msg` (reuse the existing `backdrop`/hit-test machinery; no painted scrim, no hardcoded colours). Clicks on enabled items still emit only their item message. A closed menu emits nothing and its tree stays identical to today.
3. Document that the host maps Escape to the same dismiss message; demonstrate this in the Overlay Gallery ContextMenu preview (right-click position, outside click and Escape close it).
4. Unit tests for placement geometry, outside-click vs item-click hit results, closed-tree identity, and keyed stability.

### C — `acme-ui` `Modal`: dismiss on backdrop click
1. Additive `ModalBuilder::on_backdrop_click(msg)` (name may follow existing conventions): with `open(true)` and `backdrop(true)`, a click on the scrim outside the dialog emits `msg`; clicks inside the dialog do not. Works with the ROADMAP 066 scrim painting and context-aware hit bridge.
2. No change when the handler is unset or the modal is closed.
3. Tests through the public hit bridge (`build_hit_layer_with_context`), plus an Overlay Gallery preview toggle.

### D — `acme-ui` `Sidebar`: accessible names and selected state
1. Typed (handler-mode) Sidebar items export an accessible name without the `▸ `/padding prefix (and without the collapsed-mode glyph prefix where it is decorative).
2. The selected item exports a selected state through the existing `acme-accessibility` structures.
3. Painted labels and the pixel-alignment tests stay unchanged. Tests over the accessibility tree.

## Out of scope / Non-goals
- `MenuItem::submenu` rendering, Modal closed-Dialog layout collapse, chart fidelity, platform AccessKit adapter.
- New crate dependencies; edits to `Cargo.toml`/`Cargo.lock`.
- Touching pre-existing untracked files (`docs/status/optimization-checklist-20261110.md`, `docs/team/optimization-audit-20261110/`, `docs/team/roadmap-012/evidence/`).
- Claiming manual Traditional Chinese IME, screen reader, real-window or GPU validation: those are `NOT_RUN`.

## Gates
- Targeted: `cargo test -p acme-textinput`, `cargo test -p acme-ui --all-features`, `cargo test -p acme-widgets`, `cargo test -p acme-accessibility`, the Gallery app's tests, `cargo clippy` on touched crates with `-D warnings`, `cargo fmt --all -- --check`.
- Milestone: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `python scripts/verify_sdk.py --profile cpu`.
- Never `cargo clean`; no `--release` builds (limited disk).

## Rollback
All work lives on `sdk/roadmap-067-overlay-interactions`; deleting the branch restores `master` @ `9f5254a`.
