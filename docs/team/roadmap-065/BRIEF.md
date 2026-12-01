# ROADMAP 065 — Audit follow-ups: Modal open, IME key guard, honesty fixes

- **Base:** master `354aabe9eb3fac326579b86992e452bc201479a4` (PR #88). Tree dirty with untracked files only.
- **Baseline:** `cargo test --locked --workspace` on the base: 52 suites, 2263 passed, 0 failed, 12 ignored (local Windows, rustc 1.88.0). CI and CPU renderer evidence are green on the same SHA.
- **Execution mode:** Claude Code agent team, independent workers in separate git worktrees sharing one `target/`.
  - Fable 5.2 Lead: audit consolidation, leases, integration, this brief and the report.
  - Opus 5.5: Modal (T1), text input (T2), independent review.
  - Sonnet 5.5: tokens and placeholder docs (T3), layout and theme JSON (T4), licence packaging (T6).
  - Haiku 5.5: status documents (T5), gate evidence.
- **Source of the tasks:** a re-audit of `docs/status/optimization-checklist-20261110.md` (written at `7171d4b`, 56 PRs ago) plus a fresh defect hunt. All audit findings come from reading code; nothing below was REPRODUCED before the RED tests in this batch.

## Tasks

### T1 — Modal can never open (P1, OBSERVED)
- `crates/acme-ui/src/overlay/modal.rs` builds `dialog(...)` without `.open(...)`; `Dialog` defaults to `open: false` and both bridges skip closed dialogs (`acme-widgets` `hit_bridge.rs`, `painter_bridge.rs`). `ModalBuilder::backdrop` is stored and never read.
- Expected: additive `ModalBuilder::open(bool)` (default `false`, matching `ConfirmDialog`), passed to the Dialog. `backdrop` maps to `Dialog::modal`. Gallery passes its own open state.
- Write set: `crates/acme-ui/src/overlay/modal.rs`, `modal_tests.rs`, `apps/acme-gallery/src/modal.rs`.
- Tests: `modal_open_registers_close_region_and_emits_message`, `modal_closed_registers_nothing`, `modal_backdrop_false_is_not_modal`.

### T2 — Editing keys change committed text during an IME composition (P1; library behaviour OBSERVED, user impact HYPOTHESIS)
- `crates/acme-textinput/src/input.rs` `handle_key` never checks `state.preedit`. `apps/acme-gallery` guards this itself in about ten places; the default `apps/gallery` does not.
- Expected: while `preedit` is non-empty, editing and navigation keys return `false` and leave text, cursor and selection untouched. Escape keeps cancelling the preedit.
- Also: `handle_keyboard_shortcut` returns `true` for Ctrl+C with no selection and Ctrl+V into a read-only field or with no clipboard; return the real result.
- Write set: `crates/acme-textinput/src/input.rs`, one new test file under `crates/acme-textinput/tests/`.
- Manual 注音 validation stays NOT_RUN; no claim that IME works.

### T3 — Hardcoded greys and misleading placeholder docs (P2, OBSERVED)
- Four label colours are literals (`image_gallery.rs:142`, `hero.rs:79`, `section.rs:94`, `action_sheet.rs:105`); `ColorToken::MutedForeground` exists.
- `qr_code` paints a hash-seeded matrix that is not a scannable QR code and does not say so. `charts/mod.rs` calls every chart a placeholder although four are painted; twelve chart modules are title-only stubs without rustdoc. No file carries a `Placeholder:` marker.
- Expected: tokens for the four labels; a source-scan test that fails on a new colour literal in those files; honest first-paragraph rustdoc (`Placeholder:` on stubs and on `qr_code`), enforced by a test.
- Write set: the four files above, `crates/acme-ui/src/foundations/qr_code.rs`, `crates/acme-ui/src/charts/*.rs` (docs only), one new test file under `crates/acme-ui/tests/`.
- Not in scope: `watermark.rs` and `contrasting_fg` (public API and token design).

### T4 — Scroll extent drops trailing padding; theme JSON accepts `\u+041` (P2, OBSERVED)
- `crates/acme-layout/src/lib.rs` adds child offsets (which include leading padding) but never the bottom/right padding.
- `crates/acme-theme/src/json.rs` uses `u16::from_str_radix`, which accepts a leading `+`.
- Write set: `crates/acme-layout/src/lib.rs`, `crates/acme-theme/src/json.rs`. Any pinned expectation elsewhere that changes is reported to the Lead, not re-blessed by the worker.

### T5 — Status documents contradict the code and each other (P1 for the README IME claim, otherwise P2)
- `README.md` marks "Text input + IME" and accessibility as Stable; `MANUAL_VALIDATION.md` says NOT YET MANUALLY VALIDATED. `AGENTS.md` forbids the IME claim.
- Module counts: README 200, STATUS 199, tree 205. `project-status.yaml` contradicts the code in four places. `.gitignore` misses `result_*.md` and `.sites-runtime/`. `LICENSES.md` row 6 and `todos.md:861` are stale.
- Write set: `README.md`, `README-zhtw.md`, `docs/status/STATUS.md`, `docs/status/project-status.yaml`, `docs/guides/LICENSES.md`, `.gitignore`, and the single stale line in `docs/status/todos.md`.

### T6 — Published crates carry no licence file (P1 for a first publish, OBSERVED)
- No `LICENSE-*` under `crates/*/`; `scripts/check_package.py` does not check.
- Expected: both licence files in every library crate, byte-identical to the root copies, and a `check_package.py` rule that fails when one is missing, differs, or is absent from the package file list.
- Write set: `crates/*/LICENSE-MIT`, `crates/*/LICENSE-APACHE`, `scripts/check_package.py`, `scripts/tests/`.

### Lead
- `.agents/ownership.json`, `docs/agent-team/ROADMAP.md`, `docs/status/todos.md` (065 section), `docs/status/optimization-checklist-20261110.md` (re-verified status), `docs/team/roadmap-065/*`.

## Non-goals
GPU layer opacity (A2), AccessKit platform adapter (A3), `max_lines` (A5), all performance items (B1, B3–B6: no allocation counter or layered benchmark exists yet), `text_field` wiring (C1), clipboard (C3), DatePicker payload (C4), closed-Dialog layout and accessibility, overlay hit/paint metrics, preedit cursor units, crate renaming (D2, owner decision), any release.

## Gates
Per task: fmt, clippy `-D warnings` and tests for the touched crate. At the end, on the integrated head: `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` (or the changed-file gate if the workspace has a pre-existing baseline), `cargo test --locked --workspace`, `python scripts/check_package.py`, `python scripts/verify_sdk.py --profile cpu`.

## Manual validation (all NOT_RUN in this batch)
Windows 注音 IME with Backspace during composition; screen reader on an open Modal; real-window Modal in `apps/acme-gallery`.
