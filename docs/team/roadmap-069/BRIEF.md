# ROADMAP 069 — Brief: Platform-neutral IME preedit cursor, dependency hygiene, scroll extent & colour tokens

- **Date:** 2026-12-10
- **Base Branch / SHA:** `master` @ `b38b64f`
- **Working Branch:** `sdk/roadmap-069-ime-cursor-hygiene`
- **Execution Mode Target:** `single-writer-external-agent` — Codex CLI 0.174 (`gpt-6.2-astra`, reasoning `high`, OpenAI API key auth) as the only writer; Claude (Opus 5.5) as Lead/supervisor and reviewer. Role files are not independent-agent evidence.

## Goal
Close four follow-ups left in `docs/status/todos.md` (ROADMAP 065 section). The most important: the IME preedit cursor crosses the public API as winit byte offsets, and `None` is treated as "caret at end" instead of "hidden". AGENTS.md forbids byte offsets for text cursors.

## Tasks & Acceptance Criteria

### A — Platform-neutral preedit cursor (`acme-core` or `acme-textinput`, `acme-platform`, Gallery apps)
1. Introduce one small public value type for the preedit cursor in a crate that both `acme-platform` and `acme-textinput` can use without `acme-textinput` gaining platform types (prefer `acme-core`). It distinguishes `Hidden` from a caret/selection range expressed in **grapheme cluster indices** into the preedit text (not bytes, not UTF-16).
2. `acme-platform` converts winit's `Ime::Preedit(text, Option<(usize, usize)>)` byte range at the winit boundary: byte offsets snap to the enclosing grapheme boundaries; `None` becomes `Hidden`; out-of-range or non-boundary offsets are clamped safely (never panic).
3. `PlatformEvent::ImePreedit::cursor` and `TextInputState::set_preedit` use the new type. Rendering hides the preedit caret for `Hidden` and positions it by grapheme index otherwise; the IME candidate-area/caret rectangle logic (FW-10) keeps working.
4. This is a breaking change: add a MIGRATION.md entry (next free `M` number) and a CHANGELOG line. Update every call site (both Gallery apps, examples, tests).
5. Tests: conversion table (ASCII, 注音 Bopomofo with tone marks, CJK, emoji ZWJ sequences, combining marks, `None`, out-of-range, mid-codepoint), hidden caret rendering, password preedit masking, existing FW-10 and IME key-guard tests still green.

### B — Dependency hygiene (`acme-accessibility`)
1. Remove the unused `accesskit_winit` dependency from `crates/acme-accessibility/Cargo.toml` (and the workspace entry if nothing else uses it); fix the doc comment that mentions it. `Cargo.lock` may change only by removing packages; record the diff in the report.
2. Investigate whether `acme-accessibility` and `acme-textinput` can drop `acme-platform` (they use `PlatformEvent`, `PlatformKey`, `WindowId`, `Clipboard`). Do NOT move those types in this roadmap; write a short design note in the report (what would move where, the breaking surface) for a later roadmap.

### C — Padded scrolling Stack extent (`acme-layout` / `acme-widgets`)
1. Prove or disprove with a test the HYPOTHESIS that absolutely positioned children of a padded scrolling `Stack` receive the trailing padding in the scroll extent. If wrong, fix it so the extent matches in-flow children's semantics (ROADMAP 065 rule: trailing padding is included for in-flow content). Record the verdict.

### D — Colour literals (`acme-ui`)
1. `watermark` default colour: replace `ThemeColor::rgb(128, 128, 128)` with a theme-derived default (for example `MutedForeground` resolved from the theme where the watermark is built or painted), keeping an explicit `.color(...)` override.
2. `contrasting_fg`: drop the hardcoded white/black candidates if the theme tokens (`foreground`, `background`, `primary_foreground`, etc.) can always reach 4.5:1; otherwise keep them as a documented last-resort fallback and prove with a test across all theme packs which path is taken.
3. Extend `crates/acme-ui/tests/source_guards.rs` to cover `watermark.rs`.

## Out of scope / Non-goals
- Changing `TextInputState::cursor`/`selection` byte-offset internals (record as follow-up only if relevant).
- Moving `PlatformEvent`/`PlatformKey`/`Clipboard` out of `acme-platform`.
- Touching pre-existing untracked files (`docs/status/optimization-checklist-20261110.md`, `docs/team/optimization-audit-20261110/`, `docs/team/roadmap-012/evidence/`).
- Claiming the Traditional Chinese IME works: manual 注音 validation is `NOT_RUN` (AGENTS.md).

## Gates
- Targeted: `cargo test` for `acme-core`, `acme-platform`, `acme-textinput`, `acme-accessibility`, `acme-layout`, `acme-widgets`, `acme-ui --all-features`, both Gallery packages (`acme-ui-gallery`, `acme-gallery`); clippy `-D warnings` on touched crates; `cargo fmt --all -- --check`.
- Milestone: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --locked --manifest-path examples/sdk-consumer/Cargo.toml` (CI runs it), `python scripts/verify_sdk.py --profile cpu`, `python scripts/check_package.py` if Cargo manifests changed.
- Never `cargo clean`; no `--release` builds.

## Rollback
All work lives on `sdk/roadmap-069-ime-cursor-hygiene`; deleting the branch restores `master` @ `b38b64f`.
