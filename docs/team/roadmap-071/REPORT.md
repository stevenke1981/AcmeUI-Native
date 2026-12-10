# ROADMAP 071 — WCAG theme-pack follow-ups

All four follow-ups pass automated acceptance on the uncommitted working tree. Coverage includes 12 registered packs in light and dark modes and both built-in defaults (26 palettes). Claude Opus 5.5 lead review is pending. [Brief](BRIEF.md) · [Token changes](token-changes.md) · [Gate logs](logs/)

## Execution

Codex CLI 0.174, model `gpt-6.2-astra`, high reasoning, OpenAI API, single writer. Branch `sdk/roadmap-071-wcag-followups`, base `6b132ca923db31ff1ee2586db26430fc17bd6fa6`. Windows 11 Pro 10.0.22631, `x86_64-pc-windows-gnu`, Rust/Cargo 1.88.0, Python 3.15.2. The pinned toolchain, CPU renderer and preview tools were available locally. All Cargo builds used debug/test profiles.

## Changes and regression evidence

| Task | Implementation and affected files | Red → green |
|---|---|---|
| A · Soft badges | `crates/acme-ui/src/lib.rs` resolves the existing soft text role on its actual soft fill. A passing status colour stays exact. For a failing pair, six bisection checks choose an 8-bit tint toward a readable theme ink. `crates/acme-ui/src/foundations/badge.rs` adds **`BadgeBuilder::build_with_theme(&Theme)`**, the only new public API. The explicit theme supplies both Card fill and Label ink. Existing `build()` and `From` use the default light theme. | 36/104 original pairs below 4.5:1. All **104/104** final pairs pass. The lowest is Gruvbox light Warning at **4.5056:1**. The headless Overlay test also checks the actual quad and nonempty glyph run. [Red](logs/a-red.txt) · [Green](logs/a-green.txt) |
| B · Button states | `crates/acme-theme/src/lib.rs` and `src/packs/{high_contrast,material,windows10,windows11}.rs` change **18 state tokens**. The existing state rule runs for every palette. The six failing modes were default dark, high-contrast dark, material dark, Windows 10 dark, and Windows 11 light and dark. Several old pressed fills moved toward the ink even when their distance from rest exceeded 1.15. | 12 failing primary/danger families across the six modes. All **104/104** hover/pressed fills give ordered feedback away from the rest ink. Minimum step **1.1553:1**. Lowest painted state-text contrast **5.2553:1**. [Red](logs/b-red.txt) · [Green](logs/b-green.txt) |
| C · Primary and info | The same theme files plus `src/packs/gruvbox.rs` change **11 info tokens**. `crates/acme-ui/src/charts/contrast_tests.rs` now requires the painted primary and info bars to use their named tokens and meet the existing chart distance of 0.10 in normalized sRGB. The metric accounts for hue differences at similar luminance. Surface and background contrast are checked separately. | The red test found nine identical registered pack-modes, the identical built-in default light, and Gruvbox light at **0.0941**. All **26/26** final distances are at least **0.10196**. Lowest info graphic contrast on either supporting surface **3.0433:1**. [Red](logs/c-red.txt) · [Green](logs/c-green.txt) |
| D · Design System example | The base already assigned `PrimaryForeground` to “w_full + h_full”. `apps/acme-gallery/src/main.rs` now declares it directly on the Label builder. `apps/acme-gallery/src/shell_contrast_tests.rs` locates the scrolled demo by key and checks its painted primary quad and the glyphs inside it. | A temporary `Foreground` mutation failed with dark ink on default light. The restored token passed in **26/26** palettes. Lowest contrast **4.5285:1**. During test development a broad selector included a later section label. The final selector ties the text run to the demo quad and its bounds. [Mutation red](logs/d-red.txt) · [Green](logs/d-green.txt) |

Four tests were added (two UI and two Gallery). The existing state and chart gates were strengthened. All 104 historical 062 token entries remain checked. One hundred retain their exact 062 values. The three newer pressed colours and Gruvbox dark info have explicit replacement-value checks, replayable historical ratios and live 062 safety margins. Gruvbox dark retains its shared primary/focus-ring teal.

The serialized theme has **29 changed values** (18 states and 11 info). The ledger separately lists **45 final derived soft inks** that differ from base, including changes inherited from info. Both built-in and registered-theme JSON round trips pass. The nine-row `wcag_report` audits theme-owned pairs. The badge gate lives with the component-owned ink resolver. The work adds no public core API or breaking change.

## Gallery evidence

The Overlay page ends with four real Badge widgets and labeled Primary/Info swatches. The headless test exercises the page, scrolls the section into view, and checks each active theme's scene commands. [Red](logs/overlay-red.txt) · [Green](logs/overlay-green.txt)

| CPU preview | Light | Dark |
|---|---|---|
| Windows 11 | [PNG](evidence/windows11-light.png) | [PNG](evidence/windows11-dark.png) |
| Gruvbox | [PNG](evidence/gruvbox-light.png) | [PNG](evidence/gruvbox-dark.png) |

`python docs/team/roadmap-071/preview.py` reproduces these 376 × 132 crops of the 920 × 540 Gallery at 1×. All four were visually inspected. The heading, four complete labels and two named swatches are visible, with equal badge gaps, aligned swatches, and no clipping. The two Gruvbox light swatches remain close in hue and carry separate labels. [Capture log](logs/previews.txt)

Author visual assessment against the project rubric: composition 5/5 (two clear rows), readability 5/5 (all six labels visible), colour 4/5 (subtle swatch separation), spacing 5/5 (consistent gutters), identity 5/5 (pack surfaces and semantic fills preserved). Motion/interaction is N/A for the static sample. Weighted **95.29/100**, zero critical defects observed in these crops. Independent visual review remains pending.

## Gates

Counts are passed / failed / ignored, including doctests. Suites overlap across commands.

| Gate | Status | Actual result |
|---|---|---|
| [Theme](logs/test-theme-final.txt) | PASS | 55 / 0 / 0 |
| [Widgets](logs/test-widgets.txt) | PASS | 225 / 0 / 0 |
| [UI with all features](logs/test-ui.txt) | PASS | 969 / 0 / 2 |
| [Overlay Gallery, acme-ui-gallery](logs/test-ui-gallery.txt) | PASS | 210 / 0 / 0 |
| [acme-gallery](logs/test-gallery.txt) | PASS | 47 / 0 / 1 |
| [Format](logs/fmt-final.txt), [targeted check](logs/targeted-check.txt), [five-package all-targets Clippy](logs/clippy-targeted-final.txt) | PASS | 3 commands, exit 0. Clippy ran with all features and `-D warnings`. |
| [Workspace tests](logs/workspace-test-final.txt) | PASS | 2353 / 0 / 14 |
| [Workspace all-targets Clippy](logs/workspace-clippy-final.txt) | PASS | Exit 0 with `-D warnings`. |
| [Offline SDK consumer](logs/sdk-consumer.txt), [debug build](logs/sdk-consumer-build.txt) | PASS | 24 / 0 / 0 across four test binaries. Build exit 0. |
| [SDK CPU profile](logs/cpu.txt) | PASS | 3 / 3 checks (fmt, tests, Clippy). Renderer tests 87 / 0 / 1. |

The original `examples/sdk-consumer/Cargo.lock` was a pre-existing ignored local file with a different hash from the workspace lock. To exercise CI's fresh seed safely, all seven tracked consumer files were copied byte-for-byte into `target/roadmap-071-consumer`, where their relative paths resolve to the same workspace crates. The workspace lockfile was copied there before the offline test. Both original lockfile hashes matched preflight after the run.

## Handoff

**Pending** — Claude Opus 5.5 lead review. **NOT_RUN** — manual Traditional Chinese IME, screen reader, real-window interaction and GPU rendering. No automated gate is blocked. Delivery is an uncommitted working tree with command tails under `logs/` and four PNGs under `evidence/`.

## Lead review and integration (Claude Opus 5.5)

- The OpenAI API credits ran out (`credit_balance_exhausted`) after Codex wrote this report, so Codex did not update `docs/status/todos.md` or `docs/agent-team/ROADMAP.md`. The lead added the 071 section and row, closed the ROADMAP 062 follow-up line, and marked ROADMAP 070's re-review as done.
- Reviewed and accepted:
  - `soft_status_ink` derives a theme-relative ink only when the status colour fails 4.5:1 on its soft fill, so no hardcoded colours are added.
  - `BadgeBuilder::build()` is unchanged; it still uses the default light theme.
  - The token retunes are recorded value by value in [token-changes.md](token-changes.md).
- Gates on the integrated tree:
  - `cargo fmt --all -- --check`: PASS
  - workspace clippy `-D warnings`: PASS
  - `cargo test --workspace`: **2353 passed / 0 failed / 14 ignored**
  - sdk-consumer, run as CI does: **24 passed / 0 failed**
  - `verify_sdk --profile cpu`: 3/3 PASS
