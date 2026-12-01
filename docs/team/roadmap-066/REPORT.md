# ROADMAP 066 — Report: x86 Intel/AMD wgpu Hardening, True GPU Layer Opacity & Overlay Rendering

- **Base:** `master` (`08df210bfc0b164999c1798a56b2169ef082bbc6`)
- **Branch:** `sdk/roadmap-066-x86-rendering-gui`
- **State:** Complete locally; committed in a single scoped commit on branch `sdk/roadmap-066-x86-rendering-gui` (not pushed, not merged). Manual Intel/AMD physical iGPU, Linux Mesa, 注音 IME, screen reader, and real-window Gallery screenshot passes are `NOT_RUN`.
- **Execution Mode:** `multi-agent-disjoint-workers` (Lead + 3 parallel specialist workers T1, T2, T3 with strictly disjoint write sets) + `independent-reviewer` (`research` subagent, read-only, zero edits).
  - **Lead:** Branch/brief setup, parallel integration checks, resolution of independent reviewer P1/P2 findings (`hit_bridge.rs`, `painter_bridge.rs`, `prelude.rs`, `surface.rs`, `recovery.rs`, `tests.rs`), full milestone gate suite, documentation, and scoped commit. *(Note: Lead review fixes were verified by all post-edit milestone gates and new RED→GREEN unit tests, and have not undergone a second independent review pass.)*
  - **T1 (`rendering`):** `crates/acme-render-wgpu` (13 leased files).
  - **T2 (`core`):** `crates/acme-layout/src/lib.rs` (1 leased file).
  - **T3 (`ui-ux`):** `crates/acme-widgets/src/{painter_bridge,hit_bridge}.rs` + `crates/acme-ui/src/overlay/modal.rs` doc comment (3 leased files).
  - **Independent Reviewer (`verification`, read-only):** Audited full `git diff master`, dependencies, `wgpu 29.0.4` / `naga 29.0.4` internals, theme token compliance, and `AGENTS.md`.
- **Host / Toolchain (`logs/env.txt`):**
  - `rustc 1.88.0 (6b00bc388 2025-06-23)` (`host: x86_64-pc-windows-gnu`, `LLVM 20.1.5`)
  - Host hardware (`WMIC/CIM`): AMD Ryzen 9 3900X 12-Core Processor (x86_64) + NVIDIA GeForce RTX 3060 (Vulkan `DiscreteGpu`) + Microsoft Basic Render Driver (`Dx12`, WARP `Cpu`).

---

## Changes Summary

| Task | Scope | Key Changes & Tests |
|---|---|---|
| T1 (`acme-render-wgpu`) | x86 Intel/AMD wgpu hardening & GPU layer opacity (Checklist A2, `golden.rs` docs) | `create_instance` (`Backends::PRIMARY \| GL`), `ADAPTER_FALLBACK_ORDER` (`(HighPerformance,false) -> (LowPower,false) -> (None,false) -> (None,true)`), `igpu_safe_limits` (`downlevel_webgl2_defaults` + resolution/alignment + `max_non_sampler_bindings <= 4096`), capability-validated swapchain format/alpha/present selection, WGSL `override surface_is_srgb: bool = false` in `quad.wgsl`/`text.wgsl` + separate `surface_pipelines`/`offscreen_pipelines`, `LoadOp::Clear` linearization, 3-error consecutive `Validation` escalation + healthy-frame reset, true GPU `BeginLayer`/`EndLayer` group opacity (`try_compile_ops`, `MAX_GPU_LAYERS = 16`, pooled `LayerTarget`s, `BlendState::PREMULTIPLIED_ALPHA_BLENDING`, independent `ClipStack` preserved across layers, `compile_scene` preserved unchanged), fixed `golden.rs` doctest; added unit + `#[ignore]` offscreen NVIDIA/WARP pixel parity tests (serialized via `GPU_TEST_LOCK`). |
| T2 (`acme-layout`) | `TextMeasureSpec::max_lines` (Checklist A5) | Implemented `max_lines` (`None`, `Some(0)`, `Some(n)`) in `LayoutEngine::compute_with_text` using proportional line clamping in `f64` while preserving `known.height` override precedence and intrinsic `width`; added 5 RED→GREEN tests covering newlines, narrow wrapping, CJK (`Character`/`Word`), emoji, DPI `2.0`, empty text, fractional/fallback line heights, and `Style::height`/`AlignItems::Stretch`. |
| T3 (`acme-widgets`, `acme-ui` docs) | Context-consistent overlay hit testing, Modal scrim, open `Menu` chrome & hit testing | Threaded `&WidgetLayoutContext` through `collect_hit_regions` + added `build_hit_layer_with_context` and updated `build_hit_layer_with_binding`; painted themed `Dialog` backdrop scrim (`dialog_scrim_color` from `theme.shadows.xl.color` / `theme.mode`, zero color literals) via `paint_widget_tree_with_viewport` + root fallback without altering closed `Dialog` layout; extracted shared `pub(crate) resolve_menu_geometry`, painted open `Menu` container/items/separators/disabled chrome from `Theme` tokens and registered per-item hit regions (`enabled`, `CursorHint::Pointer`/`NotAllowed`, item `tag`); updated `ModalBuilder::backdrop` docstring. |
| Lead Fixes | Reviewer P1-1, P1-2, P2-1, P2-2, P2-3, P2-5 | Threaded `active_z` + `next_overlay_z` in `hit_bridge.rs` so open `Menu`/`Popover` inside a `Dialog` receive hits above dialog blocking Z (`32 > 31`); added `build_hit_layer_with_context_and_scroll` and `paint_widget_tree_with_viewport_and_scroll`; re-exported the four new helpers in `prelude.rs`; moved `.with_env()` after default `backends` so `WGPU_BACKEND` overrides work; guarded `select_surface_format` against linear float/HDR formats (`Rgba16Float`) shadowing 8-bit swapchains; switched `finish_healthy_frame` to `compare_exchange` and kept `SurfaceStatus::Suspended` if `on_device_lost` runs while minimized. |

---

## Independent Review Findings & Dispositions

- **P0:** None found.
- **P1 / P2 Dispositions:**

| Finding | Severity | Disposition |
|---|---|---|
| Open `Menu`/`Popover` inside a `Dialog` pushed `HitZLayer::Overlay` (`20`) beneath `Dialog` Z (`30`/`31`), blocking clicks | P1 | **Fixed by Lead** (`crates/acme-widgets/src/hit_bridge.rs`): added `next_overlay_z` + threaded `active_z` across `collect_hit_regions` / `collect_table_grid_cell`; verified RED→GREEN by `open_menu_and_popover_inside_dialog_receive_hits_above_dialog_blocking_layer`. |
| `build_hit_layer_with_scroll` dropped custom `WidgetLayoutContext`, and neither `hit_bridge` nor `painter_bridge` combined `context`/`viewport` + `scroll_offsets` | P1 | **Fixed by Lead** (`hit_bridge.rs`, `painter_bridge.rs`): added `build_hit_layer_with_context_and_scroll` and `paint_widget_tree_with_viewport_and_scroll`, aligned `open_menu_registers_per_item_hit_regions_and_blocks_disabled_or_separator`, and added scroll+context / scroll+viewport unit tests. |
| `surface::create_instance` applied `backends` after `.with_env()`, overriding `WGPU_BACKEND` | P2 | **Fixed by Lead** (`crates/acme-render-wgpu/src/surface.rs`): `.with_env()` moved after `{ backends: Backends::PRIMARY \| GL, .. }`. |
| `select_surface_format` could return linear float/HDR format (e.g. `Rgba16Float`) if listed first | P2 | **Fixed by Lead** (`surface.rs`, `tests.rs`): restricted `remove_srgb_suffix()` shortcut to `Bgra8UnormSrgb` / `Rgba8UnormSrgb` and prioritized 8-bit `UNORM`/`sRGB`; added unit assertions. |
| `finish_healthy_frame` check-then-store streak reset & `on_device_lost` while `size == (0, 0)` | P2 | **Fixed by Lead** (`surface.rs`, `renderer/recovery.rs`): atomic `compare_exchange` reset and `SurfaceStatus::Suspended` preservation when `(0, 0)`. |
| Enabled `MenuItem` quads share `surface_overlay` fill without text labels (`acme-widgets` has no `acme-text`); `resolve_menu_geometry` is `pub(crate)` | P2 | **Documented / Deferred** in `todos.md` (`ROADMAP 066` section). |
| New public `hit_bridge`/`painter_bridge` functions omitted from `prelude.rs` | P2 | **Fixed by Lead** (`crates/acme-widgets/src/prelude.rs`): re-exported all 4 new functions. |

---

## Milestone Verification Gates (`rustc 1.88.0`, run inside `F:\AcmeUI-Native`)

| Gate | Command | Result | Evidence Log |
|---|---|---|---|
| Formatting | `cargo fmt --all -- --check` | **PASS** (exit `0`) | [`logs/01-fmt.log`](logs/01-fmt.log) |
| Workspace Check | `cargo check --locked --workspace --all-targets` | **PASS** (exit `0`) | [`logs/02-check-workspace.log`](logs/02-check-workspace.log) |
| Feature Matrix (`acme-platform`) | `cargo check --locked -p acme-platform --no-default-features` | **PASS** (exit `0`) | [`logs/03-check-no-default.log`](logs/03-check-no-default.log) |
| Workspace Clippy | `cargo clippy --locked --workspace --all-targets -- -D warnings` | **PASS** (exit `0`, 0 diagnostics) | [`logs/04-clippy.log`](logs/04-clippy.log) |
| Workspace Tests | `cargo test --locked --workspace --no-fail-fast` | **PASS** (`54` suites, `2313 passed`, `0 failed`, `14 ignored`) | [`logs/05-test-workspace.log`](logs/05-test-workspace.log) |
| `acme-ui` All Features | `cargo test --locked -p acme-ui --all-features` | **PASS** (`4` suites, `950 passed`, `0 failed`, `2 ignored`) | [`logs/06-test-acme-ui-all-features.log`](logs/06-test-acme-ui-all-features.log) |
| GPU + WARP Pixel Parity | `cargo test --locked -p acme-render-wgpu -- --ignored --nocapture` | **PASS** (`6 passed`, `0 failed` on NVIDIA RTX 3060 Vulkan & Microsoft Basic Render Driver Dx12 WARP) | [`logs/07-test-wgpu-ignored.log`](logs/07-test-wgpu-ignored.log) |
| SDK CPU Profile | `python scripts/verify_sdk.py --profile cpu --output docs/team/roadmap-066/cpu-profile` | **PASS** (`3 of 3` checks) | [`cpu-profile/report.json`](cpu-profile/report.json) |
| Crate Packaging | `python scripts/check_package.py --allow-dirty` | **PASS** (`14` libraries; `--allow-dirty` due to pre-existing untracked docs) | [`logs/09-check-package.log`](logs/09-check-package.log) |

---

## Untested / `NOT_RUN` Scope
- Physical Intel UHD/Arc and AMD Radeon/RDNA x86 hardware (desktop & iGPU) — `NOT_RUN` (unavailable on host; hardware paths guarded via capability checks, iGPU limits, and WARP software fallback testing).
- Linux Mesa (`Vulkan`/`EGL`/`llvmpipe`) and macOS runtime execution — `NOT_RUN` (Windows x86_64 host only).
- Traditional Chinese (`注音`) IME manual validation, native screen reader (`AccessKit` / UIA), and real-window Gallery screenshot verification of Modal scrim / open `Menu` — `NOT_RUN`.
- Outside-click modal dismissal, closed `Dialog` zero-size collapsing, `MenuItem::submenu` rendering, and public `Menu` text label rendering remain follow-ups tracked in `docs/status/todos.md`.
