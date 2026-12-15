//! Phases of `Application::frame` for the Gallery.
//!
//! `frame` in `main.rs` only calls these in order. The order is part of the
//! behaviour: layout and accessibility, hit regions, focus, scroll and hover,
//! painting, then the IME caret.

use super::*;
use crate::render::GalleryNodeIds;
use acmeui_layout::LayoutSnapshot;
use acmeui_theme::Theme;

/// Layout products shared by every phase of one frame.
pub(crate) struct FrameLayout {
    pub(crate) description: WidgetNode<GalleryMessage>,
    pub(crate) root: LayoutNode,
    pub(crate) snapshot: LayoutSnapshot,
    pub(crate) ids: GalleryNodeIds,
    pub(crate) theme: Theme,
}

impl Gallery {
    /// Build the widget tree, bind retained IDs, compute layout and update
    /// the accessibility tree. The retained binding never leaves this phase.
    pub(crate) fn build_frame_layout(&mut self, context: &FrameContext) -> FrameLayout {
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

        FrameLayout {
            description,
            root,
            snapshot,
            ids,
            theme,
        }
    }

    /// Rebuild the hit list; a press only survives while its page and hit list do.
    pub(crate) fn collect_frame_hits(&mut self, frame: &FrameLayout) {
        let FrameLayout {
            description,
            root,
            snapshot,
            ..
        } = frame;
        // ── Layer 3: Collect hit regions ──
        let mut button_info = Vec::new();
        collect_hit_regions(description, root, snapshot, false, &mut button_info);
        self.tree_viewport_rect = [0.0; 4];
        self.table_viewport_rect = [0.0; 4];
        self.vlist_viewport_rect = [0.0; 4];
        collect_data_widget_hits(
            description,
            root,
            snapshot,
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
    }

    /// Keep keyboard focus on its target and mirror it to accessibility.
    pub(crate) fn sync_frame_focus(&mut self) {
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
                let id = acmeui_accessibility::to_access_id(node);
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
    }

    /// Clamp scroll, refresh the hit layer and resolve hover for this frame.
    pub(crate) fn update_frame_scroll(&mut self, frame: &FrameLayout) {
        // ── Layer 3: Scroll metrics + HitTestLayer ──
        let (max_scroll, clamped_scroll, scroll_clip) =
            compute_scroll_state(&frame.snapshot, frame.ids.scroll_view, self.scroll);
        self.max_scroll = max_scroll;
        self.scroll = clamped_scroll;
        self.scroll_clip_rect = scroll_clip;
        self.sync_hit_layer();

        // ── Layer 3: Hover is the region under the pointer on this frame's list ──
        self.hovered = self
            .hit_layer
            .hit_test(Point::new(self.cursor.0, self.cursor.1))
            .map(|hit| hit.tag as usize);
    }

    /// Paint sidebar, toolbar, page content and the text-input overlay.
    pub(crate) fn paint_frame(&mut self, frame: &FrameLayout, scale_factor: f32) -> Scene {
        let FrameLayout {
            description,
            root,
            snapshot,
            ids,
            theme,
        } = frame;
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
            snapshot,
            ids,
            description,
            root,
            theme,
            scale: scale_factor,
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

        scene
    }

    /// Refresh the IME caret cache after the text-input overlay has moved.
    pub(crate) fn refresh_ime_caret(&mut self) {
        // IME caret cache must be refreshed after text-input overlay updates
        // the text_input_rect and font system.
        self.ime_caret_window_rect = compute_ime_caret_rect(
            &self.text_input,
            self.text_input_rect,
            self.dark,
            &mut self.fonts,
            self.last_scale_factor,
        );
    }
}
