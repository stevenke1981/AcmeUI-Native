# AcmeUI Native

**A declarative desktop UI runtime written in Rust, rendered with wgpu, with a CPU fallback.**

> **Languages:** **English** · [繁體中文](README-zhtw.md) · [日本語](README-ja.md)

![Concept illustration of AcmeUI Native's declarative UI and rendering pipeline](docs/assets/acmeui-native-hero.webp)

*Concept illustration, not a screenshot.*

AcmeUI Native is a standalone Rust runtime for desktop UI. You describe the UI
as a tree of typed widgets; the runtime lays it out with Taffy, shapes text with
cosmic-text, and draws it with wgpu (DirectX 12, Vulkan or Metal) or with a
software renderer. It does not depend on GPUI.

**Status: 0.3.0 pre-release.** The API can still change between minor versions.
No tag has been created and no crate is published to crates.io; depend on it
through a path or a git revision. Some features are covered only by automated
tests; see [Project status](#project-status).

---

## Features

- **Declarative widget trees.** Builders such as `column`, `row`, `card`,
  `label` and `button` produce a `WidgetNode<M>` tree. A retained tree keeps
  widget identity across frames by key.
- **Message-driven events.** Widgets send values of your own message type; the
  application owns all state.
- **Flexbox layout** through Taffy.
- **Two renderers.** wgpu is the default. `acmeui-render-cpu` with `softbuffer`
  takes over when the GPU cannot start or recover, or when you ask for it.
- **CJK and emoji text** through cosmic-text and a glyph atlas.
- **Text editing** with character-based cursors, selection, clipboard,
  undo/redo and IME preedit/commit.
- **Semantic design tokens** with light, dark and high-contrast themes. Widgets
  never hold literal colours.
- **Accessibility** through AccessKit, with the Windows UI Automation, macOS
  NSAccessibility and Linux AT-SPI adapters built in.
- **Animation** with tweens, easing, delay, yoyo and loop.
- **A component library**, `acmeui-ui`, with 204 component modules in eight
  feature families, inspired by shadcn/ui, Material UI and Ant Design.

## Quick start

### Requirements

- Rust **1.88** or later (edition 2024). `rust-toolchain.toml` pins 1.88.0.
- Windows 10/11, macOS or Linux.
- A wgpu backend (DirectX 12, Vulkan or Metal) for GPU rendering. Without one,
  the CPU renderer is used.

### Run the Galleries

```powershell
# Runtime, input, accessibility and data demos (the default workspace member)
cargo run -p acme-gallery

# The acmeui-ui component showcase
cargo run -p acme-ui-gallery
```

| App | Package | Purpose |
|-----|---------|---------|
| `apps/gallery` | `acme-gallery` | Eight-category demo: rendering, text and IME, themes, Tree / Table / DataGrid / VirtualList, accessibility, screenshot mode |
| `apps/acme-gallery` | `acme-ui-gallery` | Showcase of the `acmeui-ui` components |
| `apps/playground` | `playground` | Small sandbox for experiments |
| `apps/benchmark` | `benchmark` | Headless layout, reconciliation and frame-build benchmarks |
| `examples/sdk-consumer` | `acme-sdk-consumer` | A standalone app that uses only the public API, as an external project would |

![AcmeUI Native Gallery showing Traditional Chinese, emoji, theme controls and DPI content](docs/gallery-smoke.png)

*Captured from `acme-gallery`.*

### Choose the renderer

`ACME_RENDER_BACKEND` accepts `auto` (the default), `gpu` or `cpu`.

```powershell
# Windows PowerShell
$env:ACME_RENDER_BACKEND = "cpu"
cargo run -p acme-gallery
Remove-Item Env:ACME_RENDER_BACKEND
```

```bash
# macOS / Linux
ACME_RENDER_BACKEND=cpu cargo run -p acme-gallery
```

The CPU renderer draws quads, rounded borders, images, clips, glyphs and
opacity layers. Its anti-aliasing and speed differ from wgpu. See the
[CPU renderer plan](docs/plans/P1-cpu-renderer.md).

---

## Using the SDK

The full guide is [SDK_GUIDE.md](docs/guides/SDK_GUIDE.md). A compiling
application is in [`examples/sdk-consumer`](examples/sdk-consumer).

### 1. Add the dependency

With a sibling checkout:

```toml
[dependencies]
acmeui-platform = { path = "../AcmeUI-Native/crates/acme-platform" }
acmeui-ui = { path = "../AcmeUI-Native/crates/acme-ui" }
```

Or pin a git revision:

```toml
[dependencies]
acmeui-ui = { git = "https://github.com/stevenke1981/AcmeUI-Native", rev = "<commit-sha>" }
```

`acmeui-ui` enables `foundations`, `inputs`, `layout` and `overlay` by default.
Add `desktop`, `charts`, `mobile` or `browser` when you need them, or `full` for
all eight.

### 2. Build a screen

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

Every component follows the same steps: create a builder, configure it with
chained methods, attach messages with `on_click`, `on_select` or another event
method, and call `.build()` to get a `WidgetNode<M>`. Give dynamic lists and
interactive controls explicit keys.

### 3. Handle messages

Builders never change application state. Match the messages in your update
step, then build a new tree from the new state:

```rust
match message {
    AppMessage::Save => state.save(),
    AppMessage::Cancel => state.close_settings(),
}
```

### 4. Start from a template

```rust
let view = default_template::<AppMessage>("Dashboard");
let native = native_template::<AppMessage>("Dashboard"); // follows the current platform
let apple = apple_template::<AppMessage>("Dashboard");
let windows = windows11_template::<AppMessage>("Dashboard");
let ubuntu = ubuntu25_template::<AppMessage>("Dashboard");
```

Every template has `.subtitle(...)`, `.child(...)` and `.build()`. Templates set
spacing and hierarchy only; colours come from the theme. `native_theme(...)` and
`native_button(...)` adapt to Windows, macOS, Linux, Android, iOS or the web.
See [DEFAULT_TEMPLATE.md](docs/architecture/DEFAULT_TEMPLATE.md) and
[NATIVE_ADAPTATION.md](docs/architecture/NATIVE_ADAPTATION.md).

### 5. Use themes

```rust
let theme = default_theme();
let dark = Theme::dark();
assert!(theme.validate().is_ok());
```

Refer to colours through `ThemeColor` and the semantic fields of `Theme`, so
light, dark and high-contrast modes stay consistent.

---

## Architecture

```text
App → WidgetNode tree → retained tree → Taffy layout → Scene → wgpu or CPU renderer → window
```

Crate packages are named `acmeui-*`; their folders keep the `acme-*` names.

| Package | Folder | Role |
|---------|--------|------|
| `acmeui-ui` | `crates/acme-ui` | Component library, templates, native presets, prelude |
| `acmeui-widgets` | `crates/acme-widgets` | `WidgetNode`, builder DSL, overlays, visual states, data widgets |
| `acmeui-textinput` | `crates/acme-textinput` | Cursor, selection, clipboard, IME, undo/redo |
| `acmeui-layout` | `crates/acme-layout` | Taffy flexbox layout and text measurement |
| `acmeui-text` | `crates/acme-text` | cosmic-text shaping, glyph atlas, CJK and emoji fallback |
| `acmeui-theme` | `crates/acme-theme` | Semantic colour tokens, light / dark / high contrast |
| `acmeui-style` | `crates/acme-style` | Styling layer |
| `acmeui-animation` | `crates/acme-animation` | Tweens, easing, delay, yoyo, loop |
| `acmeui-render-wgpu` | `crates/acme-render-wgpu` | GPU surface, batched drawing, clip stack, device-loss recovery |
| `acmeui-render-cpu` | `crates/acme-render-cpu` | Software rasterizer and `softbuffer` presenter |
| `acmeui-platform` | `crates/acme-platform` | winit event loop, `Application` trait, windows, IME, accessibility adapter, renderer choice |
| `acmeui-accessibility` | `crates/acme-accessibility` | AccessKit tree, focus, action routing |
| `acmeui-core` | `crates/acme-core` | Tree, geometry, events, `Scene`, `Painter`, hit testing |
| `acmeui-devtools` | `crates/acme-devtools` | Widget inspector, layout inspector, frame metrics |

More detail: [ARCHITECTURE.md](docs/architecture/ARCHITECTURE.md) ·
[RENDERING_PIPELINE.md](docs/architecture/RENDERING_PIPELINE.md) ·
[API_DESIGN.md](docs/architecture/API_DESIGN.md) ·
[DESIGN_SYSTEM.md](docs/architecture/DESIGN_SYSTEM.md) ·
[ADRs](docs/adr/)

### Component library

| Family | Modules | Feature | Default |
|--------|---------|---------|---------|
| `foundations` | 54 | `foundations` | ✅ |
| `inputs` | 38 | `inputs` | ✅ |
| `layout` | 24 | `layout` | ✅ |
| `overlay` | 15 | `overlay` | ✅ |
| `desktop` | 13 | `desktop` | — |
| `charts` | 20 | `charts` | — |
| `mobile` | 24 | `mobile` | — |
| `browser` | 16 | `browser` | — |
| **Total** | **204** | | |

The count is the public `pub mod` declarations in each family's `mod.rs`. It
includes experimental modules, so it is not a count of finished, accessible or
visually checked widgets.

---

## Project status

| Area | Status |
|------|--------|
| Core: tree, layout, rendering, text, theme, animation, widgets | ✅ Implemented and tested in CI |
| CPU renderer and automatic fallback | ✅ Implemented; text-free pixel goldens run in CI |
| Data widgets: Tree, Table, DataGrid, VirtualList | 🧪 Experimental, with Gallery demos |
| `acmeui-ui` components | 🧪 Experimental; depth varies by component |
| Accessibility | 🧪 Platform adapters are connected and the Galleries opt in; screen-reader acceptance (Narrator, NVDA, VoiceOver, Orca) is pending |
| Text input and IME | 🧪 Automated tests only |
| Traditional Chinese Zhuyin (注音) IME | ⚠️ **Not manually validated** |
| GPU device-loss recovery | 🧪 State machine and recovery hook tested; real device loss not manually validated |
| Screenshot goldens | 🧪 Five Gallery goldens run in CI on the CPU renderer with a bundled Latin font; GPU and system-font text are not covered |
| Performance thresholds | 📋 Not set; CI checks allocation budgets only |

CI runs format, build, clippy and tests on Windows, macOS and Ubuntu, plus the
SDK consumer, cross-target builds, packaging and a dependency audit.

Full inventory: [STATUS.md](docs/status/STATUS.md) · Manual checklists:
[MANUAL_VALIDATION.md](docs/guides/MANUAL_VALIDATION.md) · Changes:
[CHANGELOG.md](docs/CHANGELOG.md) · Upgrading:
[MIGRATION.md](docs/guides/MIGRATION.md)

---

## Development

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# CPU-only verification profile, used as evidence for changes
python scripts/verify_sdk.py --profile cpu

# The external consumer has its own workspace
cd examples/sdk-consumer
cargo test
```

A change to a public struct can break `examples/sdk-consumer`; record it in
[MIGRATION.md](docs/guides/MIGRATION.md). Release steps are in
[RELEASE.md](docs/guides/RELEASE.md).

### Repository layout

```text
AcmeUI-Native/
├── crates/              # The 14 library crates (acmeui-*)
├── apps/                # gallery, acme-gallery, playground, benchmark
├── examples/            # sdk-consumer: a standalone external app
├── docs/
│   ├── architecture/    # Architecture, rendering, API and design system
│   ├── adr/             # Architecture decision records
│   ├── guides/          # SDK, text and IME, migration, release, manual validation
│   ├── specs/           # spec.md and plan.md
│   └── status/          # STATUS.md and todos.md
├── scripts/             # Verification and packaging scripts
└── AGENTS.md            # Rules for coding agents
```

### Rules

- No GPUI.
- No literal theme colours inside widgets.
- Text cursors use character offsets, never byte offsets.
- No platform-specific types in the public API.
- Traditional Chinese IME support is not claimed without manual validation.
- `cargo clean` is not a routine fix.

Coding agents should read [AGENTS.md](AGENTS.md) and
[docs/agent-team/WORKFLOW.md](docs/agent-team/WORKFLOW.md) first.

---

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
