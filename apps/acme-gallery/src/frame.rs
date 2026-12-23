//! Private frame-building phases for the Gallery showcase.
//!
//! `Application::frame` in `main.rs` only orchestrates these named steps; the
//! order of side effects (layout, hit regions, painting, hit layer) is part of
//! the behaviour and must stay as listed there.
//!
//! ROADMAP 235: after only hover and page-scroll changes, a frame reuses the
//! last [`FrameLayout`] (see [`FrameReuse`]) and runs the later phases on it.

use super::*;

/// Layout products shared by every phase of one frame.
pub(super) struct FrameLayout {
    description: WidgetNode<GalleryMessage>,
    root: LayoutNode,
    snapshot: acmeui_layout::LayoutSnapshot,
    ids: GalleryNodeIds,
    layout_context: WidgetLayoutContext,
    /// Whether `root` uses retained IDs (see [`retained_layout_root_bound`]).
    retained_ids: bool,
}

/// What a frame's layout was built from, besides the gallery state that only
/// an event or a tick changes.
#[derive(PartialEq)]
pub(super) struct FrameInputs {
    window: WindowId,
    size: [f32; 2],
    scale: f32,
    category: usize,
    dark: bool,
    theme_pack: String,
}

/// What happened since the last frame.
#[derive(Clone, Copy, Default, PartialEq)]
enum Pending {
    /// No event: a host may have changed anything.
    #[default]
    Unknown,
    /// Only plain hover and page-scroll changes.
    PaintOnly,
    /// Something that can change the widget tree or its layout.
    Layout,
}

/// Hover and page scroll change neither the widget tree nor its layout, so a
/// frame after only those reuses the last one's. Reuse is opt-in: without
/// such an event, or with anything else, the frame rebuilds.
#[derive(Default)]
pub(super) struct FrameReuse {
    pending: Pending,
    /// Set by the plain hover (`true` when it changed) and page-scroll
    /// branches while one event is routed.
    pub(super) plain: Option<bool>,
    last: Option<(FrameInputs, FrameLayout)>,
    /// Test oracle: always rebuild.
    #[cfg(test)]
    pub(super) disabled: bool,
    /// Frames that reused a layout.
    #[cfg(test)]
    pub(super) reused: u32,
}

impl FrameReuse {
    /// Something other than a plain hover or page scroll happened.
    pub(super) fn invalidate(&mut self) {
        self.pending = Pending::Layout;
    }

    /// Record a routed event. `other` says it also did something besides what
    /// its plain branch did.
    pub(super) fn record(&mut self, other: bool) {
        match self.plain.take() {
            // A move that changes nothing says nothing either way.
            Some(false) if !other => {}
            Some(true) if !other => {
                if self.pending != Pending::Layout {
                    self.pending = Pending::PaintOnly;
                }
            }
            _ => self.invalidate(),
        }
    }

    /// The last frame's layout, when only hover and scroll changed since it
    /// was built from the same inputs.
    pub(super) fn take(&mut self, inputs: &FrameInputs) -> Option<FrameLayout> {
        let pending = std::mem::take(&mut self.pending);
        let (built_from, layout) = self.last.take()?;
        let reuse = pending == Pending::PaintOnly && built_from == *inputs;
        #[cfg(test)]
        let reuse = reuse && !self.disabled;
        #[cfg(test)]
        {
            self.reused += u32::from(reuse);
        }
        reuse.then_some(layout)
    }

    /// Keep this frame's layout for the next one.
    pub(super) fn keep(&mut self, inputs: FrameInputs, layout: FrameLayout) {
        self.last = Some((inputs, layout));
    }
}

impl Gallery {
    pub(super) fn update_frame_tour_spotlight(&mut self, layout: &FrameLayout) {
        self.update_tour_spotlight(&layout.description, &layout.root, &layout.snapshot);
    }

    pub(super) fn update_frame_notification_rect(&mut self, layout: &FrameLayout) {
        self.update_notification_rect(&layout.description, &layout.root, &layout.snapshot);
    }

    pub(super) fn frame_inputs(&self, context: &FrameContext) -> FrameInputs {
        FrameInputs {
            window: context.window,
            size: [context.logical_width, context.logical_height],
            scale: context.scale_factor,
            category: self.selected_category,
            dark: self.dark,
            theme_pack: self.theme_pack.clone(),
        }
    }

    /// Spinners animate only while in view, so this follows the scroll.
    pub(super) fn update_spinner_visibility(&mut self, layout: &FrameLayout, height: f32) {
        self.spinner.visible = self.selected_category == 7
            && spinner_motion::visible(
                &layout.description,
                &layout.root,
                &layout.snapshot,
                self.scroll,
                height,
            );
    }

    /// Build the widget description, reconcile retained IDs and compute layout.
    pub(super) fn build_frame_layout(
        &mut self,
        context: &FrameContext,
        theme: &Theme,
    ) -> FrameLayout {
        let width = context.logical_width;
        let height = context.logical_height;

        // 1. Build widget tree
        let description = self.description();

        // 3. Layout context
        let layout_context = WidgetLayoutContext {
            body_font_size: theme.typography.body,
            body_line_height: theme.typography.body * theme.typography.line_height,
            label_font_size: theme.typography.label,
            control_height: 36.0,
            scale_factor: context.scale_factor,
        };

        // 4. Reconcile and use stable IDs for layout, rendering and hit regions.
        let (mut root, retained_ids) =
            retained_layout_root_bound(&description, &mut self.retained, &layout_context);

        // 5. Apply sizes
        apply_gallery_styles(&mut root, width, height);

        // 6. Compute layout
        let snapshot = self
            .layout
            .compute_with_text(
                &root,
                (width, height),
                &mut self.fonts,
                context.scale_factor,
            )
            .expect("finite gallery viewport");

        #[cfg(test)]
        {
            self.last_frame_layout = Some((root.clone(), snapshot.clone()));
        }

        // 7. Extract IDs
        let ids = extract_gallery_ids(&root);

        let layout = FrameLayout {
            description,
            root,
            snapshot,
            ids,
            layout_context,
            retained_ids,
        };
        self.update_spinner_visibility(&layout, height);
        layout
    }

    /// Export this frame's accessibility tree with the layout's IDs. Skipped
    /// until assistive technology has asked for a tree.
    pub(super) fn update_frame_accessibility(&mut self, layout: &FrameLayout) {
        if !self.accessibility.wanted {
            return;
        }
        let FrameLayout {
            description,
            root,
            snapshot,
            ids,
            retained_ids,
            ..
        } = layout;
        self.accessibility.scroll_view = Some(ids.scroll_view);
        self.accessibility.page_bounds.clear();
        accessibility::collect_page_bounds(
            root,
            snapshot,
            ids.scroll_view,
            false,
            &mut self.accessibility.page_bounds,
        );
        let adapter = &mut self.accessibility.adapter;
        if *retained_ids {
            // The retained tree is unchanged since this frame's reconcile.
            let binding = bind_retained(std::slice::from_ref(description), &self.retained.tree);
            adapter.update_with_binding(description, snapshot, &binding);
        } else {
            adapter.update(description, snapshot);
        }
        self.accessibility.sync_focus();
    }

    /// Refresh the button/hit-node tables used by pointer routing.
    pub(super) fn collect_frame_hit_regions(&mut self, layout: &FrameLayout) {
        let FrameLayout {
            description,
            root,
            snapshot,
            ..
        } = layout;
        // 8. Collect hit regions
        let mut button_info = Vec::new();
        let mut hit_nodes = Vec::new();
        collect_hit_regions_with_nodes(
            description,
            root,
            snapshot,
            false,
            &mut button_info,
            Some(&mut hit_nodes),
        );
        self.button_info = button_info;
        self.hit_nodes = hit_nodes;
    }

    /// Clamp scroll to the new content height and sync swipe bounds.
    pub(super) fn update_frame_scroll(&mut self, layout: &FrameLayout) {
        let FrameLayout {
            description,
            root,
            snapshot,
            ids,
            ..
        } = layout;
        // 9. Scroll metrics
        self.max_scroll = snapshot
            .scroll_metrics(ids.scroll_view)
            .map(|m| (m.content_height - m.viewport_height).max(0.0))
            .unwrap_or(0.0);
        self.scroll = self.scroll.clamp(0.0, self.max_scroll);

        self.sync_swipe_bounds(
            description,
            root,
            snapshot,
            snapshot
                .get(ids.scroll_view)
                .map(|r| [r.x, r.y, r.width, r.height]),
        );
    }

    pub(super) fn paint_sidebar(
        &mut self,
        painter: &mut Painter<'_>,
        layout: &FrameLayout,
        theme: &Theme,
        scale_factor: f32,
    ) {
        let FrameLayout { snapshot, ids, .. } = layout;
        let colors = theme.colors;

        // 11. Sidebar background
        if let Some(r) = snapshot.get(ids.sidebar) {
            painter.rect(
                Rect::new(r.x, r.y, r.width, r.height),
                RectStyle::solid(theme_color(colors.surface))
                    .border(1.0, theme_color(colors.border)),
            );
        }

        // 12. Sidebar title — centered
        if let Some(r) = snapshot.get(ids.sidebar_label) {
            let measured = self.fonts.measure(
                "AcmeUI",
                &TextStyle {
                    font_size: 18.0,
                    line_height: 18.0 * theme.typography.line_height,
                    ..TextStyle::default()
                },
                TextConstraints::default(),
            );
            let ox = r.x + (r.width - measured.width).max(0.0) / 2.0;
            let oy = r.y + (r.height - measured.height) / 2.0 + measured.baseline;
            painter.text_primitive(build_text_primitive(
                &mut self.fonts,
                &mut self.atlas,
                "AcmeUI",
                ([ox, oy], 18.0),
                colors.foreground,
                scale_factor,
                theme.typography.line_height,
            ));
        }

        // 13. Sidebar buttons — text centered both horizontally and vertically
        for (i, &btn_id) in ids.sidebar_buttons.iter().enumerate() {
            let Some(r) = snapshot.get(btn_id) else {
                continue;
            };
            let is_selected = i == self.selected_category;
            let st = ButtonState {
                hovered: self.hovered == Some(i),
                pressed: self.pressed == Some(i),
                focused: false,
            };
            let (bg, fg) = if is_selected {
                theme.selected_item_colors()
            } else if st.hovered {
                (colors.ghost_hover, colors.foreground)
            } else {
                (colors.surface, colors.foreground)
            };
            painter.rect(
                Rect::new(r.x, r.y, r.width, r.height),
                RectStyle::solid(theme_color(bg))
                    .radius(theme.radii.md)
                    .border(1.0, theme_color(colors.border)),
            );
            let label = CATEGORIES[i].name;
            let measured = self.fonts.measure(
                label,
                &TextStyle {
                    font_size: theme.typography.label,
                    line_height: theme.typography.label * theme.typography.line_height,
                    ..TextStyle::default()
                },
                TextConstraints::default(),
            );
            // Left-aligned just after the marker gutter; the label x is the
            // same whether or not the category is selected.
            let ox = r.x + CATEGORY_LABEL_INSET;
            // Vertical centering: place the layout's top at
            //   r.y + (r.height - measured.height) / 2
            // then add baseline so origin_y (the baseline position)
            // correctly positions all glyphs.
            let oy = r.y + (r.height - measured.height) / 2.0 + measured.baseline;
            if is_selected {
                // Marker lives in a fixed left gutter so the label origin is
                // identical whether or not the category is selected.
                painter.text_primitive(build_text_primitive(
                    &mut self.fonts,
                    &mut self.atlas,
                    CATEGORY_MARKER,
                    ([r.x + CATEGORY_MARKER_GUTTER, oy], theme.typography.label),
                    fg,
                    scale_factor,
                    theme.typography.line_height,
                ));
            }
            painter.text_primitive(build_text_primitive(
                &mut self.fonts,
                &mut self.atlas,
                label,
                ([ox, oy], theme.typography.label),
                fg,
                scale_factor,
                theme.typography.line_height,
            ));
        }
    }

    pub(super) fn paint_toolbar(
        &mut self,
        painter: &mut Painter<'_>,
        layout: &FrameLayout,
        theme: &Theme,
        scale_factor: f32,
    ) {
        let FrameLayout { snapshot, ids, .. } = layout;
        let colors = theme.colors;

        // 14. Toolbar background
        if let Some(r) = snapshot.get(ids.toolbar) {
            painter.rect(
                Rect::new(r.x, r.y, r.width, r.height),
                RectStyle::solid(theme_color(colors.surface))
                    .border(1.0, theme_color(colors.border)),
            );
        }

        // 15. Toolbar buttons
        let tb_labels = self.toolbar_labels();
        for (ti, (&btn_id, label_text)) in
            ids.toolbar_buttons.iter().zip(tb_labels.iter()).enumerate()
        {
            let btn_idx = ids.sidebar_buttons.len() + ti;
            let Some(r) = snapshot.get(btn_id) else {
                continue;
            };
            let st = ButtonState {
                hovered: self.hovered == Some(btn_idx),
                pressed: self.pressed == Some(btn_idx),
                focused: false,
            };
            let btn = button::<GalleryMessage>("", "");
            let resolved = btn.resolve_style(theme, st);
            painter.rect(
                Rect::new(r.x, r.y, r.width, r.height),
                RectStyle::solid(theme_color(resolved.background))
                    .radius(theme.radii.md)
                    .border(
                        1.0,
                        theme_color(if st.hovered {
                            colors.accent
                        } else {
                            colors.border
                        }),
                    ),
            );
            let measured_tb = self.fonts.measure(
                label_text,
                &TextStyle {
                    font_size: 13.0,
                    line_height: 13.0 * theme.typography.line_height,
                    ..TextStyle::default()
                },
                TextConstraints::default(),
            );
            let tb_ox = btn.label_x(r.x, r.width, measured_tb.width);
            let tb_oy = r.y + (r.height - measured_tb.height) / 2.0 + measured_tb.baseline;
            painter.text_primitive(build_text_primitive(
                &mut self.fonts,
                &mut self.atlas,
                label_text,
                ([tb_ox, tb_oy], 13.0),
                resolved.foreground,
                scale_factor,
                theme.typography.line_height,
            ));
        }
    }

    /// Paint the scrolled page body clipped to the scroll view.
    pub(super) fn paint_page_content(
        &mut self,
        painter: &mut Painter<'_>,
        layout: &FrameLayout,
        theme: &Theme,
        scale_factor: f32,
    ) {
        let FrameLayout {
            description,
            root,
            snapshot,
            ids,
            ..
        } = layout;

        if let Some(sv_rect) = snapshot.get(ids.scroll_view) {
            let clip = [sv_rect.x, sv_rect.y, sv_rect.width, sv_rect.height];
            self.viewport_clip = clip;
            let mut btn_idx = ids.sidebar_buttons.len() + ids.toolbar_buttons.len();
            if let Some((page_widget, page_layout)) = gallery_page_nodes(description, root) {
                let clip_rect = Rect::new(clip[0], clip[1], clip[2], clip[3]);
                let mut clip_guard = SceneClipGuard::push(painter, clip_rect);
                render_content_painter(
                    clip_guard.painter(),
                    page_widget,
                    page_layout,
                    snapshot,
                    theme,
                    scale_factor,
                    self.scroll,
                    clip,
                    &mut btn_idx,
                    self.hovered,
                    self.pressed,
                    &mut self.fonts,
                    &mut self.atlas,
                );
            }
        }
    }

    /// Sync and paint the overlay preview host into the main painter.
    pub(super) fn paint_overlay_preview(
        &mut self,
        painter: &mut Painter<'_>,
        layout: &FrameLayout,
        context: &FrameContext,
        theme: &Theme,
    ) {
        let FrameLayout {
            description,
            root,
            snapshot,
            ids,
            layout_context,
            retained_ids,
            ..
        } = layout;
        // Popover panels map their layout IDs to retained ones for the tree.
        let binding = (self.accessibility.wanted && *retained_ids)
            .then(|| bind_retained(std::slice::from_ref(description), &self.retained.tree));
        self.sync_overlay_preview(
            description,
            root,
            snapshot,
            layout_context,
            ids.scroll_view,
            context,
            theme,
            painter,
            binding.as_ref(),
        );
    }

    /// Paint search and snackbar layers on top of the finished scene.
    pub(super) fn paint_scene_overlays(
        &mut self,
        scene: &mut acmeui_core::Scene,
        layout: &FrameLayout,
        context: &FrameContext,
        theme: &Theme,
    ) {
        let FrameLayout {
            description,
            root,
            snapshot,
            ..
        } = layout;
        for host in [&mut self.search, &mut self.name_field, &mut self.url_field] {
            host.paint(
                scene,
                description,
                root,
                snapshot,
                theme,
                context.scale_factor,
                self.scroll,
                &mut self.fonts,
                &mut self.atlas,
            );
        }
        self.paint_snackbar(scene, context, theme);
        // The snackbar subtree changed with this paint; focus may have left it.
        self.accessibility.sync_focus();
    }
}
