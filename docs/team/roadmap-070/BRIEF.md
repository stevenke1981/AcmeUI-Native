# ROADMAP 070 — Brief: Menu keyboard navigation & decorative labels

- **Date:** 2026-12-10
- **Base Branch / SHA:** `master` @ `77bf75e`
- **Working Branch:** `sdk/roadmap-070-menu-keyboard-decorative`
- **Execution Mode Target:** `single-writer-external-agent` — Codex CLI 0.174 (`gpt-6.2-astra`, reasoning `high`, OpenAI API key auth) as the only writer; Claude (Opus 5.5) as Lead/supervisor and reviewer. Role files are not independent-agent evidence.

## Goal
Make ContextMenu and DropdownMenu (including the ROADMAP 068 submenus) usable from the keyboard, following the typed `navigate` pattern of RadioCards / SegmentedControl / Sidebar (ROADMAP 055–061), and let decorative glyph labels stay out of the accessibility tree (ROADMAP 068 P2: the pie/donut `■` legend swatch).

## Tasks & Acceptance Criteria

### A — Decorative labels (`acme-widgets`, `acme-accessibility`, `acme-ui`)
1. An additive way to mark a `Label` as decorative so `acme-accessibility` exports no node for it (and it contributes nothing to a parent's computed name). Painting and layout are unchanged. Do not break `Label` struct literals if they are currently constructible; if a new field is unavoidable, prove literals are not constructible today or document it in MIGRATION.md.
2. Apply it to the pie/donut legend swatch `■`, and audit `acme-ui` for other purely decorative glyph labels (for example chart block bars `█`/`░`, separators drawn as text, menu indicators painted as text). Apply it only where the glyph carries no information; list every site and decision in the report.
3. Tests through `build_tree_update`: no `■` node, legend names unchanged, a parent container's computed name has no decorative glyph.

### B — Menu keyboard navigation (`acme-ui` ContextMenu & DropdownMenu)
1. A host-driven, pure navigation API on both builders, consistent with existing `navigate` APIs: given the currently focused item key (or none) and a key intent (Next, Previous, First, Last, OpenSubmenu, CloseSubmenu), return the new focused key/submenu state. It skips separators and disabled items, wraps at the ends, and works inside an open submenu. Activation (Enter/Space) returns the focused item's message (`None` for disabled or missing). No platform key types in the public API.
2. An additive way to render the focused item with a visible focus indicator using the `ring` theme token (same visual language as the ROADMAP 059 keyboard-owner frame); unfocused trees are identical to today's (pin with a test).
3. Overlay Gallery host: arrows/Home/End move, Right opens a submenu, Left/Escape closes the submenu first and then the menu, Enter/Space activates. Ignore auto-repeat for activation, ignore Ctrl/Alt/Meta, and swallow keys during an IME preedit (same guards as ROADMAP 059).
4. Tests: navigation table (skip disabled/separators, wrap, empty menu, all-disabled menu, submenu enter/leave, stale focused key), activation, focus ring rendering, Gallery headless keyboard test.

## Out of scope / Non-goals
- Typeahead search in menus, menubar widgets, low-level `acme-widgets::Menu` nested panels.
- New crate dependencies; Cargo manifest/lockfile edits.
- Touching pre-existing untracked files (`docs/status/optimization-checklist-20261110.md`, `docs/team/optimization-audit-20261110/`, `docs/team/roadmap-012/evidence/`).
- Claiming manual Traditional Chinese IME, screen reader, real-window or GPU validation: those are `NOT_RUN`.

## Gates
- Targeted: `cargo test` for `acme-widgets`, `acme-accessibility`, `acme-ui --all-features`, both Gallery packages (`acme-ui-gallery`, `acme-gallery`); clippy `-D warnings` on touched crates; `cargo fmt --all -- --check`.
- Milestone: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --locked --manifest-path examples/sdk-consumer/Cargo.toml --target-dir target` (copy the root `Cargo.lock` first if its local lock is stale, as CI does), `python scripts/verify_sdk.py --profile cpu`.
- Never `cargo clean`; no `--release` builds.

## Rollback
All work lives on `sdk/roadmap-070-menu-keyboard-decorative`; deleting the branch restores `master` @ `77bf75e`.
