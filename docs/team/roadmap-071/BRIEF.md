# ROADMAP 071 — Brief: WCAG theme-pack follow-ups (soft badges, hover/pressed steps, primary vs info, demo text token)

- **Date:** 2026-12-10
- **Base Branch / SHA:** `master` @ `6b132ca`
- **Working Branch:** `sdk/roadmap-071-wcag-followups`
- **Execution Mode Target:** `single-writer-external-agent` — Codex CLI 0.174 (`gpt-6.2-astra`, reasoning `high`, OpenAI API key auth) as the only writer; Claude (Opus 5.5) as Lead/supervisor and reviewer. Role files are not independent-agent evidence.

## Goal
Close the four follow-ups recorded in `docs/team/roadmap-062/REPORT.md` ("Follow-ups") and `docs/status/todos.md` (ROADMAP 062 row), with automated gates across **every** registered theme pack in both light and dark modes, using minimal brand-preserving token retunes recorded value by value (same method as ROADMAP 062: `token-changes.md`).

## Tasks & Acceptance Criteria

### A — Soft badges
1. Gate: status text on every `*_soft` fill (success/warning/danger/info) reaches **≥ 4.5:1** with the ink the Badge actually paints (read `crates/acme-ui/src/foundations/badge.rs` and the widget's resolve path to find that ink).
2. Fix failing pack-modes by the smallest change: prefer retuning the soft fill or the soft text token over changing the strong status colour; never change a value that is already passing another ROADMAP 060/062 gate into failure.
3. Add the gate as a test (and a `wcag_report` row only if it fits the existing report contract).

### B — Hover/pressed step in the six untouched pack-modes
1. Identify the six pack-modes listed by ROADMAP 062 (re-derive them with the existing rule, 1.09–1.14 step, rather than trusting the list) and retune their hover/pressed tokens so every pack-mode meets the rule, keeping text-on-hover/pressed ≥ 4.5:1.
2. Extend the existing gate so it covers every pack-mode with no exclusion list.

### C — primary vs info
1. Gate: `primary` and `info` are distinguishable in every pack-mode (choose and justify a threshold, e.g. a minimum CIEDE2000 or a contrast/hue-distance rule consistent with how ROADMAP 062 tested chart palette distinctness).
2. Fix the nine identical pack-modes by moving `info` (not `primary`), keeping info ≥ its existing contrast gates and staying recognisably "info" (blue/cyan family where the pack's palette allows).

### D — Design System demo box text token
1. The Gallery Design System demo "w_full + h_full" (`apps/acme-gallery/src/main.rs` around line 1832) paints `foreground` on `primary`; paint `primary_foreground` (or whatever token the Button path uses on a primary fill). Add a headless test.

### General
- Record every changed token value (pack, mode, token, before → after, reason) in `docs/team/roadmap-071/token-changes.md`.
- Theme JSON round-trip and existing ROADMAP 060/062 gates must stay green; the 104 values retuned in 062 should not regress.
- Gallery evidence: CPU previews of the Badge row and a primary/info swatch in at least two affected packs (light + dark), small PNGs only.

## Out of scope / Non-goals
- New theme packs, a new colour science dependency (implement any metric in-crate), redesigning palettes beyond the minimal retune.
- Cargo manifest/lockfile edits; touching pre-existing untracked files (`docs/status/optimization-checklist-20261110.md`, `docs/team/optimization-audit-20261110/`, `docs/team/roadmap-012/evidence/`).
- Claiming real-window or screen-reader validation: `NOT_RUN`.

## Gates
- Targeted: `cargo test -p acme-theme`, `-p acme-widgets`, `-p acme-ui --all-features`, both Gallery packages (`acme-ui-gallery`, `acme-gallery`); clippy `-D warnings` on touched crates; `cargo fmt --all -- --check`.
- Milestone: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, sdk-consumer run as CI does (`cp Cargo.lock examples/sdk-consumer/Cargo.lock`, then `cargo test --offline --manifest-path examples/sdk-consumer/Cargo.toml --target-dir target`), `python scripts/verify_sdk.py --profile cpu`.
- Never `cargo clean`; no `--release` builds.

## Rollback
All work lives on `sdk/roadmap-071-wcag-followups`; deleting the branch restores `master` @ `6b132ca`.
