//! AcmeUI Native Gallery — Navigation-based demo with 8 categories,
//! component page templates, 4 reference app templates, and screenshot mode.
//!
//! Architecture:
//!
//!   ┌───────────────────────────────────────────────────────────────┐
//!   │  Application::frame()  — pipeline orchestration               │
//!   ├───────────────────────────────────────────────────────────────┤
//!   │  render/frame.rs — pipeline helpers (build_theme, ...)        │  Layer 4
//!   │  render/frame.rs — RenderCtx + standalone render functions    │   Frame Rendering
//!   ├───────────────────────────────────────────────────────────────┤
//!   │  events/ module                                              │
//!   │   ├── hit.rs       — hit_test (pure query)                   │  Layer 1
//!   │   ├── activate.rs  — ActivationCtx + handle_message          │  Layer 2
//!   │   ├── ime.rs       — compute_ime_caret_rect                  │   State Transition
//!   │   ├── dispatch.rs  — per-event-type handlers                 │  Layer 3
//!   │   │                 (each takes explicit refs)               │   Event Routing
//!   ├───────────────────────────────────────────────────────────────┤
//!   │  Gallery (this file)                                          │
//!   │   ├── event()  — match → dispatch (Layer 4)                  │  Layer 4
//!   │   ├── description / content_area  (widget tree builders)     │   Event Match
//!   │   └── page dispatcher + builders  (pages/*.rs)                │
//!   ├───────────────────────────────────────────────────────────────┤
//!   │  render/ module                                               │
//!   │   ├── content.rs   →  render_content (DFS dispatch)           │  Layer 2
//!   │   ├── hit_test.rs  →  collect_hit_regions                     │   Widget Rendering
//!   │   ├── style.rs     →  push_widget_style / shadow              │
//!   │   └── text.rs      →  add_text (shape → prepare → push)      │
//!   ├───────────────────────────────────────────────────────────────┤
//!   │  render/ module (cont.)                                       │
//!   │   ├── geometry.rs  →  quad_rect, rgba, point_in_rect          │  Layer 1
//!   │   └── layout.rs    →  extract/apply gallery layout            │   Primitives
//!   ├───────────────────────────────────────────────────────────────┤
//!   │  helpers.rs — build_sidebar/toolbar, sf, kpi_card, tree_*    │  Standalone
//!   │  types.rs   — GalleryMessage, HitRegion, Density, constants   │   Utilities
//!   └───────────────────────────────────────────────────────────────┘
//!
//! All button hit-regions are collected via a single DFS walk across the
//! widget+layout tree — no magic‑number indexing is used anywhere.

// Module declarations
mod events;
mod focus;
mod helpers;
mod pages;
mod render;
mod rt_shadow;
mod types;

use acme_accessibility::AccessibilityAdapter;
use acme_core::{ClickDetector, Color, HitTestLayer, NodeId, Point, Scene};
use acme_layout::{LayoutEngine, LayoutNode, WidgetLayoutContext};
use acme_platform::{
    Application, Clipboard, FrameContext, PlatformEvent, PlatformKey, WindowConfig, WindowId,
};
use acme_text::{FontSystem, GlyphAtlas};
use acme_textinput::TextInputState;
use acme_widgets::retained_binding::{RetainedBinding, bind_retained, is_synthetic};
use acme_widgets::{WidgetNode, column, row, scroll_view};

#[cfg(test)]
use crate::events::hit_test;
use crate::events::{
    ActivationCtx, compute_ime_caret_rect, drop_stale_preedit, handle_enter_space_key,
    handle_general_key, handle_ime_commit, handle_ime_preedit, handle_pointer_moved,
    handle_pointer_pressed, handle_pointer_released, handle_scroll_event, handle_tab_key,
    handle_tree_arrow_key, same_hit_list,
};
use crate::focus::{FocusTarget, resolve_focus};
use crate::render::{
    RenderCtx, apply_gallery_styles, build_hit_layer, build_layout_context, build_theme,
    collect_data_widget_hits, collect_hit_regions, compute_scroll_state, compute_toolbar_labels,
    extract_gallery_ids, hit_layer_fingerprint, render_page_content, render_sidebar,
    render_text_input_overlay, render_toolbar,
};
use crate::types::*;

/// Layout root for one frame: retained IDs when a binding exists, otherwise the
/// sequential IDs of the pre-retained pipeline.
fn layout_root(
    description: &WidgetNode<GalleryMessage>,
    binding: Option<&RetainedBinding<'_>>,
    context: &WidgetLayoutContext,
) -> LayoutNode {
    match binding {
        Some(binding) => description.to_layout_with_binding(binding, context),
        None => description.to_layout_with_context(NodeId::new(1), context),
    }
}

#[cfg(test)]
mod dpi_tests;
#[cfg(test)]
mod focus_tests;
#[cfg(test)]
mod hover_press_tests;
#[cfg(test)]
mod retained_ids_tests;
#[cfg(test)]
mod shell_contrast_tests;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();
    acme_platform::run(Gallery::new())?;
    Ok(())
}

// ── Gallery State ───────────────────────────────────────────────────────────

struct Gallery {
    // Navigation
    selected_category: usize,
    selected_page: usize,

    // Appearance
    dark: bool,
    density: Density,
    show_focus_rings: bool,

    // Interaction
    cursor: (f32, f32),
    /// Index into `button_info` under the pointer. Re-derived after every frame.
    hovered: Option<usize>,
    /// Index into `button_info` of the press. Cleared when the page or the hit
    /// list changes, so a release never activates a different widget.
    pressed: Option<usize>,
    /// Page `button_info` was built for.
    hit_page: Option<(usize, usize)>,
    /// Index of the focused hit region in `button_info` (valid for the last frame).
    focused: usize,
    /// Stable identity of the focused region; `focused` is re-resolved from it.
    focused_target: Option<FocusTarget>,
    scroll: f32,
    max_scroll: f32,
    button_info: Vec<HitRegion>,
    hit_layer: HitTestLayer,
    hit_layer_fingerprint: u64,
    click_detector: ClickDetector,
    event_seq: u64,

    // Text Input / IME state
    text_input: TextInputState,
    text_input_rect: [f32; 4],
    /// Window-client IME caret rect `[x,y,w,h]` when text input is focused.
    ime_caret_window_rect: Option<[f32; 4]>,
    ime_text: String,
    /// Last frame scale factor (for caret geometry outside `frame`).
    last_scale_factor: f32,

    // ── Data / Nav demo interaction state (lives on Gallery; widgets rebuild) ──
    /// Bit `i` ⇒ `TREE_EXPAND_KEYS[i]` is expanded.
    tree_expanded: u32,
    tree_selected: Option<&'static str>,
    table_sort_col: Option<usize>,
    table_sort_asc: bool,
    /// Original (pre-sort) row index.
    table_selected_row: Option<usize>,
    vlist_scroll: f32,
    nav_rail_selected: usize,
    tab_bar_selected: usize,
    tab_bar_zh_selected: usize,
    /// Content-space viewport rects updated each frame (hit/scroll routing).
    tree_viewport_rect: [f32; 4],
    table_viewport_rect: [f32; 4],
    vlist_viewport_rect: [f32; 4],
    /// Window-space clip of the page scroll viewport (for scrolled hit tests).
    scroll_clip_rect: [f32; 4],

    // Systems
    fonts: FontSystem,
    atlas: GlyphAtlas,
    layout: LayoutEngine,
    clipboard: Option<Clipboard>,
    accessibility: AccessibilityAdapter,

    // Retained tree: stable NodeIds for layout and accessibility (ROADMAP 003)
    retained: rt_shadow::RetainedStep,

    // Screenshot mode
    #[allow(dead_code)]
    screenshot_config: Option<ScreenshotConfig>,
}

impl Gallery {
    fn new() -> Self {
        Self {
            selected_category: 0,
            selected_page: 0,
            dark: false,
            density: Density::Comfortable,
            show_focus_rings: true,
            cursor: (0.0, 0.0),
            hovered: None,
            pressed: None,
            hit_page: None,
            focused: 0,
            focused_target: None,
            scroll: 0.0,
            max_scroll: 0.0,
            button_info: Vec::new(),
            hit_layer: HitTestLayer::new(),
            hit_layer_fingerprint: 0,
            click_detector: ClickDetector::new(),
            event_seq: 0,
            text_input: TextInputState::new(),
            text_input_rect: [0.0; 4],
            ime_caret_window_rect: None,
            ime_text: String::new(),
            last_scale_factor: 1.0,
            tree_expanded: TREE_EXPAND_DEFAULT,
            tree_selected: None,
            table_sort_col: None,
            table_sort_asc: true,
            table_selected_row: None,
            vlist_scroll: 0.0,
            nav_rail_selected: 0,
            tab_bar_selected: 0,
            tab_bar_zh_selected: 1,
            tree_viewport_rect: [0.0; 4],
            table_viewport_rect: [0.0; 4],
            vlist_viewport_rect: [0.0; 4],
            scroll_clip_rect: [0.0; 4],
            fonts: FontSystem::new(),
            atlas: GlyphAtlas::default(),
            layout: LayoutEngine::new(),
            clipboard: Clipboard::new().ok(),
            accessibility: AccessibilityAdapter::new(0),
            retained: rt_shadow::RetainedStep::new(),
            screenshot_config: None,
        }
    }

    fn sync_hit_layer(&mut self) {
        let fp = hit_layer_fingerprint(&self.button_info, self.scroll, self.scroll_clip_rect);
        if fp != self.hit_layer_fingerprint {
            self.hit_layer = build_hit_layer(&self.button_info, self.scroll, self.scroll_clip_rect);
            self.hit_layer_fingerprint = fp;
        }
    }

    // ── Top-level Widget Tree Builder ────────────────────────────────────────

    fn description(&self) -> WidgetNode<GalleryMessage> {
        row()
            .key("gallery_root")
            .child(crate::helpers::build_sidebar(self.selected_category))
            .child(self.content_area())
            .build()
    }

    fn content_area(&self) -> WidgetNode<GalleryMessage> {
        let page = self.render_page();
        column()
            .key("content_area")
            .child(crate::helpers::build_toolbar(
                self.dark,
                self.density.label(),
                self.show_focus_rings,
            ))
            .child(scroll_view("content_scroll").child(page).build())
            .build()
    }

    /// Resolve against a fresh description; cached hit messages are not the
    /// action source for the retained-container demo.
    fn focused_activation_message(&mut self) -> Option<GalleryMessage> {
        let target = self.focused_target?.node;
        let description = self.description();
        self.retained.reconcile(&description).ok()?;
        let binding = bind_retained(std::slice::from_ref(&description), self.retained.tree());
        if !self.retained.accept_binding(binding.mismatches()) {
            return None;
        }
        acme_accessibility::AccessibilityAction::Activate(target)
            .activation_message(&description, &binding)
    }

    // ── Page Dispatcher (defined in pages/mod.rs via impl Gallery) ──────────
    // render_page, component_page, build_component_page, page_section
    // are in pages/component.rs
    // Foundations category: pages/foundations.rs
    // Inputs category: pages/inputs.rs
    // etc.
}

// ── Application Trait ───────────────────────────────────────────────────────

impl Application for Gallery {
    fn window_config(&self) -> WindowConfig {
        if let Some(ref sc) = self.screenshot_config {
            return WindowConfig {
                title: "AcmeUI Native Gallery — Screenshot Mode".into(),
                width: sc.width as f64,
                height: sc.height as f64,
                ..WindowConfig::default()
            };
        }
        WindowConfig {
            title: "AcmeUI Native Gallery".into(),
            width: 1280.0,
            height: 800.0,
            ..WindowConfig::default()
        }
    }

    fn event(&mut self, event: PlatformEvent) -> bool {
        match event {
            PlatformEvent::PointerMoved { x, y, .. } => {
                self.sync_hit_layer();
                handle_pointer_moved(
                    &mut self.cursor,
                    &mut self.hovered,
                    x,
                    y,
                    &self.hit_layer,
                    &mut self.click_detector,
                )
            }
            PlatformEvent::PointerButton {
                pressed, button, ..
            } => {
                self.sync_hit_layer();
                if pressed {
                    handle_pointer_pressed(
                        &mut self.pressed,
                        &mut self.text_input,
                        self.text_input_rect,
                        self.cursor,
                        &self.hit_layer,
                        &mut self.click_detector,
                        button,
                        &mut self.event_seq,
                        self.dark,
                        &mut self.fonts,
                        self.last_scale_factor,
                        &mut self.ime_caret_window_rect,
                    )
                } else {
                    let act_ctx = ActivationCtx {
                        dark: &mut self.dark,
                        density: &mut self.density,
                        show_focus_rings: &mut self.show_focus_rings,
                        selected_category: &mut self.selected_category,
                        selected_page: &mut self.selected_page,
                        scroll: &mut self.scroll,
                        nav_rail_selected: &mut self.nav_rail_selected,
                        tab_bar_selected: &mut self.tab_bar_selected,
                        tab_bar_zh_selected: &mut self.tab_bar_zh_selected,
                        tree_expanded: &mut self.tree_expanded,
                        tree_selected: &mut self.tree_selected,
                        table_sort_col: &mut self.table_sort_col,
                        table_sort_asc: &mut self.table_sort_asc,
                        table_selected_row: &mut self.table_selected_row,
                    };
                    handle_pointer_released(
                        &mut self.pressed,
                        self.cursor,
                        &self.button_info,
                        &self.hit_layer,
                        &mut self.click_detector,
                        button,
                        &mut self.event_seq,
                        act_ctx,
                    )
                }
            }
            PlatformEvent::Scroll { delta_y, .. } => {
                let handled = handle_scroll_event(
                    self.selected_category,
                    self.selected_page,
                    self.cursor,
                    self.vlist_viewport_rect,
                    self.scroll,
                    self.max_scroll,
                    &mut self.vlist_scroll,
                    &mut self.scroll,
                    delta_y,
                );
                self.sync_hit_layer();
                handled
            }
            PlatformEvent::Key {
                key: PlatformKey::Tab,
                pressed: true,
                shift,
                ..
            } => handle_tab_key(
                &mut self.focused,
                &mut self.focused_target,
                &mut self.text_input,
                self.text_input_rect,
                self.dark,
                &mut self.fonts,
                self.last_scale_factor,
                &mut self.ime_caret_window_rect,
                &self.button_info,
                shift,
            ),
            PlatformEvent::Key {
                key: PlatformKey::Enter | PlatformKey::Space,
                pressed: true,
                ..
            } => {
                if !self.text_input.focused {
                    let typed_demo = self.selected_category == 6 && self.selected_page == 0;
                    let message = typed_demo
                        .then(|| self.focused_activation_message())
                        .flatten();
                    let mut act_ctx = ActivationCtx {
                        dark: &mut self.dark,
                        density: &mut self.density,
                        show_focus_rings: &mut self.show_focus_rings,
                        selected_category: &mut self.selected_category,
                        selected_page: &mut self.selected_page,
                        scroll: &mut self.scroll,
                        nav_rail_selected: &mut self.nav_rail_selected,
                        tab_bar_selected: &mut self.tab_bar_selected,
                        tab_bar_zh_selected: &mut self.tab_bar_zh_selected,
                        tree_expanded: &mut self.tree_expanded,
                        tree_selected: &mut self.tree_selected,
                        table_sort_col: &mut self.table_sort_col,
                        table_sort_asc: &mut self.table_sort_asc,
                        table_selected_row: &mut self.table_selected_row,
                    };
                    if typed_demo {
                        message.is_some_and(|message| events::handle_message(&mut act_ctx, message))
                    } else {
                        handle_enter_space_key(
                            &self.text_input,
                            &self.button_info,
                            self.focused,
                            act_ctx,
                        )
                    }
                } else {
                    false
                }
            }
            PlatformEvent::Key {
                ref key,
                pressed: true,
                ..
            } if !self.text_input.focused
                && self.selected_category == 4
                && self.selected_page == 0
                && matches!(
                    key,
                    PlatformKey::ArrowLeft
                        | PlatformKey::ArrowRight
                        | PlatformKey::Home
                        | PlatformKey::End
                ) =>
            {
                handle_tree_arrow_key(key, &mut self.tree_selected, &mut self.tree_expanded)
            }
            PlatformEvent::Key {
                ref key,
                pressed,
                ctrl,
                shift,
                ref text,
                ..
            } => handle_general_key(
                &mut self.text_input,
                key,
                pressed,
                ctrl,
                shift,
                text.as_deref(),
                &self.clipboard,
                self.text_input_rect,
                self.dark,
                &mut self.fonts,
                self.last_scale_factor,
                &mut self.ime_caret_window_rect,
            ),
            PlatformEvent::ImePreedit { text, cursor, .. } => handle_ime_preedit(
                &text,
                cursor,
                &mut self.text_input,
                self.text_input_rect,
                self.dark,
                &mut self.fonts,
                self.last_scale_factor,
                &mut self.ime_caret_window_rect,
            ),
            PlatformEvent::ImeCommit { text, .. } => handle_ime_commit(
                &text,
                &mut self.text_input,
                &mut self.ime_text,
                self.text_input_rect,
                self.dark,
                &mut self.fonts,
                self.last_scale_factor,
                &mut self.ime_caret_window_rect,
            ),
            PlatformEvent::AccessibilityScrollIntoView { node_id, .. } => {
                // Scroll to the top of the page as a best-effort response.
                // A full implementation would resolve `node_id` against the
                // layout snapshot and scroll the nearest scroll container so
                // that the target rect becomes visible.
                self.scroll = 0.0;
                tracing::debug!("AccessibilityScrollIntoView(id={node_id}): scroll reset to 0");
                true
            }
            // A composition can end without a final empty preedit (IME switched
            // off, window deactivated). The text-input key guard ignores editing
            // keys while a preedit is present, so a stale one must not survive.
            PlatformEvent::ImeDisabled(_) | PlatformEvent::FocusChanged { gained: false, .. } => {
                drop_stale_preedit(
                    &mut self.text_input,
                    self.text_input_rect,
                    self.dark,
                    &mut self.fonts,
                    self.last_scale_factor,
                    &mut self.ime_caret_window_rect,
                )
            }
            PlatformEvent::Resized { .. } => true,
            _ => false,
        }
    }

    fn ime_cursor_area(&self, _window: WindowId) -> Option<[f32; 4]> {
        if !self.text_input.focused {
            return None;
        }
        self.ime_caret_window_rect
    }

    fn on_gpu_recovered(&mut self, _window: WindowId) {
        self.atlas.clear();
    }

    /// Frame pipeline: build tree → theme → layout → hit-test → render scene.
    fn frame(&mut self, context: FrameContext) -> Scene {
        let width = context.logical_width;
        let height = context.logical_height;
        self.last_scale_factor = context.scale_factor;

        // ── Frame 0: Advance atlas LRU frame counter ──
        self.atlas.begin_frame();

        // ── Layer 1: Build widget tree ──
        let description = self.description();

        // ── Layer 1: Reconcile into the retained tree and bind stable IDs ──
        let reconciled = self.retained.reconcile(&description).is_ok();
        let binding = if reconciled {
            let binding = bind_retained(std::slice::from_ref(&description), self.retained.tree());
            // A partial binding would give layout and accessibility different
            // synthetic IDs, so keep both on sequential IDs for this frame.
            self.retained
                .accept_binding(binding.mismatches())
                .then_some(binding)
        } else {
            None
        };

        // ── Layer 1: Build Theme ──
        let theme = build_theme(self.dark);

        // ── Layer 2: Build layout context from theme ──
        let layout_context = build_layout_context(&theme, context.scale_factor);

        // ── Layer 2: Convert to layout tree with context ──
        let mut root = layout_root(&description, binding.as_ref(), &layout_context);

        // ── Layer 2: Apply sizes, gaps, scroll flags ──
        apply_gallery_styles(&mut root, width, height);

        // ── Layer 2: Compute layout snapshot ──
        let snapshot = self
            .layout
            .compute_with_text(
                &root,
                (width, height),
                &mut self.fonts,
                context.scale_factor,
            )
            .expect("finite Gallery viewport");

        // ── Layer 3: Accessibility ──
        match &binding {
            Some(binding) => {
                self.accessibility
                    .update_with_binding(&description, &snapshot, binding)
            }
            None => self.accessibility.update(&description, &snapshot),
        }

        // ── Layer 3: Extract structural IDs ──
        let ids = extract_gallery_ids(&root);

        // ── Layer 3: Collect hit regions ──
        let mut button_info = Vec::new();
        collect_hit_regions(&description, &root, &snapshot, false, &mut button_info);
        self.tree_viewport_rect = [0.0; 4];
        self.table_viewport_rect = [0.0; 4];
        self.vlist_viewport_rect = [0.0; 4];
        collect_data_widget_hits(
            &description,
            &root,
            &snapshot,
            self.table_sort_col,
            self.table_sort_asc,
            &mut button_info,
            &mut self.tree_viewport_rect,
            &mut self.table_viewport_rect,
            &mut self.vlist_viewport_rect,
        );
        // ── Layer 3: A press only survives while its page and hit list do ──
        let page = (self.selected_category, self.selected_page);
        if self.hit_page != Some(page) || !same_hit_list(&self.button_info, &button_info) {
            self.pressed = None;
            let _ = self.click_detector.cancel();
        }
        self.hit_page = Some(page);
        self.button_info = button_info;

        // ── Layer 3: Keyboard focus follows its target across rebuilds ──
        let (focused, focused_target) =
            resolve_focus(&self.button_info, self.focused_target, self.focused);
        self.focused = focused;
        self.focused_target = focused_target;
        // Synthetic regions (tree/table rows) have no accessibility node, so
        // clear the adapter focus instead of leaving it on the previous widget.
        // Only report a node the accessibility tree actually contains; on the
        // sequential fallback path tree/table rows have IDs that it lacks, and
        // AccessKit panics on a focus ID outside its node list.
        let tree_has = |node: NodeId| {
            self.accessibility.tree_ref().is_some_and(|tree| {
                let id = acme_accessibility::to_access_id(node);
                tree.nodes.iter().any(|(existing, _)| *existing == id)
            })
        };
        match focused_target
            .map(|target| target.node)
            .filter(|node| !is_synthetic(*node) && tree_has(*node))
        {
            Some(node) => self.accessibility.focus_widget(node),
            None => self.accessibility.clear_widget_focus(),
        }

        // ── Layer 3: Scroll metrics + HitTestLayer ──
        let (max_scroll, clamped_scroll, scroll_clip) =
            compute_scroll_state(&snapshot, ids.scroll_view, self.scroll);
        self.max_scroll = max_scroll;
        self.scroll = clamped_scroll;
        self.scroll_clip_rect = scroll_clip;
        self.sync_hit_layer();

        // ── Layer 3: Hover is the region under the pointer on this frame's list ──
        self.hovered = self
            .hit_layer
            .hit_test(Point::new(self.cursor.0, self.cursor.1))
            .map(|hit| hit.tag as usize);

        // ── Layer 4: Build scene ──
        let mut scene = Scene::with_clear(Color::rgba(
            theme.colors.background.red,
            theme.colors.background.green,
            theme.colors.background.blue,
            theme.colors.background.alpha,
        ));

        // ── Layer 4: Create render context (bundles all per-frame state) ──
        let toolbar_labels = compute_toolbar_labels(self.dark, self.density, self.show_focus_rings);
        let mut ctx = RenderCtx {
            scene: &mut scene,
            fonts: &mut self.fonts,
            atlas: &mut self.atlas,
            snapshot: &snapshot,
            ids: &ids,
            description: &description,
            root: &root,
            theme: &theme,
            scale: context.scale_factor,
            hovered: self.hovered,
            pressed: self.pressed,
            focused: self.focused,
            show_focus_rings: self.show_focus_rings,
            selected_category: self.selected_category,
            selected_page: self.selected_page,
            scroll: self.scroll,
            toolbar_labels: &toolbar_labels,
            text_input_rect: &mut self.text_input_rect,
            text_input: &mut self.text_input,
            ime_caret_window_rect: &mut self.ime_caret_window_rect,
            ime_text: &mut self.ime_text,
        };

        // ── Layer 4: Render sidebar ──
        render_sidebar(&mut ctx);

        // ── Layer 4: Render toolbar ──
        render_toolbar(&mut ctx);

        // ── Layer 4: Render page content ──
        render_page_content(&mut ctx);

        // ── Layer 4: Render text input overlay ──
        render_text_input_overlay(&mut ctx);

        // IME caret cache must be refreshed after text-input overlay updates
        // the text_input_rect and font system.
        self.ime_caret_window_rect = compute_ime_caret_rect(
            &self.text_input,
            self.text_input_rect,
            self.dark,
            &mut self.fonts,
            self.last_scale_factor,
        );

        scene
    }
}

#[cfg(test)]
mod container_actions_tests;

#[cfg(test)]
mod stage3_tests {
    use super::*;
    use crate::render::{render_content, tree_key_static};
    use acme_core::{DrawCommand, Painter, PointerOutcome, Rect};
    use acme_layout::Length;
    use acme_widgets::painter_bridge::theme_color;
    use acme_widgets::{canvas, label};

    #[test]
    fn painter_canvas_and_hit_layer_integrate_under_scroll_clip() {
        let mut fonts = FontSystem::new();
        let mut atlas = GlyphAtlas::default();
        let theme = build_theme(false);
        let ctx = build_layout_context(&theme, 1.0);
        let _ = tree_key_static("docs");

        let root_widget = column()
            .key("stage3_root")
            .width(400.0)
            .child(
                scroll_view("stage3_scroll")
                    .child(
                        column()
                            .gap(12.0)
                            .child(label("Canvas Demo"))
                            .child(
                                canvas::<GalleryMessage>()
                                    .key("interactive_canvas")
                                    .size(160.0, 40.0)
                                    .on_click(GalleryMessage::ToggleTheme)
                                    .paint(|painter, rect, t| {
                                        painter.fill_rect(rect, theme_color(t.colors.accent));
                                    }),
                            )
                            .child(
                                canvas::<GalleryMessage>()
                                    .key("disabled_canvas")
                                    .size(160.0, 40.0)
                                    .disabled(true)
                                    .on_click(GalleryMessage::ToggleFocusRings)
                                    .paint(|painter, rect, t| {
                                        painter.fill_rect(rect, theme_color(t.colors.muted));
                                    }),
                            )
                            .build(),
                    )
                    .build(),
            )
            .build();

        let mut layout = root_widget.to_layout_with_context(NodeId::new(1), &ctx);
        layout.children[0].style.width = Length::px(400.0);
        layout.children[0].style.height = Length::px(200.0);
        let snapshot = LayoutEngine::new()
            .compute_with_text(&layout, (600.0, 400.0), &mut fonts, 1.0)
            .unwrap();

        let mut hits = Vec::new();
        collect_hit_regions(&root_widget, &layout, &snapshot, false, &mut hits);
        assert_eq!(
            hits.len(),
            1,
            "only enabled interactive Canvas should emit a HitRegion"
        );
        assert_eq!(hits[0].message, GalleryMessage::ToggleTheme);
        assert!(hits[0].scrolled);

        let clip = [0.0, 20.0, 400.0, 200.0];
        let scroll_y = 10.0;
        let mut scene = Scene::new();
        let mut btn_idx = 0;
        {
            let mut painter = Painter::on(&mut scene);
            painter.with_clip(Rect::new(clip[0], clip[1], clip[2], clip[3]), |painter| {
                render_content(
                    painter,
                    &root_widget,
                    &layout,
                    &snapshot,
                    &theme,
                    1.0,
                    scroll_y,
                    clip,
                    &mut btn_idx,
                    None,
                    None,
                    0,
                    &mut fonts,
                    &mut atlas,
                    true,
                );
            });
            let _ = painter.finish();
        }
        assert_eq!(btn_idx, 1, "interactive Canvas advances focus slot index");

        let expected_y = hits[0].rect[1] - scroll_y;
        assert!(
            scene.commands().iter().any(|cmd| matches!(
                cmd,
                DrawCommand::Quad(q)
                    if (q.rect.origin.x.get() - hits[0].rect[0]).abs() < 0.01
                        && (q.rect.origin.y.get() - expected_y).abs() < 0.01
                        && (q.rect.size.width.get() - 160.0).abs() < 0.01
            )),
            "Canvas fill_rect must paint into Scene via Painter::on inside clip"
        );

        let hit_layer = build_hit_layer(&hits, scroll_y, clip);
        let mut detector = ClickDetector::new();
        let pt_inside = Point::new(hits[0].rect[0] + 20.0, expected_y + 15.0);
        let _ = detector.on_pointer_move(&hit_layer, pt_inside);
        let _ = detector.on_pointer_button(&hit_layer, 0, true, pt_inside, 0.25);
        let outcomes = detector.on_pointer_button(&hit_layer, 0, false, pt_inside, 0.50);
        assert!(
            outcomes.iter().any(|o| matches!(
                o,
                PointerOutcome::Clicked { id, .. } if *id == hits[0].node
            )),
            "ClickDetector must route click onto interactive Canvas via HitTestLayer"
        );

        assert_eq!(
            hit_layer.hit_test(Point::new(hits[0].rect[0] + 20.0, 5.0)),
            None,
            "points above scroll viewport clip must not hit"
        );
        assert_eq!(
            hit_layer.hit_test(Point::new(hits[0].rect[0] + 20.0, 260.0)),
            None,
            "points below scroll viewport clip must not hit"
        );
    }
}
