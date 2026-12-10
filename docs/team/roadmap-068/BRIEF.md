# ROADMAP 068 — Brief: Cascading submenus, closed Dialog hygiene & chart fidelity

- **Date:** 2026-12-10
- **Base Branch / SHA:** `master` @ `38db28a`
- **Working Branch:** `sdk/roadmap-068-submenus-dialog-charts`
- **Execution Mode Target:** `single-writer-external-agent` — Codex CLI 0.174 (`gpt-6.2-astra`, reasoning `high`, OpenAI API key auth) as the only writer; Claude (Opus 5.5) as Lead/supervisor and reviewer. Role files are not independent-agent evidence.

## Goal
Close three component-library follow-ups from `docs/status/todos.md` (ROADMAP 065/067 sections): `MenuItem` children (submenus) are never read, a closed `Dialog` still takes layout space and is exported to accessibility as modal, and several charts ignore their configuration or are not marked as text-marker placeholders.

## Tasks & Acceptance Criteria

### A — Cascading submenus (`acme-ui` ContextMenu and DropdownMenu, plus `acme-widgets` Menu where it already paints/hit-tests)
1. A `MenuItem` with non-empty `children` renders a trailing submenu indicator, and its own `message` (if any) is still the activation message, which the host uses to open the submenu.
2. Additive, host-controlled `open_submenu(key)` on the ContextMenu (both builders) and DropdownMenu builders. When it names a parent item, that item's children render as a second panel beside the parent row (logical px, same theme tokens as the first panel, no hardcoded colours). Nested item messages, disabled items and separators behave exactly like top-level items. One level of nesting is required; deeper levels may follow the same mechanism or be documented as out of scope.
3. With no `open_submenu`, the open tree is identical to today's (pin with a test against current behaviour).
4. If `acme-widgets` `Menu` painter/hit bridges (ROADMAP 066) can show nested children without new public API, cover them; otherwise record it as deferred in the report.
5. Tests: submenu tree shape and keys, hit testing of a nested item through the public hit bridge, outside dismissal still works (ROADMAP 067 `on_dismiss`), accessibility names/roles of nested items. Overlay Gallery: a ContextMenu with a submenu.

### B — Closed `Dialog` hygiene (`acme-widgets` / `acme-ui` / `acme-accessibility`)
1. A closed `Dialog` (and a closed `Modal`) occupies no layout space in both widget layout paths and is not exported to the accessibility tree (or, if it must exist, never as modal and hidden).
2. Open dialogs keep their current geometry, scrim, hit testing and accessibility.
3. Update the existing `modal_tests.rs` layout assertions deliberately (they were kept in ROADMAP 066 only to avoid scope creep); note each changed assertion in the report.
4. RED -> GREEN tests for layout size, sibling positions next to a closed dialog, and accessibility export.

### C — Chart fidelity (`acme-ui/src/charts`, `acme-ui/src/foundations/qr_code.rs`)
1. Pie and donut honour `slice.color` for each slice's marker/legend (through `ThemeColor`, no new literals).
2. Scatter honours `width`, `height` and `show_grid`.
3. Every remaining text-marker chart carries a `Placeholder:` rustdoc like the others; extend `crates/acme-ui/tests/source_guards.rs` so the full list is enforced.
4. `qr_code` visible/accessible label no longer claims to be a QR code (consistent with its `Placeholder:` rustdoc).
5. Tests for each, plus a Charts Gallery check if a Charts page exists.

## Out of scope / Non-goals
- Real vector chart rendering, a real QR encoder, keyboard navigation inside submenus, platform AccessKit adapter.
- New crate dependencies; edits to `Cargo.toml`/`Cargo.lock`.
- Touching pre-existing untracked files (`docs/status/optimization-checklist-20261110.md`, `docs/team/optimization-audit-20261110/`, `docs/team/roadmap-012/evidence/`).
- Claiming manual Traditional Chinese IME, screen reader, real-window or GPU validation: those are `NOT_RUN`.

## Gates
- Targeted: `cargo test -p acme-ui --all-features`, `cargo test -p acme-widgets`, `cargo test -p acme-accessibility`, the Gallery packages' tests (`acme-ui-gallery` in apps/acme-gallery, `acme-gallery` in apps/gallery), clippy on touched crates with `-D warnings`, `cargo fmt --all -- --check`.
- Milestone: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `python scripts/verify_sdk.py --profile cpu`.
- Never `cargo clean`; no `--release` builds (limited disk).

## Rollback
All work lives on `sdk/roadmap-068-submenus-dialog-charts`; deleting the branch restores `master` @ `38db28a`.
