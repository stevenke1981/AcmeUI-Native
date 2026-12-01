# ROADMAP 066 — Brief: x86 Intel/AMD wgpu Hardening, True GPU Layer Opacity & Overlay Rendering

- **Date:** 2026-12-01
- **Base Branch / SHA:** `master` @ `08df210`
- **Working Branch:** `sdk/roadmap-066-x86-rendering-gui`
- **Execution Mode Target:** `multi-agent-disjoint-workers` (Lead + 3 parallel specialist workers T1, T2, T3 + 1 read-only Independent Reviewer)

## Goal
Improve `AcmeUI-Native` so GUI components render and display reliably across Intel/AMD x86 GPU & CPU environments, close GPU group-opacity (`BeginLayer`/`EndLayer`) parity with `acme-render-cpu`, honor `TextMeasureSpec::max_lines` in layout, and render/hit-test modal scrims and open menus cleanly using theme tokens.

## Task Assignments & Disjoint Write Leases

### T1 — GPU/Rendering (`acme-render-wgpu`)
- **Role:** `rendering`
- **Exclusive Write Lease:**
  - `crates/acme-render-wgpu/src/surface.rs`
  - `crates/acme-render-wgpu/src/pipelines.rs`
  - `crates/acme-render-wgpu/src/batch.rs`
  - `crates/acme-render-wgpu/src/draws.rs`
  - `crates/acme-render-wgpu/src/quad.wgsl`
  - `crates/acme-render-wgpu/src/text.wgsl`
  - `crates/acme-render-wgpu/src/golden.rs`
  - `crates/acme-render-wgpu/src/tests.rs`
  - `crates/acme-render-wgpu/src/renderer/mod.rs`
  - `crates/acme-render-wgpu/src/renderer/state.rs`
  - `crates/acme-render-wgpu/src/renderer/init.rs`
  - `crates/acme-render-wgpu/src/renderer/recovery.rs`
  - `crates/acme-render-wgpu/src/renderer/frame.rs`
- **Scope & Acceptance Criteria:**
  1. x86 Intel/AMD instance/adapter fallback (`Backends::PRIMARY | Backends::GL`, `HighPerformance` -> `LowPower` -> `None` -> `force_fallback_adapter: true`), shared between `init.rs` and `recovery.rs` with zero duplicated logic.
  2. iGPU-safe `DeviceDescriptor` limits (`downlevel_webgl2_defaults().using_resolution(adapter_limits).using_alignment(adapter_limits)` with `max_non_sampler_bindings` capped at `.min(4096)` to avoid excessive D3D12 descriptor-heap allocations on Intel/AMD iGPUs).
  3. Capability-validated swapchain format (`Non-sRGB` preferred if supported, else `sRGB` fallback; validated `alpha_mode`; `PresentMode::Fifo` fallback to `caps.present_modes[0]`), plus WGSL `override surface_is_srgb: bool = false` in `quad.wgsl` / `text.wgsl` + `pipelines.rs` specialization constants.
  4. Consecutive `wgpu::Error::Validation` failure escalation (`3` consecutive validation errors -> `device_lost_flag = true`), reset on successful `Device` error callback reset / `on_device_lost`.
  5. True GPU `BeginLayer`/`EndLayer` group opacity (Checklist A2): preserve `pub fn compile_scene` intact; add `pub(crate) enum RenderOp` and `try_compile_ops` (`MAX_GPU_LAYERS = 16`), pooled offscreen `LayerTarget`s with premultiplied Porter-Duff alpha composition (`BlendState::PREMULTIPLIED_ALPHA_BLENDING`), and faithful preservation of clip/scissor stacks across layers.
  6. Fix stale doc example in `golden.rs`.
  7. Add unit tests (including `BeginLayer`/`EndLayer` batching, adapter/format selection, validation escalation) and `#[ignore]` offscreen GPU + WARP pixel readback tests verifying overlapping layer group opacity parity against CPU compositing.

### T2 — Rust Core Layout (`acme-layout`)
- **Role:** `core`
- **Exclusive Write Lease:**
  - `crates/acme-layout/src/lib.rs`
- **Scope & Acceptance Criteria:**
  1. Honor `TextMeasureSpec::max_lines` in `LayoutEngine::compute_with_text` (`None`, `Some(0)`, `Some(N)`), clamping shaped height proportionally and consistently with `spec.line_height` / shaped line count.
  2. Add RED -> GREEN unit tests covering `None`, `Some(0)`, `Some(N)` with explicit newlines, narrow wrapping, CJK text, and emoji.

### T3 — UI/UX Widget Bridges (`acme-widgets` & `acme-ui` docs)
- **Role:** `ui-ux`
- **Exclusive Write Lease:**
  - `crates/acme-widgets/src/painter_bridge.rs`
  - `crates/acme-widgets/src/hit_bridge.rs`
  - `crates/acme-ui/src/overlay/modal.rs` (doc comment update only)
- **Scope & Acceptance Criteria:**
  1. Pass `&WidgetLayoutContext` through `hit_bridge.rs` overlay geometry resolution (updating `build_hit_layer_with_binding` and adding additive `build_hit_layer_with_context`, eliminating `default_layout_context()` drift).
  2. Paint themed scrim for open modal `Dialog` (`d.open && d.modal`) using derived theme tokens (zero hardcoded colors), preserving existing closed `Dialog` layout tests; add additive `paint_widget_tree_with_viewport` with root-node viewport fallback in `paint_widget_tree`.
  3. Paint open `Menu` container + menu items + separators + disabled items using `Theme` tokens (`painter_bridge.rs`) and add per-item hit testing for open `Menu` using shared `resolve_menu_geometry` (`hit_bridge.rs`).
  4. Update `crates/acme-ui/src/overlay/modal.rs` `backdrop()` doc comment to accurately state backdrop scrim behavior for open modals and layout/scrim scope.
  5. Add RED -> GREEN unit tests covering context-aware dialog hit rects, modal scrim paint emission, open menu painting + separators/disabled items, and open menu per-item hit testing.

### Lead (`lead`)
- **Shared / Integration Write Lease (ONLY after T1, T2, T3 finish):**
  - `crates/acme-platform/src/lib.rs` (optional end-to-end CPU overlay/layer parity test if beneficial)
  - `docs/team/roadmap-066/REPORT.md`
  - `docs/team/roadmap-066/logs/*`
  - `docs/agent-team/ROADMAP.md`
  - `docs/status/todos.md`
- **Explicitly Untouched Files:**
  - `Cargo.toml`, `Cargo.lock`, `crates/acme-core/src/scene.rs`
  - Pre-existing untracked files (`docs/status/optimization-checklist-20261110.md`, `docs/team/optimization-audit-20261110/`, `docs/team/roadmap-012/evidence/`)

## Non-Goals
- Modifying public signatures of existing APIs in breaking ways (all additions in `hit_bridge` / `painter_bridge` / `batch.rs` are additive).
- Collapsing closed `Dialog` layout rects (explicitly deferred to protect existing `modal_tests.rs` layout assertions).
- Claiming physical Intel/AMD iGPU, Linux Mesa, Traditional Chinese IME, or screen reader hardware verification (must be recorded as `NOT_RUN` unless physically tested).

## Rollback Plan
- All work lives on branch `sdk/roadmap-066-x86-rendering-gui`. Reverting or deleting the branch restores `master` (`08df210`) untouched.
