# AcmeUI-Native Migration Guide

Status: **prepared for 0.3.0, not tagged or published** (owner decision D5, 2026-12-15).
First draft: 2026-11-07 (`sdk/roadmap-007-packaging`); 0.3.0 entries: ROADMAP 135.

This guide covers the move from the workspace version `0.2.0` to `0.3.0`.
It covers the changes in the "Unreleased" sections of [`docs/CHANGELOG.md`](../CHANGELOG.md).
It also lists changes that the CHANGELOG does not describe. Those changes were found by
comparing the source code.

Read this guide with [`SDK_GUIDE.md`](SDK_GUIDE.md). The SDK guide describes the current API.
This guide describes what changed.

## 1. Baseline and scope

1. Use the workspace version `0.2.0` as the baseline. It is set in `Cargo.toml` line 12.
2. The baseline commit is `05ac86e`. It is the first commit where `Cargo.toml` shows `version = "0.2.0"`.
3. The repository has no git tags. Do not use a tag name as the baseline.
4. The target is the code at `HEAD` of this branch, with the "Unreleased" CHANGELOG sections.
5. The next version is `0.3.0` (owner decision D5). It is prepared in the workspace, but it is not tagged and not published; see [`RELEASE.md`](RELEASE.md).
6. The CHANGELOG has headings `v0.2.1` to `v0.2.3`. These headings do not match the commit history. See section 6.
7. Line numbers in this guide refer to the working tree at `HEAD` `fa223d9`.

Verification status labels:

- **Verified**: the source was read at the line shown, or a command produced the result.
- **Not verified**: the statement was not checked in this review. It must be checked before a release claim.
- **Compiled**: the snippet is built and run by `examples/sdk-consumer/tests/migration_snippets.rs` (CI job `sdk-consumer`).
- **Not compiled**: a code snippet was taken from the source, but it is not built (old API or fragments).

## 2. Summary of changes

| ID | Change | Crate or app | Type | Action |
|----|--------|--------------|------|--------|
| M1 | `PlatformError` has two new variants. `run()` returns `Err` in two new cases. | `acmeui-platform` | Breaking for exhaustive `match` | Add match arms. Do not expect `Ok(())` when no window opens. |
| M2 | Renderer selection through `ACME_RENDER_BACKEND`. New public type `RenderBackendPreference`. `cpu-renderer` feature (default on). | `acmeui-platform` | Additive, behaviour | Check the environment value in your launch scripts. |
| M3 | `GlyphAtlas` no longer clears mid-frame. Eviction runs in `begin_frame`. Glyphs can be dropped for one frame. | `acmeui-text` | Behaviour | Call `begin_frame()` once per frame. Read `atlas_full_glyphs`. |
| M4 | `apps/benchmark` runs headless. `--window` was removed. `--quick` and `--json PATH` were added. | `acme-benchmark` (app) | CLI | Remove `--window` from scripts. |
| M5 | Retained binding API: `acmeui_widgets::retained_binding`, `to_layout_with_binding`, `update_with_binding`, `build_tree_update_with_binding`. | `acmeui-widgets`, `acmeui-accessibility` | Additive | Optional. Adopt when you need stable node IDs. |
| M6 | Accessibility roles, states and actions changed for buttons, text inputs, tabs, navigation items and dialogs. | `acmeui-accessibility` | Behaviour | Review tests that check roles or actions. |
| M7 | `AccessibilityAdapter::clear_widget_focus` was added. | `acmeui-accessibility` | Additive | Optional. |
| M8 | Text input: cursor snaps to grapheme boundary. Escape cancels composition first. Read-only fields ignore undo and redo. `scroll_caret_into_view` was added. | `acmeui-textinput` | Behaviour, additive | Review keyboard and undo expectations. |
| M9 | Core invalidation: parents and ancestors are marked dirty after child changes. | `acmeui-core` | Behaviour | Review code that uses `DirtyFlags`. |
| M10 | Gallery and Playground retained IDs, focus, layout, and shortcut changes. | apps only | No library API | None for library consumers. |
| M11 | `RenderBatch.clip` type changed from `Option<[u32; 4]>` to `Option<[f32; 4]>`. Not in CHANGELOG. | `acmeui-render-wgpu` | Breaking for field users | Change the type in your code. |
| M12 | `Application::background_tick` and `background_poll_interval` were added as default methods. Not in CHANGELOG. | `acmeui-platform` | Additive | None for implementers that keep the defaults. |
| M13 | CHANGELOG `v0.2.0` says `route_action` returns `Option<PlatformEvent>`. The code returns `Vec<PlatformEvent>`. | documentation | Documentation error | Use `Vec`. |
| M14 | Multi-page glyph atlas: new fields `GlyphDraw::atlas_page`, `acmeui_text::AtlasUpload::page`, `PreparedGlyph::atlas_page`; new `GlyphAtlasConfig`, `GlyphAtlas::with_config`/`Default`; page edge capped at 2048. | `acmeui-core`, `acmeui-text`, renderers | Breaking for struct literals, behaviour | Add the page fields; prefer `GlyphAtlas::default()`. |
| M15 | A `TreeUpdate` focus that names no exported node (or a hidden one) now reports the root. A closed `Dialog` exports one hidden node with no descendants and takes no layout space (ROADMAP 068). | `acmeui-accessibility`, `acmeui-widgets` | Behaviour | Do not expect a dangling focus ID; focus an exported node instead. |
| M16 | IME preedit cursor visibility and grapheme indices (ROADMAP 069). | `acmeui-core`, `acmeui-platform`, `acmeui-textinput` | Breaking | Use `PreeditCursor` for preedit events and text input. |
| M17 | New `Label::decorative` field (ROADMAP 070). | `acmeui-widgets` | Breaking for struct literals | Add `decorative: false` to ordinary label literals. |
| M18 | Solid triangle meshes (ROADMAP 073). | `acmeui-core` | Breaking for exhaustive matches | Handle `DrawCommand::Mesh` and `SceneError::InvalidMesh`. |
| M20 | Vector button icons (ROADMAP 131). | `acmeui-widgets`, `acmeui-ui` | Breaking | Pass `IconName` to `leading_icon`, `trailing_icon` and `command_bar().action`; add `decorative: false` to `Canvas` literals; match `IconName` with a wildcard arm. |
| M19 | New `Label::decoration` field (ROADMAP 130). | `acmeui-widgets`, `acmeui-style` | Breaking for struct literals | Add `decoration: Default::default()`; custom hosts draw the line. |
| M21 | The 14 library crates are named `acmeui-*`, and the version is `0.3.0` (ROADMAP 125, 135). | all libraries | Breaking | Rename dependencies and `use` paths. |
| M22 | `Style::access` and accessibility state; components report state instead of glyph names (ROADMAP 126, 127). | `acmeui-style`, `acmeui-widgets`, `acmeui-ui` | Breaking for struct literals, behaviour | Add `access: None` to `Style` literals; update tests that read names. |
| M23 | `carousel` and `zoom_view` send one message per direction; `action_sheet` gains `on_cancel` (ROADMAP 127). | `acmeui-ui` | Breaking | Replace `on_change` / `on_zoom_change`. |
| M24 | Scrim and status foreground colour tokens (ROADMAP 128). | `acmeui-theme`, `acmeui-style` | Breaking for struct literals and exhaustive matches | Add the new `ColorTokens` fields; add arms for the new `ColorToken` variants. |
| M25 | Default builders follow the current theme; `WatermarkBuilder::color` is a `ColorToken` (ROADMAP 129). | `acmeui-ui`, `acmeui-style` | Breaking, behaviour | Use the `_with_theme` builders to fix colours. |
| M26 | `TextInputState::move_cursor_to_offset` counts characters, not bytes (0.3.0, ROADMAP 135). | `acmeui-textinput` | Breaking, behaviour | Pass a character count. |
| M58 | Hosts can reuse a layout for hover and scroll frames and skip text that is out of sight (ROADMAP 236). | `acmeui-widgets`, `acmeui-core`, `acmeui-text` | Additive | Nothing required. Adopt `FrameReuse`, `Painter::is_visible_within` and `TextStyle::ink_margin` for cheaper frames. |
| M59 | Inputs send their new value, stored messages are now sent, and a canvas can follow the pointer (ROADMAP 237). | `acmeui-ui`, `acmeui-widgets`, `acmeui-core`, `acmeui-platform` | Behaviour; breaking for struct literals | Check the `on_change` and `on_select` messages you set on the inputs listed in M59: they now arrive. Add the new fields to struct literals. |
| M57 | An unchanged layout no longer shapes text, so it does not refresh `FontSystem` diagnostics or `shape_calls` (ROADMAP 235). | `acmeui-layout`, `acmeui-text` | Behaviour | Read diagnostics after `shape` or `prepare`, not after `compute_with_text`. |
| M56 | `tabs` and `color_picker` gain `on_select`; `ColorPickerBuilder` has a new public field (ROADMAP 234). | `acmeui-ui` | Breaking for struct literals, additive | Add `on_select: None` to `ColorPickerBuilder` literals; call `on_select` to receive selections. |
| M55 | `Word` wrap breaks over-long words, and ten labels use it instead of `Character` (ROADMAP 229). | `acmeui-layout`, `acmeui-widgets`, `acmeui-ui` | Behaviour | Expect `LabelWrap::Word` on those labels, and a word wider than the line to wrap instead of overflowing. |
| M54 | A `color_picker`'s cards hold a Row of a colour chip and a name (ROADMAP 220). | `acmeui-ui` | Tree walks, text | Read the name from the Row's second child; expect a swatch name instead of the raw hex, and "No color" instead of "None". |
| M53 | A `progress_ring` label is a ring-sized Column holding the percentage (ROADMAP 219). | `acmeui-ui` | Tree walks | Read the percentage from the Stack's second child's only child. |
| M52 | A `gauge` is a Column holding its dial canvas, value and label (ROADMAP 218). | `acmeui-ui` | Tree walks, layout | Read the dial from the column's first child; allow for the shorter canvas and the text below it. |
| M51 | `AccordionBuilder` gains `on_toggle` and `DrawerBuilder` gains `on_open` (ROADMAP 215). | `acmeui-ui` | Struct literals | Add `on_toggle: None` or `on_open: None`, or build with `accordion()` or `drawer(id)`. |
| M50 | A `timeline` item's marker is a Column, not a Card (ROADMAP 213). | `acmeui-ui` | Tree walks | Match `WidgetNode::Column` for each item's first child; the dot is still its only child. |
| M49 | A `tree`'s visible nodes are rows holding their content's layout, and unbounded trees are not virtualized (ROADMAP 205). | `acmeui-ui` | Layout, behaviour | Read a node's content layout from its row's first child; set `viewport_height` to virtualize. |
| M48 | A `stepper`'s children alternate step and chevron icon (ROADMAP 202). | `acmeui-ui` | Tree walks | Read step i at child 2i; the odd children are decorative chevrons. |
| M47 | A `backdrop`'s content sits in a `{id}_content` column (ROADMAP 192). | `acmeui-ui` | Tree walks | Read the content from the stack's `{id}_content` column child. |
| M46 | A `dropdown_menu` trigger ends with a chevron icon and reports its expanded state (ROADMAP 189). | `acmeui-ui` | Tree walks | Drop "▾" or "▴" from the trigger label; expect the chevron in whole-tree comparisons. |
| M45 | A `notification`'s action and close buttons sit in a `{id}_actions` row (ROADMAP 188). | `acmeui-ui` | Tree walks | Read the buttons from the card's last child, the `{id}_actions` row. |
| M44 | `navigation_view` draws its divider with a canvas, and its Tab style is a column (ROADMAP 185). | `acmeui-ui` | Tree walks | Match the divider as a decorative canvas, and read a Tab-style view as a column. |
| M43 | The `image_view` placeholder card holds an Image icon before its label (ROADMAP 184). | `acmeui-ui` | Tree walks | Skip the leading icon canvas when reading the placeholder's label. |
| M42 | `descriptions` with `column(n > 1)` puts each row of pairs in a row (ROADMAP 181). | `acmeui-ui` | Tree walks | Read the pairs from each row child when `column` is above 1. |
| M41 | An open `accordion` section's content sits in a padded column (ROADMAP 178). | `acmeui-ui` | Tree walks | Read the content from the open section's column child. |
| M40 | A closed `about_dialog` or `bottom_sheet` shows nothing (ROADMAP 176). | `acmeui-ui` | Behaviour | Call `.open(true)` to show it. |
| M39 | `tag` is a card holding its row (ROADMAP 175). | `acmeui-ui` | Tree walks; behaviour | Read the label and remove button from the card's first child. |
| M38 | `dock` tabs are cards and its content sits in a card (ROADMAP 174). | `acmeui-ui` | Tree walks; behaviour | Read each tab's title from the card's inner row; read the content from the second child's card. |
| M37 | `callout`, `notice`, `chip`, `kbd`, `kbd_combo` and `avatar` are cards (ROADMAP 173). | `acmeui-ui` | Tree walks; behaviour | Match `WidgetNode::Card` and read its children; `kbd_combo` keys are `kbd` cards. |
| M36 | `progress` is a row holding a drawn track canvas (ROADMAP 172). | `acmeui-ui` | Tree walks; behaviour | Read the first child as `WidgetNode::Canvas` (its `width` is `track_width`); the label, if any, is the second child. |
| M35 | `multi_select` chosen options are Muted card chips; a selected `icon_button` is Primary (ROADMAP 169). | `acmeui-ui` | Tree walks; behaviour | Match `WidgetNode::Card` per chosen option; expect `ButtonVariant::Primary` when `selected`. |
| M34 | `tag_input` tags are Muted card chips (ROADMAP 168). | `acmeui-ui` | Tree walks; behaviour | Match `WidgetNode::Card` per tag and read its `Row` child. |
| M33 | `password_input` masks per character and its toggle is an icon button (ROADMAP 164). | `acmeui-ui` | Tree walks; behaviour | Read `leading_icon` (`Eye` / `EyeOff`) instead of the `"👁"` label; expect one `"•"` per character. |
| M32 | `slider` and `range_slider` tracks are drawn canvases (ROADMAP 162). | `acmeui-ui` | Tree walks; behaviour | Match `WidgetNode::Canvas` for the track: the slider node itself, or the first child of its column. |
| M31 | `IconName::Image`; `IconName::ALL` has 35 elements; `input_otp` cells are outlined cards; lightbox and pie / donut legend markers are drawn (ROADMAP 155). | `acmeui-widgets`, `acmeui-ui` | Breaking for `[IconName; 34]` and tree walks; behaviour | Write `IconName::ALL.len()`; match `WidgetNode::Card` cells. |
| M30 | `StatusIndicator` gains `vector_icon`; `IconName::Refresh`; `IconName::ALL` has 34 elements; `pull_to_refresh` loses its glyph label (ROADMAP 154). | `acmeui-ui`, `acmeui-widgets` | Breaking for `StatusIndicator { .. }` literals and `[IconName; 33]`; behaviour | Add `vector_icon: None`, or build with `StatusIndicator::new`. |
| M29 | `IconName::Maximize`, `MoreHorizontal` and `MoreVertical`; `IconName::ALL` is a 33-element array; window controls, resize grips and the drag region lose their glyph labels (ROADMAP 153). | `acmeui-widgets`, `acmeui-ui` | Breaking for code that names `[IconName; 30]` or reads labels; behaviour | Write `IconName::ALL.len()`; read `leading_icon`. |
| M28 | Navigation labels lose the "▸ " marker and space pads; the current item is reported as state (ROADMAP 152). | `acmeui-ui` | Behaviour | Read `accessibility_selected()`, the variant or the label's `access.current` instead of the text. |
| M27 | `IconName::ChevronUp`; `IconName::ALL` is a 30-element array; `StepperBuilder::build()` needs `M: 'static`; `navigation_menu` and `combobox` lose glyphs from their labels (ROADMAP 150). | `acmeui-widgets`, `acmeui-ui` | Breaking for code that names `[IconName; 29]` or reads labels; behaviour | Write `IconName::ALL.len()` instead of 29; read `trailing_icon` / `leading_icon`. |

## 3. Details

### M1. `PlatformError` and `run()` (breaking)

**What changed.** `PlatformError` has two new variants. `run()` now returns an error in two more cases.

**Who is affected.** Any code that matches `PlatformError` without a wildcard arm. Any code that expects
`run()` to return `Ok(())` when no window opens.

**Before** (`05ac86e`, `crates/acme-platform/src/lib.rs` lines 212-227). Verified.

```rust,ignore
pub enum PlatformError {
    #[error("event loop error: {0}")]
    EventLoop(String),
}
// run() returned Ok(()) after run_app() returned without an error.
```

**After** (`crates/acme-platform/src/lib.rs` lines 238-248 and 255-263). Verified.

- `PlatformError::NoWindows { reasons: Vec<String> }`. No window could be created. `reasons` has one entry for each failure.
- `PlatformError::Renderer(String)`. The event loop stopped because a renderer failed and could not recover.
- `PlatformError` has no `#[non_exhaustive]` attribute. Verified by grep in `crates/acme-platform/src`.
- If a renderer error and an event loop error both occur, the renderer error is returned (`finish_run`, `crates/acme-platform/src/lib.rs` line 277).
- When the last window closes normally, `run()` still returns `Ok(())`.

**Before (0.2.0 code, fails to compile now).** Not compiled.

```rust,ignore
fn describe(error: acmeui_platform::PlatformError) -> String {
    match error {
        acmeui_platform::PlatformError::EventLoop(message) => message,
    }
}
```

**Required action.** Add the new arms or a wildcard arm. Example (adapted from `docs/guides/SDK_GUIDE.md` section 4; compiled by `m01_*` in `migration_snippets.rs`):

```rust
match acmeui_platform::run(app) {
    Ok(()) => {}
    Err(acmeui_platform::PlatformError::NoWindows { reasons }) => {
        eprintln!("no window could be opened: {}", reasons.join("; "));
        std::process::exit(1);
    }
    Err(error) => {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
```

The `NoWindows` error also covers a `cpu` request when the `cpu-renderer` feature is off. The error text is
`CPU backend requires the acme-platform/cpu-renderer feature` (`crates/acme-platform/src/backend.rs` line 17;
`crates/acme-platform/src/lib.rs` lines 375 and 416).

### M2. Renderer backend selection (`ACME_RENDER_BACKEND`)

**What changed.** The environment variable `ACME_RENDER_BACKEND` now selects the renderer per window.
The `cpu-renderer` Cargo feature was added and is on by default. Verified.

**Before.** `05ac86e` has no `ACME_RENDER_BACKEND` reference and no `[features]` table in
`crates/acme-platform/Cargo.toml`. Verified by `git grep` and `git show`.

**After.**

- `crates/acme-platform/Cargo.toml` line 13-14: `default = ["cpu-renderer"]`, `cpu-renderer = ["dep:acmeui-render-cpu", "dep:softbuffer"]`.
- `RenderBackendPreference` (`crates/acme-platform/src/backend.rs` line 27) has variants `Auto` (default), `Gpu` and `Cpu`.
- It is re-exported at `crates/acme-platform/src/lib.rs` line 7.
- `RenderBackendPreference::from_env()` (line 65) is read when a window is created (`lib.rs` line 369).

Parsing rules (from `from_env_value`, `backend.rs` lines 40-63, and its unit tests):

| Value | Result |
|-------|--------|
| unset, empty, or only spaces | `Auto` |
| `auto`, `gpu`, `cpu` | the matching variant. Case does not matter. Surrounding spaces are removed. |
| any other text | `from_env_value` returns `Err(message)`. `from_env` logs it with `tracing::warn!` and uses `Auto`. |

A value such as `" cpu"` with a leading space now forces the CPU renderer. The CHANGELOG batch-002 entry
says that an earlier state ignored such a value. Your baseline `0.2.0` had no such variable, so this is a new rule
for you.

Plan mapping (`plan_renderer`, `backend.rs` lines 106-119):

| Requested | `cpu-renderer` on | `cpu-renderer` off |
|-----------|-------------------|--------------------|
| `auto`, `gpu` | GPU, then CPU if GPU setup fails | GPU only |
| `cpu` | CPU only | window creation fails with the CPU feature error |

**Code.** Compiled by `m02_*` in `migration_snippets.rs`.

```rust
use acmeui_platform::RenderBackendPreference;

assert_eq!(
    RenderBackendPreference::from_env_value(Some(" GPU ")),
    Ok(RenderBackendPreference::Gpu)
);
```

**Required action.** Check any launch script that sets `ACME_RENDER_BACKEND`. Set one of `auto`, `gpu` or `cpu`.
If you build with `default-features = false`, `cpu` does not work.

### M3. `GlyphAtlas` eviction (behaviour)

**What changed.** The automatic eviction in the middle of a frame was removed. Eviction runs only in
`GlyphAtlas::begin_frame()`. Verified.

**Why.** The old code cleared the atlas during a frame. That overwrote glyphs that a `PreparedText` in the same frame
already used. The old code is at `47f7f46^`, `crates/acme-text/src/lib.rs` lines 479-485:

```rust,ignore
if self.cursor_y + height > self.height {
    // Atlas full — try to evict stale entries (60 frames ≈ 1s at 60fps).
    if self.evict_stale(60) > 0 {
        // ...
```

**After** (`crates/acme-text/src/lib.rs`):

- `insert` (line 487) returns `None` when the atlas is full and a glyph of the current frame is in use
  (`in_use_this_frame`, lines around 512-515). It also sets `needs_space`. The glyph is then dropped for this frame.
- `FontSystem::prepare` (line 204) resets `diagnostics.atlas_full_glyphs` at the start (line 206) and counts dropped glyphs.
- `GlyphAtlas::begin_frame` (line 442) increments the frame counter. It clears the atlas only when `needs_space` is set
  or the used shelf height is at least 75 % of the atlas height, and some entries were idle for more than
  `STALE_AGE_FRAMES` (60) frames (line 392).
- `GlyphAtlas::clear()` (line 426) also resets `needs_space`.
- `PreparedText.atlas_generation` (line 332) is copied from the atlas generation. The generation changes when the atlas is cleared.
  Because clearing can happen at frame start, a generation change can happen earlier than before.
- `FallbackDiagnostics.atlas_full_glyphs` (line 86) is read with `FontSystem::diagnostics()` (line 117).

**Who is affected.** Any code that draws text with `GlyphAtlas` and `FontSystem::prepare`.

**Before and after code.** The Gallery calls `begin_frame()` once per frame before it prepares text
(`apps/gallery/src/main.rs` line 466; atlas created with `GlyphAtlas::new(2048, 2048)` at line 205). Adapted; compiled by `m03_*` in `migration_snippets.rs`.

```rust
// Once per frame, before any text is prepared for that frame.
self.atlas.begin_frame();
let prepared = fonts.prepare(&layout, &mut self.atlas);

// Counts glyphs that were dropped during this prepare call.
let dropped = fonts.diagnostics().atlas_full_glyphs;
```

**Required action.**

1. Call `begin_frame()` exactly once for each frame. Call it before `prepare`.
2. Read `atlas_full_glyphs` after `prepare`. If the value stays above zero, give the atlas more pages with `GlyphAtlas::with_config` (M14). Pages larger than 2048 × 2048 are not accepted.
3. Do not assume that `atlas_generation` stays the same during a frame.

**Known limitation.** The test `bug_glyph_dropped_while_atlas_holds_only_recent_entries` is `#[ignore]`d
(`crates/acme-text/tests/atlas_lifecycle.rs` line 644). A glyph can still be dropped while every entry was used within the last 60 frames.

### M4. Benchmark application (`apps/benchmark`)

**What changed.** The benchmark runs without a window and without a GPU device. The command line has new options.
Verified.

**Before.** Commit `a1c3ebc^` ran the benchmark inside a window through `acmeui_platform::run(BenchmarkApp::new())`.
It used `window_config()`.

**After.**

- `apps/benchmark/src/main.rs` line 20 calls `options::parse(...)`. Errors stop the program before any window is created.
- `--quick`: small warm-up and sample counts. The numbers are noisy (`apps/benchmark/src/options.rs` lines 8, 31).
- `--json PATH` or `--json=PATH`: write results to a file. The schema is `acmeui-bench`, version 1 (`options.rs` line 9; `report.rs` line 37 writes `package_version` from `CARGO_PKG_VERSION`).
- `--window`: returns the error `--window was removed: the benchmark runs headless only` (`options.rs` lines 37-38).
- `--help`: prints the usage text.

**Required action.** Remove `--window` from scripts. Use `--json PATH` for machine-readable output.
Do not use `--quick` numbers as performance evidence. The CHANGELOG says there are no FPS targets and no CI thresholds.
Methodology is in [`BENCHMARKS.md`](BENCHMARKS.md).

Not verified: the JSON field list in `apps/benchmark/src/json.rs` and the numbers themselves.

Command for the help text (not run in this review, because it builds the wgpu dependency tree):

```text
cargo run --locked -p acme-benchmark -- --help
```

### M5. Retained binding API (additive)

**What changed.** A binding layer gives widgets stable `NodeId` values across frames. Layout and accessibility can use the same IDs.
This is new public API. The old functions still exist. Verified.

**Public identifiers** (all verified):

| Identifier | Location |
|------------|----------|
| `acmeui_widgets::retained_binding` (public module) | `crates/acme-widgets/src/lib.rs` line 15 |
| `bind_retained<'a, M>(roots: &'a [WidgetNode<M>], tree: &RetainedTree) -> RetainedBinding<'a>` | `crates/acme-widgets/src/retained_binding.rs` line 67 |
| `RetainedBinding<'a>` with `id_for`, `len`, `is_empty`, `mismatches` | `retained_binding.rs` line 30 and following |
| `SYNTHETIC_ID_BASE: u64 = 1 << 48` | `retained_binding.rs` line 26 |
| `SyntheticIds::new()`, `allocate()` | `retained_binding.rs` lines 120-140 |
| `is_synthetic(id: NodeId) -> bool` | `retained_binding.rs` line 147 |
| `WidgetNode::to_layout_with_binding(&self, binding: &RetainedBinding<'_>, context: &WidgetLayoutContext) -> LayoutNode` (needs `M: Clone`) | `crates/acme-widgets/src/lib.rs` line 477 |
| `AccessibilityAdapter::update_with_binding(&mut self, root, snapshot, binding)` | `crates/acme-accessibility/src/lib.rs` line 118 |
| `build_tree_update_with_binding(root, snapshot, binding, focus_id, label_override)` | `crates/acme-accessibility/src/lib.rs` line 312 |

**Unchanged functions.** `WidgetNode::to_layout` (`acme-widgets/src/lib.rs` line 154),
`WidgetNode::to_layout_with_context` (line 454), `AccessibilityAdapter::update` (accessibility `lib.rs` line 95)
and `build_tree_update` (line 288).

**Binding rules** (from the module documentation, `retained_binding.rs` lines 1-16 and 60-65):

- The binding uses the address of each widget inside the borrowed description. Do not clone or rebuild the description
  between `bind_retained` and layout or accessibility.
- Call `bind_retained` only after `RetainedTree::reconcile_roots` succeeded for the same roots.
- Check `binding.mismatches() == 0` before you use the binding. Otherwise use the sequential functions for that frame.
- Synthetic IDs (`>= SYNTHETIC_ID_BASE`) are used for rows and cells that have no widget. They are not stable across shape changes.

**Pattern.** The Playground applies the same rules (`apps/playground/src/main.rs` lines 248-262), but it assigns IDs with its own helper `assign_retained_ids`. The snippet below is adapted. `viewport: (f32, f32)` and `scale_factor: f32` come from the window. It needs a function that returns `Result`.

```rust
use acmeui_widgets::retained_binding::bind_retained;
use acmeui_widgets::view_bridge::widget_to_views;

let views = widget_to_views(std::slice::from_ref(description));
if tree.reconcile_roots(&views).is_ok() {
    let binding = bind_retained(std::slice::from_ref(description), &tree);
    if binding.mismatches() == 0 {
        let root = description.to_layout_with_binding(&binding, &layout_context);
        let snapshot = layout_engine.compute_with_text(&root, viewport, &mut fonts, scale_factor)?;
        accessibility.update_with_binding(description, &snapshot, &binding);
    }
}
```

The Gallery follows the same rule (`apps/gallery/src/main.rs` lines 474-478 and 506-512). It also falls back to
`to_layout(NodeId::new(1))` and `update(...)` when the binding is not usable. Verify the fallback in your code.

**Required action.** None if you keep the old functions. Adopt the binding API only when you need stable IDs.

### M6. Accessibility roles, states and actions (behaviour)

**What changed.** The AccessKit tree now uses more roles and states. Some actions were removed. Verified by source.

| Widget | Before (`05ac86e`) | After (HEAD) | Source (HEAD) |
|--------|--------------------|--------------|---------------|
| Button, disabled | `Click` action always added (`05ac86e` lines 311-316) | disabled state set. `Click` not added. | `apply_widget_state`, `crates/acme-accessibility/src/lib.rs` lines 575-588 |
| TabBar tab | generic role. No tab role. | role `Tab`. `selected` set (`false` when not selected). | lines 405, 496, 597 |
| NavRail selected item | no `selected` state | `selected` set on the selected item | lines 599-600 |
| TextInput, password | role `TextInput`. No password role. | role `PasswordInput`. No value property. | lines 455, 609-613 |
| TextInput, disabled, read-only, invalid | not mapped | disabled, read-only and invalid states are set; `validation_message` sets invalid and becomes the description (ROADMAP 008) | lines 611-629 |
| TextInput, `SetValue` action | not mapped | added only when the field is not disabled and not read-only | lines 625-628 |
| Dialog, modal | role `Dialog`. No modal state. | `modal` state when the dialog is modal | lines 451, 589-591 |

Other facts:

- `AccessibilityAdapter::clear_widget_focus()` was added (`lib.rs` line 239). It makes the next `TreeUpdate` report the root as focused.
- `AccessibilityAdapter::focus_widget(NodeId)` (line 232) has the same signature as before.
- `AccessibilityAdapter::route_action` returns `Vec<PlatformEvent>` (line 185). See M13.
- Table and DataGrid cells with label or container content are `Cell` (ROADMAP 008); controls in cells keep their own role. Rows and tree items have no retained node, so there is no `Row` or `TreeItem` role.

**Required action.** Update tests that check for `Button` roles with `Click` on disabled buttons, or for `TextInput` roles on password fields.
Do not read the value of a password field from the tree. It is not present.

```rust
// Clear focus when keyboard focus moves to a row that has no accessibility node.
adapter.clear_widget_focus();
```

### M7. `clear_widget_focus` (additive)

Covered in M6. The method exists at `crates/acme-accessibility/src/lib.rs` line 239.

### M8. Text input (`acmeui-textinput`)

Source file: `crates/acme-textinput/src/lib.rs`.

| Topic | Before (`05ac86e`) | After (HEAD) | Lines (HEAD) |
|-------|--------------------|--------------|--------------|
| `move_cursor_to_offset(byte_offset)` | clamps the offset to the text length, then sets the cursor | also moves the cursor back to the start of the grapheme cluster that contains the offset. Signature unchanged. | 207-220 |
| Escape key | blurs the field when it has focus | when a preedit (composition) is active, Escape cancels it and keeps focus. The second Escape blurs. | `handle_key`, `PlatformKey::Escape` arm, lines 1278-1290 |
| `undo()` and `redo()` on a read-only field | no check. Undo could change a read-only field. | return `false`. State and history do not change. | lines 131-133, 163-165 |
| `scroll_caret_into_view(...)` | not present | new free function. The caller decides when to call it. | line 1185 |
| `commit_preedit()` | takes the preedit text and clears it | same. No change. | line 592 |

Signature of the new function (`lib.rs` lines 1185-1191). This is a signature listing, not a complete item, so it uses the `text` fence:

```text
pub fn scroll_caret_into_view(
    state: &mut TextInputState,
    fonts: &mut FontSystem,
    style: &TextStyle,
    scale: f32,
    content_width: f32,
)
```

Compiled by `m08_*` in `migration_snippets.rs`. Example:

```rust
acmeui_textinput::scroll_caret_into_view(&mut state, &mut fonts, &style, scale, content_width);
```

**Required action.**

1. Check any Escape handling in your code. Escape now has two steps while a composition is active.
2. Check any undo feature for read-only fields. Undo now does nothing on those fields.
3. Call `scroll_caret_into_view` after a caret change if the caret can leave the visible area.
4. Do not claim Traditional Chinese IME support from this change. See section 5.

### M9. Core invalidation (`acmeui-core`)

**What changed.** `RetainedTree::reconcile_roots` now marks nodes dirty when their child list changes. It also marks ancestors
dirty when layout can change. Verified.

**Before.** The comparison of old and new child lists (`old_children != children`) is not present in
`05ac86e:crates/acme-core/src/tree.rs`. Verified by grep.

**After** (`crates/acme-core/src/tree.rs`).

- A node whose child list changed (insert, remove or reorder) gets `CHILDREN | LAYOUT | PAINT | SEMANTICS` (lines 230-238).
- A node whose kind, focusable state or disabled state changed gets `STYLE | LAYOUT | PAINT | SEMANTICS` (lines 218-229).
- When `LAYOUT` is set on a changed node, `mark_dirty(id, LAYOUT)` walks up the parents (lines 244-246 call `mark_dirty`; `mark_dirty` itself is at lines 139-156).
- `clear_dirty(id)` resets the flags of one node (lines 157-160).
- Unchanged frames stay clean. The example checks this (`crates/acme-core/examples/reconcile_dirty.rs`).

**Required action.** If you skip work by reading `Node.dirty`, read the flags after each reconcile. More nodes are dirty after a child change.
Call `clear_dirty(id)` after you process each node.

Command for the example (not run in this review):

```text
cargo run --locked -p acmeui-core --example reconcile_dirty
```

### M10. Application changes (not library API)

These changes are in the apps. They are not SDK API:

- Gallery and Playground: retained IDs for layout and accessibility (`apps/gallery/src/main.rs` lines 474-512; `apps/playground/src/main.rs` lines 248-262).
- Gallery keyboard focus is keyed by stable identity (`apps/gallery/src/focus.rs`).
- Gallery TextInput uses the full control height and keeps the caret in view.
- Gallery supports Ctrl+Z and Ctrl+Y (`docs/CHANGELOG.md`). Ctrl+Shift+Z is also mentioned there.
- Showcase app (`apps/acme-gallery`, package `acme-ui-gallery`): sidebar keys are unique and category pages have separate IDs.

Use these apps as examples. Do not depend on their internal modules.

### M11. `RenderBatch.clip` type (breaking, not in CHANGELOG)

**What changed.** The field type changed from `Option<[u32; 4]>` to `Option<[f32; 4]>`. The doc comment changed from
"Physical-pixel scissor rect" to "Logical-pixel clip rect". Verified.

- Commit `f34a5a6` (2026-07-23, "feat(renderer): add RGBA image primitives") made the change.
- Location: `crates/acme-render-wgpu/src/batch.rs` lines 32-35. `RenderBatch` is `pub` and its fields are `pub`.
- `pub mod batch` is declared in `crates/acme-render-wgpu/src/lib.rs` line 4.

**Required action.** Change any code that reads or writes `RenderBatch.clip`. Use `f32` values. The meaning of the value
(logical or physical pixels) is not verified. Check how the renderer uses it before you rely on the doc comment.

### M12. `Application` default methods (additive, not in CHANGELOG)

These methods were added after the baseline. They have default implementations.

- `fn background_tick(&mut self) -> bool` (default `false`), `crates/acme-platform/src/lib.rs` around line 230.
- `fn background_poll_interval(&self) -> Option<Duration>` (default `None`), line 224.

The required `fn frame(&mut self, context: FrameContext) -> Scene` has the same signature at `05ac86e` (line 208) and at HEAD (line 234).
`ime_cursor_area`, `set_ime_cursor_area` and `on_gpu_recovered` existed at the baseline.

**Required action.** None for implementers that keep the defaults.

### M13. CHANGELOG `v0.2.0` `route_action` entry (documentation error)

The `v0.2.0` section says `route_action(&AccessibilityAction) -> Option<PlatformEvent>`.
At baseline `05ac86e`, the code already returns `Vec<PlatformEvent>` (`crates/acme-accessibility/src/lib.rs` line 140).
Commit `229ca22` made the change, and it is an ancestor of `05ac86e`. Verified with `git merge-base --is-ancestor`.

**Required action.** Use `Vec<PlatformEvent>`. Do not treat the change as a migration step from `0.2.0`. The CHANGELOG entry needs a correction (Lead).

### M14. Multi-page glyph atlas (breaking for struct literals, behaviour)

ROADMAP 011. Details: `docs/team/roadmap-011/SPEC.md`.

**Breaking changes.** Struct-literal constructors must add the new field:

- `acmeui_core::GlyphDraw { .., atlas_page: 0 }`
- `acmeui_text::AtlasUpload { page: 0, .. }`
- `acmeui_text::PreparedGlyph { .., atlas_page: 0 }`

Code that converts `PreparedText` into a `TextPrimitive` must copy the page:
`AtlasUpload.page = region.page` and `GlyphDraw.atlas_page = glyph.atlas_page`. Without this,
glyphs on page 1 and above are drawn from page 0.

**Additive.** `acmeui_core::{ATLAS_PAGE_EDGE, ATLAS_MAX_PAGES}` (2048, 8); `GlyphFormat` derives `Hash`;
`acmeui_text::GlyphAtlasConfig { page_width, page_height, max_pages }` (default 2048 × 2048 × 4);
`GlyphAtlas::with_config`, `GlyphAtlas::default()`, `page_count`, `max_pages`, `page_evictions`.

**Behaviour.**

- `GlyphAtlas::new(w, h)` is still a single page. Eviction still clears that page. Placement is
  identical on success. After a failed placement the cursor no longer moves, so a later smaller
  glyph can fit in the current row.
- With more than one page, a full page opens the next one. `begin_frame` evicts at most one
  least-recently-used page that holds stale entries; other pages keep their glyphs. The
  generation increases once per eviction.
- Page edges are clamped to 2048. Both built-in renderers reject uploads outside a 2048 × 2048
  page and pages ≥ 8. The wgpu renderer previously accepted a 4096 × 4096 atlas; use more pages instead.
- Renderers allocate pages lazily. The worst case is 8 pages × (4 MiB alpha + 16 MiB RGBA) = 160 MiB
  per renderer; the default 4 pages bound it at 80 MiB.
- The CPU error text for `InvalidGlyphUpload` changed to
  "atlas page out of range, region outside page, or payload size mismatch".

**Required action.** Add the page fields to struct literals and conversions. Use
`GlyphAtlas::default()` unless you need a single page.

## 4. Consumer checklist

Work through these steps in order.

1. Update the dependency. Use a path or a git `rev`. No crate is published to crates.io yet. See [`SDK_GUIDE.md`](SDK_GUIDE.md) section 1.
2. Build the project. Fix each `PlatformError` `match` (M1).
3. Check `ACME_RENDER_BACKEND` in launch scripts (M2).
4. If you draw text with `GlyphAtlas`, add one `begin_frame()` call per frame and read `atlas_full_glyphs` (M3).
5. Remove `--window` from benchmark scripts (M4).
6. If you use accessibility, update tests for disabled buttons, password fields, tabs and modal dialogs (M6).
7. If you use `RenderBatch.clip`, change the type to `f32` (M11).
8. If you use text input, check Escape and read-only undo behaviour (M8).
9. If you read `Node.dirty`, check invalidation after child changes (M9).
10. If you build `GlyphDraw`, `AtlasUpload` or `PreparedGlyph` values, add the page fields (M14).
11. Add `decorative: false` to existing `Label` struct literals (M17).
12. Add `decoration: Default::default()` to `Label` struct literals, and draw decorations in a custom host (M19).
13. Pass `IconName` values to button icons and command bar actions, and add `decorative: false` to `Canvas` literals (M20).
14. Rename the dependencies to `acmeui-*` and the paths to `acmeui_*`, and depend on `0.3.0` (M21).
15. Add `access: None` to `Style` literals, and update tests that read glyph-prefixed names (M22).
16. Replace `carousel().on_change` and `zoom_view().on_zoom_change` with the per-direction messages (M23).
17. Add `scrim` and the four optional status foregrounds to `ColorTokens` literals, and arms for the new `ColorToken` variants (M24).
18. Use `build_with_theme` / `watermark_with_theme` where a fixed theme's colours are wanted, and pass a `ThemeColor` to `WatermarkBuilder::color` (M25).
19. Pass a character count to `move_cursor_to_offset` (M26).
20. Run your tests with `--locked`.

## 5. Not verified and limits

- After-form snippets are compiled and run by `examples/sdk-consumer/tests/migration_snippets.rs` (ROADMAP 008). No benchmark or GUI was run for this guide.
- Native windows, GPU device loss, Traditional Chinese IME (注音), DPI scaling at 125/150/200 %, and screen readers are **not validated**.
  See [`MANUAL_VALIDATION.md`](MANUAL_VALIDATION.md). Do not claim these work after the upgrade.
- The meaning of `RenderBatch.clip` (logical or physical pixels) is not verified (M11).
- The benchmark JSON field list is not verified (M4).
- The git dependency path (`acmeui-ui = { git = ..., rev = ... }`) is not verified by this guide. See `SDK_GUIDE.md` section 1.2.
- A name-level comparison of public items between `05ac86e` and `HEAD` found no removed item name in `crates/*/src`
  (1627 declarations at the baseline, 2235 at `HEAD`). This check did not compare struct fields, enum variants, trait signatures
  or generic bounds. Those are **not verified** except where this guide names them.
- A comparison of `pub fn` declaration lines found no signature change for functions that exist in both revisions.
  Functions with the same name in several `impl` blocks were not separated by this check.
- Policy note: `AGENTS.md` says "Never use byte offsets for text cursors". Since 0.3.0,
  `TextInputState::move_cursor_to_offset` takes a character offset (owner decision D5; M26).

## 變更歷史

| 版本 | 日期 | 內容 | 影響範圍 |
|------|------|------|----------|
| draft 1 | 2026-11-07 | First draft from ROADMAP 007 P3. Covers all Unreleased CHANGELOG sections and three items found by source comparison that the CHANGELOG does not cover (M11 to M13). | `docs/guides/MIGRATION.md` |
| draft 2 | 2026-11-07 | M14 multi-page glyph atlas (ROADMAP 011); M3 advice now points to `with_config`. | `docs/guides/MIGRATION.md` |
| 0.3.0 | 2026-12-15 | M21 to M26: crate rename and version, accessibility state, carousel and zoom messages, scrim and status tokens, theme-following builders, character cursor offsets (ROADMAP 135). | `docs/guides/MIGRATION.md`, `examples/sdk-consumer/tests/migration_snippets.rs` |

### M15. Focus fallback and closed dialogs (behaviour, ROADMAP 068)

**What changed.** `AccessibilityAdapter::build_tree_update` and `build_tree_update` report the root as focused when the requested focus names no exported, visible node. Before, they exported the dangling ID, which AccessKit does not accept. A closed `Dialog` (and a closed `Modal`) takes no layout space and exports one hidden node with no descendants, so a control inside a dialog that just closed can no longer hold accessibility focus.

**Required action.** Tests that focus a synthetic ID and expect it back in `TreeUpdate::focus` should focus an exported node instead. `clear_widget_focus` is unchanged.

### M16. IME preedit cursor (breaking, ROADMAP 069)

`PlatformEvent::ImePreedit::cursor`, `TextInputState::preedit_cursor` and
`TextInputState::set_preedit` use `acmeui_core::PreeditCursor`. Hosts receiving
a platform event can pass its cursor straight to `set_preedit`. For synthetic
events, count **extended grapheme clusters** from the start of the preedit.
For example, the middle grapheme in `"é👩‍💻注"` is the entire emoji:

```rust
use acmeui_core::PreeditCursor;
use acmeui_textinput::TextInputState;

let mut field = TextInputState::new();
field.set_preedit("é👩‍💻注", PreeditCursor::Range { start: 1, end: 2 });
field.set_preedit("é👩‍💻注", PreeditCursor::Hidden);
```

A collapsed range draws the caret at that boundary. To request a visible
caret at the end of this example, pass `Range { start: 3, end: 3 }`. A hidden
cursor shows only the composition and its underline. Candidate windows
continue to anchor at the committed insertion point, adjusted for scrolling.

### M17. Decorative labels (breaking for struct literals, ROADMAP 070)

Existing `acmeui_widgets::Label { ... }` literals need a `decorative` field.
Set it to `false` to keep the label's accessible text. The `label`,
`label_with_size` and `label_builder` constructors supply this default.

For a purely visual glyph, set the field to `true` or call `decorative()` on the builder.

```rust
use acmeui_widgets::{WidgetNode, label_builder};

let swatch = label_builder::<()>("■").decorative().build();
assert!(matches!(swatch, WidgetNode::Label(l) if l.decorative));
```

The label still paints and occupies its usual layout slot. AccessKit omits
the label and skips its text when computing a parent's name. The external
SDK consumer compiles and tests both a migrated struct literal and this builder.

### M18. Solid triangle meshes (ROADMAP 073)

Render the union of the logical-pixel triangles in `DrawCommand::Mesh { triangles, color }` once, under the active clip and layer. Either winding is valid. Handle `SceneError::InvalidMesh` during preflight. Consumers of `acmeui_render_wgpu::batch::BatchPipeline` must also handle the new `Mesh` batch. The enum remains exhaustive so adding a primitive continues to surface missing backend support at compile time. Axis-aligned single lines retain their exact quad. Diagonal strokes now have butt caps and connected paths use bevel joins.

### M19. Label decorations (breaking for struct literals, ROADMAP 130)

Existing `acmeui_widgets::Label { ... }` literals need a `decoration` field.
Set it to `Default::default()`, which is `TextDecoration::None`. The `label`,
`label_with_size` and `label_builder` constructors supply this default.

`LabelBuilder::underline()` and `strikethrough()` set it, and `text()` uses
them for `TextType::Underline` and `TextType::Delete`:

```rust
use acmeui_widgets::{WidgetNode, label_builder, style::TextDecoration};

let struck = label_builder::<()>("Tea").strikethrough().build();
assert!(matches!(struck, WidgetNode::Label(l) if l.decoration == TextDecoration::Strikethrough));
```

A custom host that paints labels draws the line itself, in the text colour:
for each `(start, end, baseline)` in `acmeui_text::TextLayout::line_extents()`,
fill `label.decoration.line_rect(x + start, x + end, top + baseline, font_size)`.
The external SDK consumer compiles and tests a migrated struct literal and
these builders.

### M20. Vector button icons (breaking, ROADMAP 131)

Icons are Lucide vector drawings instead of Unicode glyphs:

- `Button::leading_icon` and `trailing_icon` take an `IconName`, not a string,
  and the fields are `Option<IconName>`. Hosts draw them with
  `acmeui_widgets::paint_icon` at the rects from `Button::content_layout`;
  the layout already reserves their room.
- `command_bar().action(icon, label, msg)` takes an `IconName` icon.
- `IconName` moved to `acmeui-widgets` (`acmeui_ui::IconName` still names
  it), gained `Filter`, `Save`, `Edit`, `Share`, `Home` and `Delete`, and is
  `#[non_exhaustive]`: add a wildcard arm to a `match`.
- `icon()` builds a decorative `Canvas`, not a `Label`. `IconName::char()`
  remains as a plain-text stand-in.
- `Canvas` gains `decorative`. Add `decorative: false` to `Canvas { .. }`
  literals; `CanvasBuilder::decorative()` sets it.

```rust
use acmeui_widgets::{IconName, WidgetNode, button};

let save: WidgetNode<()> = button("save", "Save").leading_icon(IconName::Save).into();
assert!(matches!(save, WidgetNode::Button(b) if b.leading_icon == Some(IconName::Save)));
```

An icon-only button (empty label) is named after its icon unless
`with_accessible_name` names it.

### M21. Crate names and version (breaking, ROADMAP 125 and 135)

The 14 library crates are named `acmeui-*` (owner decision D2): `acmeui-core`,
`acmeui-ui`, `acmeui-widgets` and so on. Their Rust paths are `acmeui_core::`
and so on. Directories stay `crates/acme-*`. The workspace version is `0.3.0`;
`DESIGN_SYSTEM_VERSION` stays `"0.2.0"`, because it versions the design-system
contract, not the crates.

```toml
# Before
acme-ui = { path = "../AcmeUI-Native/crates/acme-ui" }
# After
acmeui-ui = { path = "../AcmeUI-Native/crates/acme-ui" }
```

```rust
// Depend on `acmeui-ui = { .. }` and import `acmeui_ui::..`.
assert_eq!(acmeui_ui::VERSION, "0.3.0");
// The design-system contract keeps its own version.
assert_eq!(acmeui_ui::DESIGN_SYSTEM_VERSION, "0.2.0");
```

Compiled.

### M22. Accessibility state (breaking for struct literals, behaviour; ROADMAP 126 and 127)

acmeui-style `Style` gains `access: Option<Box<AccessState>>`. Add `access: None`
to `Style { .. }` literals, or use `..Default::default()`. `AccessState`
carries a role hint, name, checked, selected, current, value and (ROADMAP 127)
expanded state. The `Styled` setters are `access_role`, `access_name`,
`access_checked`, `access_selected`, `access_current`, `access_value` and
`access_expanded`. `WidgetNode::access_state()` reads them, and the
accessibility bridge reports them.

```rust
use acmeui_widgets::row;
use acmeui_widgets::style::Styled;

let filters: WidgetNode<()> = row::<()>()
    .access_name("Filters")
    .access_expanded(false)
    .access_value("2 active")
    .build();
let state = filters.access_state().expect("an access state");
assert_eq!(state.name.as_deref(), Some("Filters"));
assert_eq!(state.expanded, Some(false));
assert_eq!(state.value.as_deref(), Some("2 active"));
```

Compiled.

**Behaviour.** Components report state instead of glyph-prefixed names, so
tests that read names change:

- `radio` is a named radio button reporting checked, and `radio_group` is a radio group.
- `rating` reads "Rating" with value "3 of 5", and `carousel` dots read "Slides" with value "1 of 2".
- The active `stepper` step reports current.
- `toggle_group` items and `taskbar` windows are pressed toggle buttons.
- `button_group` is a radio group.
- `accordion` titles report expanded.
- Since ROADMAP 131, button names carry no icon glyph (M20).

### M23. Carousel, zoom view and action sheet messages (breaking, ROADMAP 127)

`carousel` sends `on_prev` and `on_next` in place of one `on_change`, and
`zoom_view` sends `on_zoom_in` and `on_zoom_out` in place of `on_zoom_change`.
`action_sheet` gains `on_cancel`; its Cancel button sent nothing before.

```rust,ignore
// Before
carousel::<Msg>("tour").on_change(Msg::Slide);
// After: one message per direction (`browser` feature)
carousel::<Msg>("tour").on_prev(Msg::Prev).on_next(Msg::Next);
zoom_view::<Msg>("photo").on_zoom_in(Msg::ZoomIn).on_zoom_out(Msg::ZoomOut);
```

Not compiled: `carousel` and `zoom_view` need the `browser` feature, which the
SDK consumer does not enable. The Gallery and acmeui-ui tests cover them.

`command_bar().id(..)` and `accordion().id(..)` are additive: without them the
keys are unchanged.

### M24. Scrim and status foreground tokens (breaking for struct literals and matches, ROADMAP 128)

acmeui-theme `ColorTokens` gains:

- `scrim`: `SCRIM_LIGHT` (40 % black), `SCRIM_DARK` (60 %) or `SCRIM_HIGH_CONTRAST` (80 %) in the built-in packs;
- `success_foreground`, `warning_foreground`, `danger_foreground` and `info_foreground`, each an `Option<ThemeColor>`.

Theme JSON reads and writes them. acmeui-style `ColorToken` gains `Scrim`,
`SuccessForeground`, `WarningForeground`, `DangerForeground` and
`InfoForeground`, and (ROADMAP 129) the four `*SoftForeground` variants.

- Add the fields to `ColorTokens { .. }` literals.
- Add arms to exhaustive `ColorToken` matches.

An unset status foreground resolves to `Theme::contrasting_foreground` of its fill.

```rust
use acmeui_theme::{SCRIM_LIGHT, Theme};
use acmeui_widgets::style::ColorToken;

let light = Theme::light();
assert_eq!(light.colors.scrim, SCRIM_LIGHT);
assert_eq!(ColorToken::Scrim.resolve(&light), SCRIM_LIGHT);
// Built-in packs leave the status foregrounds unset: the token falls
// back to the computed contrast colour of the fill.
assert_eq!(light.colors.success_foreground, None);
assert_eq!(
    ColorToken::SuccessForeground.resolve(&light),
    light.contrasting_foreground(light.colors.success)
);
```

Compiled. **Behaviour.** `backdrop` paints the scrim; it was transparent.

### M25. Default builders follow the theme (breaking, behaviour; ROADMAP 129)

These default builders now emit theme tokens that resolve at paint time, so
they follow the current theme:

- `badge` `build()`;
- `alert` and `banner` `build_default()` and `From`;
- `watermark()`.

Before, they fixed colours from `Theme::light()`. To fix a theme's colours,
use `build_with_theme`, `build(&theme)` or `watermark_with_theme`.

`WatermarkBuilder::color` is now a `ColorToken` field. Its setter still takes a
`ThemeColor` and stores it as `ColorToken::Direct`.

```rust
use acmeui_ui::foundations::watermark;
use acmeui_widgets::style::ColorToken;

let draft = watermark::<()>("Draft");
assert_eq!(draft.color, ColorToken::MutedForeground);
let fixed = watermark::<()>("Draft").color(acmeui_theme::Theme::dark().colors.danger);
assert!(matches!(fixed.color, ColorToken::Direct(_)));
```

Compiled.

### M26. Character cursor offsets (breaking, behaviour; 0.3.0)

`TextInputState::move_cursor_to_offset` takes a **character** offset: the
number of Unicode scalar values before the caret (owner decision D5). It used
to take a byte offset. A caret inside a grapheme cluster, such as between `e`
and a combining accent, still snaps back to the cluster's start. The field
`cursor` and the getter `cursor()` still report the byte index used to slice
the text.

```rust
let mut field = TextInputState::new();
field.text = "注音abc".to_string();
field.move_cursor_to_offset(2); // after "注音", not inside "注"
assert_eq!(field.cursor(), "注音".len());
// From a byte offset, count the characters before it.
let byte_offset = "注音a".len();
field.move_cursor_to_offset(field.text[..byte_offset].chars().count());
assert_eq!(field.cursor(), byte_offset);
```

Compiled. ASCII text behaves as before.

### M27. ChevronUp and glyph-free disclosure labels (breaking, behaviour; ROADMAP 150)

Changes:

- **`IconName::ChevronUp`:** a new icon. `IconName::ALL` has type `[IconName; 30]`. Code that names the array type, or compares its length with 29, needs `IconName::ALL.len()`. `IconName` is already `#[non_exhaustive]`, so `match` arms need no change.
- **`combobox`:** the toggle's `label` is empty. Its `leading_icon` is `ChevronDown` when closed and `ChevronUp` when open.
- **`navigation_menu`:**
  - A parent's `label` is its plain label. It no longer ends in " ▾"; the button has `trailing_icon: Some(ChevronDown)` instead.
  - The active child's `label` has no "▸ " prefix. `accessibility_selected()` reports `Some(true)` for it and `Some(false)` for its siblings.
- **`stepper`:**
  - The active step's arrow is a decorative icon canvas instead of a "▶" label.
  - `StepperBuilder::build()` requires `M: 'static`, as `From<StepperBuilder<M>>` already did.

```rust
use acmeui_ui::IconName;

assert!(IconName::ALL.contains(&IconName::ChevronUp));
assert_eq!(IconName::ALL.len(), 30);
```

`examples/sdk-consumer` checks the count.

### M28. Navigation labels without markers (behaviour; ROADMAP 152)

- **`sidebar` and `sidenav` with `on_select`:**
  - Button labels are the plain item label, or `"{icon} {label}"` for a `sidenav` text icon. They have no "▸ " prefix and no four-space pad.
  - Collapsed `sidebar` items without an icon show only the first character.
  - The current item keeps the primary variant and reports `accessibility_selected() == Some(true)`.
- **`anchor` links:**
  - Top-level titles have no "▸ " / "  " prefix, and nested entries read "  · {title}".
  - As buttons, the active link is primary and selected.
  - As labels, the active link has `text_color: Some(ColorToken::Primary)` and `access.current == Some(AccessCurrent::Location)`.

Tests that matched on the marker text need to read these states instead.

### M29. Window chrome icons and resize grips (breaking, behaviour; ROADMAP 153)

- **New icons:** `IconName` gains `Maximize`, `MoreHorizontal` and `MoreVertical`, so `IconName::ALL` has type `[IconName; 33]`.
- **`window_controls` and `title_bar`:** the minimize and maximize buttons have empty labels. Their `leading_icon` is `Minus` / `Maximize`, and their names are unchanged.
- **Resize grips:** the `resize_handle` and `resizable` handles hold a decorative canvas instead of a "║" / "═" / "⋮" / "⋯" label.
- **`drag_region`:** it holds the decorative `MoreHorizontal` icon instead of a "⋯" label.

`examples/sdk-consumer` checks the icon count.

### M30. Status tray vector icons and the Refresh icon (breaking, behaviour; ROADMAP 154)

- **`StatusIndicator`:**
  - It has a new public field, `vector_icon: Option<IconName>`. Struct literals need `vector_icon: None`; `StatusIndicator::new` sets it.
  - `.vector_icon(name)` draws `name` before the label instead of the `icon` text, and the chip label is then the label alone.
  - An empty `icon` string now gives the label without a leading space.
- **`IconName::Refresh`:** a new icon, so `IconName::ALL` is `[IconName; 34]`.
- **`pull_to_refresh`:** the indicator row's first child is a decorative icon canvas instead of a "↻" / "↓" label.

```rust
use acmeui_ui::desktop::{StatusIndicator, status_tray};
use acmeui_ui::{IconName, Tone, WidgetNode};

let tray: WidgetNode<()> = status_tray("tray")
    .indicator(StatusIndicator::new("", "Online").tone(Tone::Success).vector_icon(IconName::Success))
    .into();
```

### M31. Image icon, OTP cells and drawn legend swatches (behaviour; ROADMAP 155)

- **`IconName::Image`:** a new icon, so `IconName::ALL` is `[IconName; 35]`.
- **`input_otp`:** each cell is a `WidgetNode::Card` with `CardVariant::Outlined` instead of a `Stack`. A filled cell holds one label; an empty cell holds nothing instead of a "□" label.
- **Closed `lightbox`:** the indicator is a decorative canvas instead of a "📷" label.
- **`pie_chart` and `donut_chart` legend rows:** each starts with a decorative 10 × 10 canvas filled with the slice colour instead of a coloured "■" label.

### M32. Drawn slider tracks (behaviour; ROADMAP 162)

- **`slider` without `show_value`:** the node is a `WidgetNode::Canvas` instead of a `Row` of a fill and a remainder. With `show_value`, its column holds the value label and then that canvas.
- **`range_slider`:** its column starts with a `WidgetNode::Canvas` instead of a `Stack` of two cards.
- **Width:** each canvas takes the full width and is 20 px tall.
- **Messages:** `on_change` is the canvas's click message. A disabled `range_slider` sends nothing.

### M33. Password input mask and toggle (behaviour; ROADMAP 164)

- **Mask:** a hidden value shows one `"•"` per character, and an empty one shows nothing, so the placeholder appears. It was always six dots. The field's `password` flag is set whenever the value is hidden.
- **Toggle:** its label is empty and its `leading_icon` is `IconName::Eye`, or `IconName::EyeOff` while shown. Its name and toggled state are unchanged.
- **Layout:** the row takes the full width and the field grows to fill it.

### M34. Tag chips (behaviour; ROADMAP 168)

- **Tags:** each tag in `tag_input`'s tag row is a `WidgetNode::Card` with `CardVariant::Muted` instead of a `Row`. Its only child is the `Row` that holds the label and the remove button.
- **Remove button:** it uses `ButtonVariant::Subtle` and `ButtonSize::XS`. Its name and message are unchanged.
- **`max_tags`:** a non-zero `max_tags` disables the text input once that many tags are present.

### M35. Multi-select chips and selected icon buttons (behaviour; ROADMAP 169)

- **`multi_select`:** each chosen option in the tag row is a `WidgetNode::Card` with `CardVariant::Muted`. Its only child is the `Row` of the label and the Close icon. A disabled `multi_select` does not show its option list, even with `open(true)`.
- **`icon_button`:** with `selected(true)` it is drawn `ButtonVariant::Primary`, whatever `variant` says, and reports `accessibility_toggled() == Some(true)`.

### M36. Drawn progress track (behaviour; ROADMAP 172)

- **Tree:** `progress(..).build()` is a `Row` with no fixed width. Its first child is a `WidgetNode::Canvas`, `track_width` wide and as tall as the size's track, with an accessible label such as "Progress 64%". With `show_label`, the percentage `Label` is the second child. Before, the row held a fill `Column`, an optional spacer `Column` and the label.
- **Colour:** the fill uses the tone's background token, so `tone` now changes the colour.

### M37. Foundations chrome (behaviour; ROADMAP 173)

- **`chip` and `kbd`:** they return a `WidgetNode::Card` holding the `Label`. Before, they returned the `Label` itself.
- **`kbd_combo`:** each key is a `kbd` card. Before, each key was a `Label` reading "[key]". The "+" separators are still labels.
- **`avatar`:** it returns a sized Muted `Card` with the initials `Label` as its only child. Before, it returned a `Stack` of a Plain card and the label.
- **`callout` and `notice`:** still cards, now Muted (`callout`) or Outlined (`notice`) with padding.

### M38. Dock tabs and content box (behaviour; ROADMAP 174)

- **Tabs:** each tab in `dock(..)`'s first row is a `WidgetNode::Card`, keyed by the panel id and marked selected when active. The card holds a row with the title `Label` and, for a closable panel, the Close `Button`. Before, each tab was a bare `Label`.
- **Content:** the second child is an Outlined `Card` holding the active panel's content. Before, the content was the second child itself.

### M39. Filled tag (behaviour; ROADMAP 175)

- **Tree:** `tag(..).build()` is a Plain `WidgetNode::Card` with radius 4. Its only child is the row that holds the label and, if `removable`, the remove button. Before, the row itself was returned.
- **Colour:** the card's background is the tone's soft token (Secondary for Neutral), or `color` when set. The label's text uses the matching foreground token, or a fixed contrasting ink for `color`.

### M40. Closed about dialog and bottom sheet (behaviour; ROADMAP 176)

- **Closed:** both default to `open: false`. A closed one now builds into an empty `WidgetNode::Column` carrying its id key. Before, it drew its whole content whether open or not.
- **To keep showing it:** call `.open(true)`, as the Gallery's demos do. The open tree is unchanged.

### M41. Accordion content inset (tree; ROADMAP 178)

- **Content:** an open section's content is wrapped in a `WidgetNode::Column` with 8 px padding, after its title button. Before, the content followed the title directly.
- **Titles:** each title button has a leading `ChevronDown` (open) or `ChevronRight` (closed) icon.

### M42. Descriptions rows (tree; ROADMAP 181)

- **`column(n > 1)`:** every n label-value pairs sit in a `WidgetNode::Row` with a 16 px gap, in order; the last row may hold fewer. Before, `column` was ignored and each pair was a direct child.
- **`column(1)` (the default) and `column(0)`:** unchanged; each pair is a direct child.

### M43. Image view placeholder (tree; ROADMAP 184)

- **Placeholder card:** its children are the decorative Image icon canvas, the label and, when set, the description. Before, the label was the first child.
- **Description:** a label with a 12 px font size and the MutedForeground text token.

### M44. Navigation view divider and Tab style (tree; ROADMAP 185)

- **Divider:** a decorative `WidgetNode::Canvas` that paints a 1 px line in the Border token. Before, it was an empty `WidgetNode::Column`.
- **Tab style:** the view is a `WidgetNode::Column` of the navigation, a horizontal divider and the content. Before, every style built the same row.
- **Other styles:** still a row of the navigation, a vertical divider and the content, now 8 px apart.

### M45. Notification button row (tree; ROADMAP 188)

- **Buttons:** the action button and the close control are children of a right-aligned `WidgetNode::Row` keyed `{id}_actions`, the card's last child. Before, each was a direct child of the card.
- **Close control:** a Subtle icon button. The keys and the order of both buttons are unchanged.
- **No buttons:** the row is left out.

### M46. Dropdown trigger chevron (tree; ROADMAP 189)

- **Trigger button:** it has a trailing chevron icon, ChevronDown when closed and ChevronUp when open, and its accessibility state reports `expanded`. Before, it was a plain text button.
- **Labels:** a label that ends with "▾" or "▴" now shows both the character and the chevron; drop the character.
- **Whole-tree comparisons:** a test that compares the full popover or menu tree must expect the new trigger.

### M47. Backdrop content column (tree; ROADMAP 192)

- **Content:** the child is wrapped in a `WidgetNode::Column` keyed `{id}_content`, 100% wide and high, centred on both axes. Before, the child was a direct child of the stack.
- **Scrim:** unchanged; it is still the stack's first child.

### M48. Stepper chevrons (tree; ROADMAP 202)

- **Children:** step, chevron, step, ... ; n steps have 2n - 1 children. Before, a `separator()` sat between steps and an icon preceded the current step.
- **Current step:** a Primary label that still reports `current: step`; no marker icon.
- **Later steps:** MutedForeground labels; finished steps are plain.

### M49. Tree rows (layout and behaviour; ROADMAP 205)

- **Layout:** each visible node is a synthetic Row layout, at least 24 px high, padded left by depth x `indent`, whose child is the node content's layout. Before, each was an empty 24 px leaf.
- **Unbounded trees:** with `viewport_height` 0 (the default) every visible node is laid out. Before, only the overscan rows were.
- **Accessibility:** a content root reads its own layout rect, not its row's.
- **New API:** `Tree::visible_tree_nodes()` returns the tree's own nodes and depths in visible order.

### M50. Timeline markers (tree; ROADMAP 213)

- **Marker:** each item's first child is a `WidgetNode::Column` with 6 px padding. Before, it was a `WidgetNode::Card` whose variant came from the kind.
- **Dot:** still the marker's only child; its colour now comes from the kind (Default MutedForeground, Success, Warning, Danger, Info). Before, it was always Foreground.
- **Text:** the description and timestamp labels use MutedForeground.

### M51. Accordion and drawer messages (struct fields; ROADMAP 215)

- **`AccordionBuilder`:** new public field `on_toggle: Option<fn(usize) -> M>`. A struct literal must set it; `accordion()` sets it to `None`.
- **`DrawerBuilder`:** new public field `on_open: Option<M>`. A struct literal must set it; `drawer(id)` sets it to `None`.
- **`TagBuilder`:** gains `on_remove: Option<M>`, but it already had a private field, so it could not be built with a literal outside the crate.
- **Behaviour:** without the new methods, the tree and messages are unchanged.

### M52. Gauge value and label (tree; ROADMAP 218)

- **Root:** a `WidgetNode::Column` keyed `{id}_chart`, `size` wide, items centred. Before, the gauge was a single `WidgetNode::Canvas`.
- **Children:** the dial canvas (key `{id}_gauge`, same accessible name), a label with the percentage at 18 px, then the label text in MutedForeground when `label` is set.
- **Size:** the dial canvas is `size` wide and only as tall as the arc (63 px at size 120). Before, it was `size` square, so the gauge is now shorter by about a third of `size`, minus the text below it.

### M53. Progress ring label (tree; ROADMAP 219)

- **Label:** with `show_label`, the Stack's second child is a `WidgetNode::Column` keyed `{key}_label`, the ring's size, with items and content centred. Its only child is the percentage label, at a quarter of the ring's size (10 to 24 px). Before, the second child was that label, at the default size.
- **Track:** the ring's and the gauge's tracks paint the Border token instead of Muted.

### M54. Color picker chips (tree; ROADMAP 220)

- **Cards:** the closed card, the open preview and each swatch card hold a `WidgetNode::Row` of a 16 px chip `Card` and the name `Label`. Before, each held the `Label` directly.
- **Chip:** a Plain card filled with the colour, or an empty Outlined card when there is no colour or the hex does not parse.
- **Text:** a selected hex that matches a swatch, ignoring case, shows the swatch's name, not the hex; no selection shows "No color" in MutedForeground, not "None".
- **Selection:** a swatch counts as chosen when its hex matches ignoring case.

### M55. Word wrap and component labels (behaviour; ROADMAP 229)

- **`LabelWrap::Word` and `TextWrapMode::Word`:** they break between words, and break a word between characters only when it is wider than the line. Before, such a word overflowed. A painter that maps `LabelWrap::Word` to `acmeui_text::TextWrap` itself should use `TextWrap::WordOrGlyph` to match layout.
- **Components:** the text labels of `mobile_loader`, `mobile_banner`, `mobile_action` and `toast`, the two of `mobile_list_item` and `mobile_notification`, and the two of `property_grid` use `LabelWrap::Word`, not `LabelWrap::Character`.
- **Unchanged:** `Character` still breaks between any characters, and the tree is unchanged.

### M56. Tabs and color picker selection (API; ROADMAP 234)

- **`TabsBuilder::on_select`:** a new `pub on_select: Option<fn(usize) -> M>`; each tab button sends `select(index)`. `TabsBuilder` has a private field, so no literal can break.
- **`ColorPickerBuilder::on_select`:** a new `pub on_select: Option<fn(&str) -> M>`. A `ColorPickerBuilder { .. }` literal needs `on_select: None`.
- **Tree:** with `on_select` set, each open-picker swatch `Card` sits inside a `Column` keyed `{id}-s{index}-select` that carries the message; without it, the tree is unchanged.
- **Unchanged:** `on_change` is still stored and still not sent.

### M57. Unchanged text is not measured again (behaviour; ROADMAP 235)

- **`LayoutEngine::compute_with_text`:** a text leaf is shaped when it is new, its spec changed, it needs a wrap width it does not remember, or the font system has another `measurement_id`. Before, every leaf was shaped on every call.
- **Diagnostics:** `FontSystem::shape_calls`, `shape_cache_hits`, and the `used_multiple_fonts` and `distinct_fonts_used` diagnostics therefore do not change in a call that shapes nothing. Read them after your own `shape` or `prepare`.
- **`FontSystem::measurement_id`:** new. Compare it for equality to keep your own measured sizes.
- **Unchanged:** layout results and pixels.

### M58. Cheaper hover and scroll frames (additive; ROADMAP 236)

- **`acmeui_widgets::FrameReuse<K, L>`:** keep the widget tree, `LayoutNode` and `LayoutSnapshot` of a frame. Call `paint_only` for an event that the widget tree does not read, and `invalidate` for every other event, tick, asynchronous result, accessibility action and font change; an unreported change can paint the old layout. Use one per window. `take` then returns the last layout or `None`, which means build it; `keep` stores it.
- **`Painter::is_visible_within(rect, margin)` with `TextStyle::ink_margin(text)`:** ask before shaping text inside a clip. The rect must cover the whole text, so enlarge it when lines may overflow their layout rect.
- **Glyph atlas:** text that is skipped is not prepared, so its glyphs age. They are rasterized again if the atlas needed their room.

```rust
let style = TextStyle::default();
painter.with_clip(viewport, |painter| {
    painter.with_offset(0.0, -scroll, |painter| {
        for (text, rect) in &lines {
            if painter.is_visible_within(*rect, style.ink_margin(text)) {
                // shape, prepare and paint `text`
            }
        }
    });
});
```

### M59. Inputs send their new value (behaviour, breaking for struct literals; ROADMAP 237)

- **`on_value(f)`:** new. `f` is a `fn` that turns the value after the interaction into your message. It takes the place of the fixed message below. The host stays the owner of the value.

| Input | `on_value` receives | Fixed message it replaces |
|---|---|---|
| `select`, `autocomplete`, `mentions` | `&str`, the option's value | `on_select` |
| `tree_select` | `&str`, the node's value | `on_change` |
| `cascader` | `&[String]`, the path to the option | `on_change` |
| `multi_select` | `&[String]`, the whole new selection | `on_change` |
| `transfer` | `&TransferState`, both lists and their selections | `on_change` |
| `tag_input` | `&[String]`, the tags that are left after a removal | `on_remove` |
| `number_input`, `slider`, `rating` | `f64`, `f32`, `u32` | `on_change` |
| `range_slider`, `time_picker` | `f64, f64` (low, high); `u32, u32` (hour, minute) | `on_change` |

- **Behaviour:** these inputs send the fixed message when `on_value` is not set. Most of them stored it and never sent it, so a message you set earlier may now arrive. `autocomplete.on_change` now reaches the text input inside it. `color_picker.on_change` is still not sent.
- **`on_toggle(message)`:** new on `select`, `multi_select`, `tree_select`, `cascader` and `time_picker`. It is sent when the closed input, or the header of the open one, is clicked. Change `open` in your update.
- **Tree:** a part that sends a message sits in a `Column` with that message. Without any message the tree is unchanged, except that an open `time_picker` shows an hour above 23 or a minute above 59 wrapped, as its steppers count.
- **`multi_select`:** with a message, the icon on a chip removes that chip.
- **`Canvas::on_pointer(f)`:** new. `f` receives a `CanvasPointer` for a press and each move of its drag. The callback of the press serves the whole drag. `HitRegistry::handle_pointer_button` and `handle_pointer_move` send the messages and now need `M: 'static`. Hosts with their own routing call `acmeui_widgets::hit_bridge::pointer_messages`; `dispatch_pointer_*` do not send them.
- **`ClickDetector::hold` and `held`:** new. They keep the callback of the press. Call `ClickDetector::cancel` when the window loses the focus, because the release may not arrive.
- **Struct literals:** the builders above have the new public fields `on_value` and `on_toggle`, `Canvas` has `on_pointer`, and `HitRegistry` has `pointers`. Use the builder functions, or add `None` or an empty map.
- **IME area:** the runtime also reads `Application::ime_cursor_area` after each frame of the focused window. While composing, `None` keeps the area of the last frame; it used the mouse position.
- **Known limit:** a slider with `on_value` has no keyboard or assistive-technology control. Offer a `number_input` beside it where that matters.

```rust
#[derive(Clone)]
enum Msg {
    CityToggle,
    City(String),
    Volume(f32),
}

let city = select("city")
    .option(SelectOption::new("Taipei", "tpe"))
    .open(state.city_open)
    .on_toggle(Msg::CityToggle)
    .on_value(|value| Msg::City(value.to_owned()));
let volume = slider("volume").value(state.volume).on_value(Msg::Volume);
```
