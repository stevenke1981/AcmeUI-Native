# AcmeUI Native

**Rust-native declarative desktop UI runtime — powered by wgpu.**

> **🌐 Languages:** [English](README.md) · [繁體中文](README-zhtw.md)

![Concept illustration of AcmeUI Native's declarative UI and GPU rendering pipeline](docs/assets/acmeui-native-hero.webp)

*Concept illustration — not a Gallery screenshot.*

---

## What is AcmeUI Native?

AcmeUI Native is a **Rust-native desktop UI framework** that renders via **wgpu** (DirectX 12 / Vulkan / Metal). It is the independent runtime successor path for AcmeUIKit — **without GPUI dependency**.

It combines:

- **Declarative widget trees** — build UIs with a builder DSL (column, row, button, label…)
- **Flexbox layout** — via Taffy
- **GPU-accelerated rendering** — batched quads, rounded rects, borders, clips, textures
- **CJK + emoji text** — cosmic-text shaping with glyph atlas
- **Traditional Chinese IME** — preedit/commit, caret geometry and candidate-window placement are implemented and covered by automated tests; **manual 注音 validation is still pending**
- **Semantic design tokens** — light/dark/high-contrast themes
- **AccessKit accessibility** — retained-ID tree bridge; manual screen-reader acceptance pending
- **Animation engine** — tween/ease/bounce/yoyo/loop
- **204 component source modules** — via `acmeui-ui` (shadcn/ui + Material UI + Ant Design inspired)

### Default Template (acmeui-ui 0.2.0)

New applications can start from the built-in semantic template and prelude:

```rust
use acmeui_ui::prelude::*;

let view = default_template("Dashboard")
    .subtitle("A calm, consistent starting point")
    .child(card::<AppMessage>().build())
    .build();
```

For an Apple-inspired shell with quieter spacing and a more restrained
hierarchy, use `apple_template("Dashboard")` from the same prelude.

Platform presets are also available: `windows11_template("Dashboard")` and
`ubuntu25_template("Dashboard")`. Use `native_template("Dashboard")`,
`native_theme(...)`, and `native_button(...)` when the same component tree should
automatically adopt Windows, macOS, Linux, Android, iOS, or Web defaults.

The template provides a stable root key, semantic light theme defaults, and a
token-driven surface for composing foundations, inputs, layout, and overlay
components. See [`DEFAULT_TEMPLATE.md`](docs/architecture/DEFAULT_TEMPLATE.md).

### Architecture

```text
App → WidgetNode DSL → Retained Tree → Taffy Layout → Scene → wgpu → OS Surface
```

| Layer | Crate | Role |
|-------|-------|------|
| UI Components | `acmeui-ui` | 204 component source modules (Slider, Switch, DatePicker, Toast, Dock, Masonry, FileUpload, VideoPlayer, Heatmap, MobileCard …) |
| Widget Primitives | `acmeui-widgets` | WidgetNode enum, builder DSL, overlay manager, visual states |
| Text Editing | `acmeui-textinput` | Cursor, selection, clipboard, IME preedit/commit, undo/redo |
| Layout | `acmeui-layout` | Taffy-based flexbox layout engine |
| Text | `acmeui-text` | cosmic-text shaping, glyph atlas, CJK + emoji fallback |
| Theme | `acmeui-theme` | Semantic color tokens V1 + V2, light/dark/high-contrast |
| Animation | `acmeui-animation` | Tween engine, easing, yoyo, delay, loop |
| Rendering | `acmeui-render-wgpu` | GPU surface lifecycle, batched rect/path rendering, clip stack |
| Platform | `acmeui-platform` | winit event loop, Application trait, WindowId, IME, GPU recovery hook |
| Accessibility | `acmeui-accessibility` | AccessKit bridge, focus management, action routing |
| Core | `acmeui-core` | Tree, geometry, events, scene model — platform-independent |
| DevTools | `acmeui-devtools` | Widget inspector, layout debugger, frame metrics, surface status |

### Gallery Apps

| App | Package | Purpose |
|-----|---------|---------|
| `apps/gallery` | `acme-gallery` | Primary demo — 8-category navigation, live data/nav demos (Tree, Table, DataGrid, VirtualList), screenshot mode |
| `apps/acme-gallery` | `acme-ui-gallery` | V2 showcase for the `acmeui-ui` component library |
| `apps/playground` | `playground` | Minimal dev sandbox for quick experiments |
| `apps/benchmark` | `benchmark` | Headless layout/reconciliation/frame-build benchmarks |

### Gallery Preview

![AcmeUI Native Gallery rendering Traditional Chinese, emoji, theme controls, and DPI content](docs/gallery-smoke.png)

*Captured from the real `acme-gallery` application; visual sign-off for every
theme and interaction remains tracked separately.*

---

## CPU Software Renderer

AcmeUI now includes a headless software rasterizer (`acmeui-render-cpu`) and a
native-window presenter using `softbuffer`. The existing `wgpu` renderer remains
the default; if GPU initialization or recovery fails, the platform runtime
attempts to switch to CPU rendering.

Force software rendering on Windows:

```powershell
$env:ACME_RENDER_BACKEND = "cpu"
cargo run -p acme-gallery
Remove-Item Env:ACME_RENDER_BACKEND
```

Or on macOS/Linux:

```bash
ACME_RENDER_BACKEND=cpu cargo run -p acme-gallery
```

Run CPU-only rendering tests with `cargo test -p acmeui-render-cpu`.
CPU rasterization supports ordered quads, rounded borders, images, clipping,
pre-rasterized glyphs and opacity layers. It has different performance and
anti-aliasing characteristics from wgpu. Real-device visual validation remains
required; see [CPU Renderer plan](docs/plans/P1-cpu-renderer.md).

---

## Quick Start

### Prerequisites

- **Rust** 1.88+ (MSRV, edition 2024; pinned by `rust-toolchain.toml`)
- **Desktop targets:** Windows 10/11, macOS, and Linux
- A backend supported by wgpu: **DirectX 12**, **Metal**, **Vulkan**, or **WebGPU**

### Run the Gallery

```powershell
cargo run -p acme-gallery
```

The Gallery demonstrates: rectangles, rounded borders, clipped scrolling, cosmic-text rendering (English, Traditional Chinese, emoji), light/dark theme toggle, IME input (not yet manually validated), and interactive Tree/Table/DataGrid/VirtualList demos.

### Run the V2 Showcase

```powershell
cargo run -p acme-ui-gallery
```

### Validate

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Using the Component Library

`acmeui-ui` is a typed, declarative component layer. A component is built in
three stages: choose a builder, configure it with chainable methods, then add
the resulting `WidgetNode<M>` to a parent container. The application owns the
message enum and state; components emit messages through `on_click` or other
event methods.

### 1. Add the crate and select features

```toml
[dependencies]
acmeui-ui = { path = "crates/acme-ui", features = ["foundations", "inputs", "layout", "overlay"] }
```

The four feature families above are enabled by default. Add `desktop`,
`charts`, `mobile`, or `browser` only when needed. This keeps compile time and
binary size predictable.

### 2. Compose a screen

```rust
use acmeui_ui::prelude::*;

#[derive(Clone, Debug, PartialEq)]
enum AppMessage {
    Save,
    Cancel,
}

fn settings_view() -> WidgetNode<AppMessage> {
    let actions = row::<AppMessage>()
        .gap(8.0)
        .child(button("cancel", "Cancel").on_click(AppMessage::Cancel))
        .child(button("save", "Save").primary().on_click(AppMessage::Save))
        .build();

    default_template::<AppMessage>("Settings")
        .subtitle("Keep your workspace focused")
        .child(card::<AppMessage>().child(label("Preferences")).build())
        .child(actions)
        .build()
}
```

`column`, `row`, and `stack` are layout primitives. `card`, `label`, `button`,
and `scroll_view` are common foundation primitives. Every child is a node, so
the same composition model works for dialogs, forms, navigation, and pages.

### 3. Handle messages in the application

The builder does not mutate application state. Route emitted messages in your
application event/update layer:

```rust
match message {
    AppMessage::Save => state.save(),
    AppMessage::Cancel => state.close_settings(),
}
```

This keeps rendering deterministic: derive a new widget tree from state, let
the retained tree reconcile identity by keys, and render the resulting scene.
Use explicit keys for dynamic lists and interactive controls.

### 4. Choose a starter template

```rust
let view = default_template::<AppMessage>("Dashboard");
let apple = apple_template::<AppMessage>("Dashboard");
let windows = windows11_template::<AppMessage>("Dashboard");
let ubuntu = ubuntu25_template::<AppMessage>("Dashboard");
```

All templates expose `.subtitle(...)`, `.child(...)`, and `.build()`. They
provide spacing and hierarchy only; colors remain semantic theme tokens. The
stable root keys are `acmeui-default-template`, `acmeui-apple-template`,
`acmeui-windows11-template`, and `acmeui-ubuntu25-template`.

### 5. Use themes and tokens

```rust
let theme = default_theme();
let dark = Theme::dark();
assert!(theme.validate().is_ok());
```

Pass the active theme to the renderer/component resolution layer. Do not put
literal color values inside application widgets; use `ThemeColor` and the
semantic fields on `Theme` so light, dark, and high-contrast modes remain
consistent.

### 6. Find components and examples

- Foundations: labels, cards, badges, alerts, progress, calendar, lists.
- Inputs: buttons, text input, slider, select, date/time picker, checkbox,
  autocomplete, transfer, rating.
- Layout: forms, sections, toolbars, tabs, split panels, settings pages.
- Overlay: modal, drawer, dropdown menu, tooltip, toast, command palette.
- Optional families: desktop chrome, charts, mobile surfaces, browser media.

Run `cargo run --locked -p acme-ui-gallery` for the component showcase.
In **Foundations → Surface Finishes**, compare the metallic gradient and glass
reflection. Choose the High Contrast theme to see the solid finish. In
**Inputs → Segmented Control**, use the pointer or press F8, then use the arrow
keys to change the report period. Tab and Escape leave the group.

- Use [`SurfaceFinish`](crates/acme-ui/src/foundations/surface_finish.rs) with a
  Canvas swatch or `Painter`. Keep text on an opaque theme surface and select
  `Solid` for high contrast or reduced transparency.
- Use [`segmented_control`](crates/acme-ui/src/inputs/segmented_control.rs)
  with `selected` and `on_select` to keep selection in application state.
  Give reordered options a stable key with `keyed_item`. Delegate scoped
  arrow keys to `navigate`.

Run `cargo run --locked -p acme-gallery` for runtime, input, accessibility, and
data demonstrations. To build the Windows executables, run
`cargo build --locked --release --workspace`. Copy binaries from
`target/release` into the local `dist/` directory to retain them across
`cargo clean`.

---

## Project Status

| Area | Status |
|------|--------|
| Core framework | ✅ **Stable** — tree, layout, render, text, theme, animation, widgets |
| Accessibility (AccessKit tree) | 🧪 **Experimental** — tree and actions are built and tested headlessly; no platform adapter is connected and screen-reader validation is pending |
| Text input | 🧪 **Automated tests only** — cursor, selection, undo/redo, caret geometry and preedit/commit are covered by automated tests; IME behaviour is not manually validated (see the 注音 row below) |
| Data components | 🧪 **Experimental** — Tree, Table, DataGrid, VirtualList with live Gallery demos |
| UI component library | 🧪 **Experimental** — 204 source modules (acmeui-ui); implementation depth varies |
| GPU device-loss recovery | 🧪 **Wired** — pure-test state machine + `on_gpu_recovered` hook; **manual validation pending** |
| Traditional Chinese 注音 IME | 🧪 **Architecture done** — **manual validation pending** |
| Screenshot golden tests | 🧪 **Partial** — CPU-renderer text-free pixel goldens run in CI; Gallery and text screenshots are not in CI |
| CI benchmarks | 📋 **Not yet** — no performance thresholds |

> **Full status:** [`STATUS.md`](docs/status/STATUS.md) · **Manual checklists:** [`MANUAL_VALIDATION.md`](docs/guides/MANUAL_VALIDATION.md)

---

## Repository Structure

```
AcmeUI-Native/
├── crates/
│   ├── acme-core/          # Tree, geometry, events, scene
│   ├── acme-platform/      # winit loop, Application trait, IME
│   ├── acme-render-wgpu/   # GPU surface + batched renderer
│   ├── acme-layout/        # Taffy layout wrapper
│   ├── acme-text/          # cosmic-text shaping + glyph atlas
│   ├── acme-textinput/     # Text editing state machine
│   ├── acme-theme/         # Design tokens (light/dark/high-contrast)
│   ├── acme-animation/     # Tween engine
│   ├── acme-style/         # Styling abstraction layer
│   ├── acme-widgets/       # WidgetNode enum + builder DSL
│   ├── acme-ui/            # 204 component source modules
│   ├── acme-accessibility/ # AccessKit bridge
│   └── acme-devtools/      # Inspector, metrics, debugger
├── apps/
│   ├── gallery/            # Primary demo app
│   ├── acme-gallery/       # V2 component showcase
│   ├── playground/         # Dev sandbox
│   └── benchmark/          # Headless benchmarks
├── docs/                   # Architecture, manual validation, ADRs
├── scripts/                # CI / dev scripts
├── spec.md                 # Project specification
├── plan.md                 # Development plan
├── todos.md                # Task tracking
├── docs/architecture/      # Architecture docs
└── AGENTS.md               # Agent workflow rules
```

---

## Design Principles

- **Semantic-first**: All colors, spacing, typography via design tokens — no hardcoded values
- **Foreground/background pairs**: Every surface token has a matching text token
- **Desktop-optimized**: Denser than web defaults, more breathing room than classic Win32
- **WCAG AA**: Minimum contrast on all text/background pairs; visible focus rings
- **Functional pipeline**: Event handling layered as `hit → activate → dispatch → match` (no monolithic `&mut self`)
- **GPU-friendly**: Batch everything; minimize state changes; persistent buffers with epoch-based invalidation

> **Full design system:** [`DESIGN_SYSTEM.md`](docs/architecture/DESIGN_SYSTEM.md)

---

---

## Functional & Layered Architecture — Conversion Extent

The `apps/gallery` (primary demo) has been fully converted from a 2593-line monolith to a layered, functional architecture:

### Event Pipeline (Layer 1 → 4)

| Layer | File | Role | Functions | Methods on `Gallery` |
|-------|------|------|-----------|---------------------|
| **Layer 4** | `main.rs` (event match) | Pure match-to-dispatch | 0 | `event()` (3 lines per arm) |
| **Layer 3** | `events/dispatch.rs` | Per-event-type handlers | **10 pub fn** | 0 |
| **Layer 2** | `events/activate.rs` + `events/ime.rs` | State transition | **2 pub fn** | 0 |
| **Layer 1** | `events/hit.rs` | Pure query | **1 pub fn** | 0 |

**All 13 event handlers are free functions** — zero `impl Gallery` methods, zero `&mut self`.

### Render Pipeline (Layer 1 → 4)

| Layer | Module | Role | Functions |
|-------|--------|------|-----------|
| **Layer 4** | `render/frame.rs` | Pipeline orchestration | **8 pub fn** (build_theme, render_sidebar, …) |
| **Layer 3** | `render/content.rs` + `render/hit_test.rs` | Widget rendering | **6 pub fn** |
| **Layer 2** | `render/style.rs` + `render/text.rs` | Style & text helpers | **3 pub fn** |
| **Layer 1** | `render/geometry.rs` + `render/layout.rs` | Primitives | **6 pub fn** |

**All 23 render functions are free functions** — zero `impl Gallery` methods, zero `&mut self`.

### Page Builders

| File | Category | Functions added to `Gallery` |
|------|----------|------------------------------|
| `pages/component.rs` | Foundations + page dispatcher | 4 |
| `pages/inputs.rs` | Inputs | 2 |
| `pages/navigation.rs` | Navigation | 5 |
| `pages/overlay.rs` | Overlay | 1 |
| `pages/data.rs` | **Data** (Tree, Table, DataGrid, VirtualList) | 6 |
| `pages/patterns.rs` | Patterns | 5 |
| `pages/accessibility.rs` | Accessibility | 1 |
| `pages/stress.rs` | Stress tests | 1 |

### main.rs Reduction

| Metric | Before | After |
|--------|--------|-------|
| Total lines | 2,593 | **538** (-79%) |
| `impl Gallery` methods | ~25 | 2 (new, window_config) + 3 (Application trait) |
| Free functions | 0 | **40+** across events/, render/, pages/, helpers/ |
| Event handlers | Inline in `event()` | **13 free functions** in `events/dispatch.rs` |
| Render steps | Inline in `frame()` | **23 free functions** in `render/` (8 files) |
| Gallery page builders | Inline | **9 files** in `pages/` |

### Data Components (acmeui-widgets)

| Component | Lines | Builder API | State Management | Tests |
|-----------|-------|-------------|-----------------|-------|
| `data/tree.rs` | 563 | ✅ TreeNode, Tree | ✅ Expand/collapse, selection, typeahead | 12 |
| `data/table.rs` | 824 | ✅ TableColumn, TableRow | ✅ Sort, select, resize, keyboard nav | 24 |
| `data/datagrid.rs` | 663 | ✅ DataGridColumn, DataGridRow | ✅ Frozen cells, merge, bidirectional virtual | 14 |
| `data/virtual_list.rs` | 562 | ✅ Item height, overscan | ✅ Visible range, anchor, height cache | 15 |
| **Total** | **2,612** | — | — | **65 tests** |

### UI Component Library (acmeui-ui)

| Module | Source modules | Feature Gate | Default |
|--------|----------------|--------------|---------|
| `foundations/` | 54 | `foundations` | ✅ |
| `inputs/` | 38 | `inputs` | ✅ |
| `layout/` | 24 | `layout` | ✅ |
| `overlay/` | 15 | `overlay` | ✅ |
| `desktop/` | 13 | `desktop` | — |
| `charts/` | 20 | `charts` | — |
| `mobile/` | 24 | `mobile` | — |
| `browser/` | 16 | `browser` | — |
| **Total** | **204** | 8 feature families | 4 default |

Counted as public component-module declarations in the eight category `mod.rs`
files, excluding test/support modules; not distinct interactive widgets. This includes experimental implementations and placeholders; the count
does not establish accessibility, Gallery coverage, visual validation, or
production readiness. See [STATUS](docs/status/STATUS.md) for scope and pending checks.

Builder-based components use the **builder pattern**: `Component::new() → .option(value) → .on_event(message) → .build() → WidgetNode<M>`.

---

## Key Design Decisions

| Decision | Rationale |
|----------|-----------|
| **No GPUI** | Independent runtime path, no Zed dependency |
| **wgpu** | Cross-platform GPU abstraction (D3D12/Vulkan/Metal) |
| **Taffy** | Battle-tested flexbox layout in pure Rust |
| **cosmic-text** | Mature shaping + glyph caching with CJK support |
| **Message-driven** | Widgets communicate via `Message<M>` enums — no callbacks |
| **Layered events** | `hit → activate → dispatch → match` enables field-level borrow checking |
| **Persistent buffers** | Re-upload only when `gpu_epoch` increments |
| **No `cargo clean`** | Never used as routine fix |

---

## For AI Agents

**This project uses a Controlled Workflow.** See [`AGENTS.md`](AGENTS.md) for:

- Scope gates and boundary contracts
- Task classification (T0–T3)
- Verification-first workflow
- Subagent handoff rules
- Persistent memory via `.opencode/memory/`

Key files for agent context:

| File | Purpose |
|------|---------|
| [`spec.md`](docs/specs/spec.md) | Project specification and gates |
| [`plan.md`](docs/specs/plan.md) | Phase plan (P0–P10) |
| [`todos.md`](docs/status/todos.md) | Task tracking with completion status |
| [`ARCHITECTURE.md`](docs/architecture/ARCHITECTURE.md) | Crate hierarchy and data flow |
| [`STATUS.md`](docs/status/STATUS.md) | Component maturity (stable/experimental/architecture-only) |
| [`AGENTS.md`](AGENTS.md) | Agent workflow rules |
| [`docs/adr/`](docs/adr/) | Architecture Decision Records |

---

## License

MIT OR Apache-2.0
