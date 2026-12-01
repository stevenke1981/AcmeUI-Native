# ROADMAP 065 — Report: audit follow-ups

- **Base:** master `354aabe9eb3fac326579b86992e452bc201479a4`.
- **Tested head:** `802fc3836ef4f606f8e1fa03ee773138e82ea5e1` on `sdk/roadmap-065-audit-hardening`. This report, the ROADMAP rows and the todos section are a later docs-only commit; `docs/agent-team/ROADMAP.md` and `docs/status/todos.md` were edited in the working tree while the gates ran (no Rust or script file was dirty).
- **State:** REVIEW complete, not pushed, no PR. Manual acceptance NOT_RUN.
- **Execution mode:** Claude Code agent team with independent workers (one git worktree each, one shared `target/`).
  - Fable 5.2 Lead: audit consolidation, brief, leases, integration (cherry-picks), review fixes, this report.
  - Audit (read-only): Sonnet 5.5 ×3 (checklist A, B, C), Haiku 5.5 (D, E, document drift), Opus 5.5 (fresh defect hunt).
  - Implementation: Opus 5.5 (T1, T2), Sonnet 5.5 (T3, T4, T6), Haiku 5.5 (T5).
  - Independent review: Opus 5.5, a worker that wrote none of the code. The review fixes were written by the Lead and have **not** been independently reviewed.

## Audit result

`docs/status/optimization-checklist-20261110.md` was written at `7171d4b`; 56 PRs later, 6 of its 29 items were already fixed (A1, A4, A6, B2, E3, E4), 3 were partly done (C2, C4, E5) and several claims were wrong. The re-verified table is at the top of that file (the file is untracked and was left untracked). The fresh hunt added 14 findings, 2 of them P1. All audit findings came from reading code.

## Changes

| Task | Change | RED → GREEN |
|---|---|---|
| T1 | `ModalBuilder::open(bool)` (default `false`); `backdrop` → `Dialog::modal`. Only new public API in the batch. | `logs/t1-red.txt`: open Modal registered no close region through `build_hit_layer`; `logs/t1-green.txt` |
| T2 | `handle_key` ignores every key except Escape while a preedit is active; `handle_keyboard_shortcut` returns real results. | `logs/t2-red.txt`: 8 of 12 new tests failed (cursor moved, selection changed, paste reported `true`); `logs/t2-green.txt` |
| T3 | Four label greys → `ColorToken::MutedForeground`; `Placeholder:` rustdoc on `qr_code` and 12 chart stubs; `tests/source_guards.rs`. | `logs/t3-red.txt` (4 failed) → `logs/t3-green.txt` |
| T4 | Scroll extent = max(children far edge + trailing padding, descendant extent, viewport); `parse_hex4` requires four hex digits. | `logs/t4-red.txt`: `left: 210.0, right: 220.0`; `\u+041` accepted → `logs/t4-green.txt`; no downstream expectation changed (`logs/t4-dependents.txt`) |
| T5 | README (EN, zh-TW), `STATUS.md`, `project-status.yaml`, `LICENSES.md`, `.gitignore`, one `todos.md` line. | documents only |
| T6 | Licence files in 14 library crates; `check_package.py` licence rule; 6 unit tests. | `logs/t6-red.txt`: all 14 crates failed → `logs/t6-green.txt` with `.crate` listings |
| Lead | `ownership.json` (unowned crates/apps, second Gallery entrypoint), CI self-test pattern `test_*.py`, `LICENSES.md`/`RELEASE.md` item 7, two `keys.rs` assertions that pinned the old dishonest return values. | — |

The worker logs were produced in uncommitted worktrees and do not record a commit SHA, toolchain or, in most cases, the command line; treat them as the authors' evidence, not as gate evidence. Two workers reported stale-artifact failures caused by the shared `target/`, which passed on rebuild. The gate evidence is the Lead run below.

## Independent review (Opus 5.5) and disposition

Verdicts before fixes: T1 ACCEPT_WITH_FOLLOWUP, T2 FIX_BEFORE_MERGE, T3 ACCEPT_WITH_FOLLOWUP, T4 FIX_BEFORE_MERGE, T5 FIX_BEFORE_MERGE, T6 ACCEPT.

| Finding | Severity | Disposition |
|---|---|---|
| `apps/gallery` never clears a preedit on IME-disabled or blur, so the new key guard could leave the field ignoring keys | P1, HYPOTHESIS (winit event order unverified) | Fixed in `802fc38`: `drop_stale_preedit` on `ImeDisabled` and focus loss, `cancel_preedit` on pointer and Tab blur; test `stale_preedit_is_dropped_so_editing_keys_work_again`. No separate RED run was saved for this test. |
| READMEs still claimed IME support without the caveat | P2 | Fixed: both bullets and the Gallery sentence carry "manual validation pending". |
| New theme test contained literal characters, not `\u` escapes | P2 | Fixed: real escapes, plus lone surrogate and truncated escape cases. |
| Read-only field with a preedit lost navigation | P2 | Fixed: read-only fields are not guarded; test `readonly_field_with_a_preedit_stays_navigable`. |
| Modal `open`/`backdrop` docs omitted remaining limits | P2 | Fixed (docs). The limits themselves are follow-ups. |
| Colour source guard could be bypassed | P2 | Tightened (cut at the test module, more literal forms). Still a fixed file list. |
| `project-status.yaml` self-contradiction; module count 205 included a test helper | P2 | Fixed: one count, 204 public modules, in both READMEs, their category tables and `STATUS.md`. |
| `LICENSES.md` local install command did not match the CI pin | P2 | Fixed. |
| No CHANGELOG entries | P2 | Added. |
| `295a2fa` fails its own crate tests until `785cb7f` | P2 | Not squashed; the branch is unpushed and the two commits are adjacent. Squash-merge or squash before pushing. |
| `8c6e28c` touched `RELEASE.md` and `cpu-renderer.yml` outside any write set | P2 | Accepted as Lead edits; recorded here. |
| Gallery `.open(self.modal_visible)` is not evidence (own renderer, always `true`) | P2 | Accepted: Gallery evidence N/A. Only the `acme-ui` bridge tests prove T1. |
| Absolutely positioned Stack children get trailing padding | P2, HYPOTHESIS | Comment corrected; behaviour unchanged and untested. Follow-up. |
| `qr_code` label text, pie/donut/scatter ignored options, label colour precedence differs between the two apps | P2 | Follow-ups in `todos.md`. |

## Gates (Lead, Windows, rustc 1.88.0, `logs/env.txt`)

Run on `802fc38`, sequentially, in the main working tree. Raw logs with command, timestamps and exit code are in `logs/`.

| Check | Status |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo check --locked --workspace --all-targets` | PASS |
| `python scripts/check_changed_clippy.py` | PASS |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | PASS, 0 diagnostics |
| `cargo test --locked --workspace --no-fail-fast` | PASS: 54 suites, 2290 passed, 0 failed, 12 ignored (base: 52 suites, 2263 / 0 / 12) |
| `cargo test --locked -p acme-ui --all-features` | PASS: 950 passed, 0 failed, 2 ignored |
| `python -m unittest discover -s scripts/tests -p "test_*.py"` | PASS, 13 tests |
| `python scripts/check_package.py --allow-dirty` | PASS, 14 libraries (`--allow-dirty` because of untracked files) |
| `python scripts/verify_sdk.py --profile cpu` | PASS, 3 of 3; evidence in `cpu-profile/report.json` |
| GitHub CI on this branch | NOT_RUN (not pushed) |
| macOS / Linux | NOT_RUN |
| `cargo doc` warning count against base | NOT_RUN (T3 worker saw 19 pre-existing warnings, none in touched files) |
| Benchmarks | NOT_RUN (no performance change claimed) |

## Manual validation — all NOT_RUN

- Windows 注音 IME: Backspace and arrows during composition; keys after the IME is switched off or the window is deactivated mid-composition. The T2 change is library behaviour; nothing here shows that IME input works.
- Screen reader on an open Modal.
- A real-window Modal through the widget bridges (no app in the repository renders one that way).
- GPU: the A1 regression test stays `#[ignore]` and does not run in CI.

## Risks

- A host that leaves a stale preedit on a focused, editable field will see keys ignored until Escape. `apps/gallery` and `apps/acme-gallery` clear it; third-party hosts must do the same (documented on `handle_key`, CHANGELOG).
- `ScrollMetrics` grows by the trailing padding for overflowing padded scroll containers; no in-repo expectation changed, external layouts may scroll slightly further.
- Hosts that treat `handle_keyboard_shortcut`'s result as "event handled" now pass Ctrl+C/Ctrl+V through when nothing happened.
- Licence copies packaged from a Windows checkout with CRLF conversion contain CRLF; publish from an LF checkout.

## Next batch (one concrete proposal)

Dialog correctness end to end: a closed Dialog lays out as zero size and is absent from the accessibility tree; hit testing uses the same theme metrics as painting; Modal paints a scrim and dismisses on outside click; add a Modal page that goes through the widget bridges so there is real-window evidence. Write set: `crates/acme-widgets/src/{lib,hit_bridge,painter_bridge}.rs`, `crates/acme-accessibility/src/lib.rs`, `crates/acme-ui/src/overlay/modal.rs`, one Gallery page.
