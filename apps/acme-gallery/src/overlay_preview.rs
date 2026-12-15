//! Window input and painting for the interactive Overlay page previews.
use super::*;
use acmeui_widgets::hit_bridge::{
    build_hit_layer_with_context, build_hit_layer_with_context_and_scroll,
};

pub(super) fn find_preview_node<'a>(
    w: &'a WidgetNode<GalleryMessage>,
    l: &'a LayoutNode,
    key: &str,
) -> Option<(&'a WidgetNode<GalleryMessage>, &'a LayoutNode)> {
    if w.key().is_some_and(|k| k.as_str() == key) {
        return Some((w, l));
    }
    w.children()
        .iter()
        .zip(&l.children)
        .find_map(|(w, l)| find_preview_node(w, l, key))
}

fn copy_rects(
    layout: &LayoutNode,
    src: &acmeui_layout::LayoutSnapshot,
    dst: &mut acmeui_layout::LayoutSnapshot,
    scroll: f32,
) {
    if let Some(&r) = src.get(layout.id) {
        dst.insert(
            layout.id,
            acmeui_layout::LayoutRect {
                y: r.y - scroll,
                ..r
            },
        );
    }
    for c in &layout.children {
        copy_rects(c, src, dst, scroll);
    }
}

impl Gallery {
    // The Gallery paints an entire scrolling page with its own renderer. Use
    // the real preview subtree and its scroll viewport to route popup input
    // with the same layout, clipping, IDs and theme metrics as the frame.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn sync_overlay_preview(
        &mut self,
        widget: &WidgetNode<GalleryMessage>,
        layout: &LayoutNode,
        snapshot: &acmeui_layout::LayoutSnapshot,
        context: &WidgetLayoutContext,
        scroll_id: NodeId,
        frame: &FrameContext,
        theme: &Theme,
        painter: &mut Painter<'_>,
        binding: Option<&acmeui_widgets::retained_binding::RetainedBinding<'_>>,
    ) {
        self.preview_hits = None;
        self.accessibility.panel_bounds.clear();
        let modal = self.modal_visible && self.modal_dismissible;
        if self.selected_category != 4 || (!self.context_menu_open && !self.dropdown_open && !modal)
        {
            return;
        }
        let viewport = Rect::new(0., 0., frame.logical_width, frame.logical_height);
        if modal
            && let Some((panel, panel_layout)) =
                find_preview_node(widget, layout, "gallery_modal_backdrop")
        {
            // Floating modal paint and hit testing share window-space geometry.
            let mut screen = acmeui_layout::LayoutSnapshot::default();
            copy_rects(panel_layout, snapshot, &mut screen, self.scroll);
            self.preview_hits = Some(build_hit_layer_with_context(
                panel,
                panel_layout,
                context,
                &screen,
                viewport,
            ));
            acmeui_widgets::painter_bridge::paint_widget_tree_with_viewport(
                panel,
                panel_layout,
                &screen,
                theme,
                viewport,
                painter,
            );
            let close = self
                .button_info
                .iter()
                .position(|r| r.message == GalleryMessage::ModalClose);
            let mut index = close.unwrap_or(0);
            render_content_painter(
                painter,
                panel,
                panel_layout,
                &screen,
                theme,
                frame.scale_factor,
                0.,
                [0., 0., frame.logical_width, frame.logical_height],
                &mut index,
                self.hovered,
                self.pressed,
                &mut self.fonts,
                &mut self.atlas,
            );
        } else if let Some((panel, panel_layout)) = find_preview_node(
            widget,
            layout,
            if self.dropdown_open {
                "overlay_dropdown"
            } else {
                "gallery_context_menu"
            },
        ) {
            self.paint_menu_popups(
                panel,
                panel_layout,
                snapshot,
                context,
                frame.scale_factor,
                theme,
                painter,
                binding,
            );
            let scroll = scroll_view("preview_scroll").child(panel.clone()).build();
            let root = LayoutNode::container(
                scroll_id,
                LayoutStyle::default(),
                vec![panel_layout.clone()],
            );
            self.preview_hits = Some(build_hit_layer_with_context_and_scroll(
                &scroll,
                &root,
                context,
                snapshot,
                viewport,
                &[(scroll_id, (0., self.scroll))].into(),
            ));
        }
    }

    // Popovers lower only their anchor into the page. Paint detached panels in
    // stacking order and append their hit slots using the same resolved layout.
    #[allow(clippy::too_many_arguments)]
    fn paint_menu_popups(
        &mut self,
        widget: &WidgetNode<GalleryMessage>,
        layout: &LayoutNode,
        snapshot: &acmeui_layout::LayoutSnapshot,
        context: &WidgetLayoutContext,
        scale: f32,
        theme: &Theme,
        painter: &mut Painter<'_>,
        binding: Option<&acmeui_widgets::retained_binding::RetainedBinding<'_>>,
    ) {
        if let WidgetNode::Popover(popup) = widget {
            if let Some((child_layout, child_snapshot)) =
                popup.overlay_layout(layout, snapshot, context)
            {
                let child = &popup.children[1];
                let mut index = self.button_info.len();
                collect_hit_regions_with_nodes(
                    child,
                    &child_layout,
                    &child_snapshot,
                    true,
                    &mut self.button_info,
                    Some(&mut self.hit_nodes),
                );
                if let Some(binding) = binding {
                    // Give the panel's controls the IDs the exported tree uses.
                    let mut ids = Vec::new();
                    accessibility::panel_ids(child, &child_layout, binding, &mut ids);
                    for hit in &mut self.hit_nodes[index..] {
                        if let Some((_, retained)) = ids.iter().find(|(layout, _)| layout == hit) {
                            *hit = *retained;
                        }
                    }
                    self.accessibility
                        .panel_bounds
                        .extend(ids.iter().filter_map(|(layout, retained)| {
                            Some((*retained, *child_snapshot.get(*layout)?))
                        }));
                }
                let clip = self.viewport_clip;
                painter.with_clip(Rect::new(clip[0], clip[1], clip[2], clip[3]), |painter| {
                    render_content_painter(
                        painter,
                        child,
                        &child_layout,
                        &child_snapshot,
                        theme,
                        scale,
                        self.scroll,
                        clip,
                        &mut index,
                        self.hovered,
                        self.pressed,
                        &mut self.fonts,
                        &mut self.atlas,
                    );
                });
                self.paint_menu_popups(
                    child,
                    &child_layout,
                    &child_snapshot,
                    context,
                    scale,
                    theme,
                    painter,
                    binding,
                );
            }
        } else {
            for (child, child_layout) in widget.children().iter().zip(&layout.children) {
                self.paint_menu_popups(
                    child,
                    child_layout,
                    snapshot,
                    context,
                    scale,
                    theme,
                    painter,
                    binding,
                );
            }
        }
    }

    pub(super) fn overlay_preview_event(&mut self, event: &PlatformEvent) -> Option<bool> {
        if let Some(changed) = self.menu_key_event(event) {
            return Some(changed);
        }
        // A dropdown owns its popup and anchor. Let a click elsewhere dismiss it
        // and continue to the normal Gallery control under the pointer.
        if self.dropdown_open
            && let PlatformEvent::PointerButton {
                pressed: true,
                button: 0,
                x,
                y,
                ..
            } = *event
            && self
                .preview_hits
                .as_ref()
                .is_some_and(|hits| hits.hit_test(Point::new(x, y)).is_none())
        {
            self.close_menus();
            return None;
        }
        match *event {
            PlatformEvent::PointerButton {
                button: 1,
                pressed,
                x,
                y,
                ..
            } if !(self.modal_visible && self.modal_dismissible) => {
                let [cx, cy, cw, ch] = self.viewport_clip;
                let [ax, ay, aw, ah] = self
                    .button_info
                    .iter()
                    .find(|r| r.message == GalleryMessage::ContextMenuShow)?
                    .rect;
                let offset = (x - ax, y + self.scroll - ay);
                if x < cx
                    || x >= cx + cw
                    || y < cy
                    || y >= cy + ch
                    || offset.0 < 0.
                    || offset.0 >= aw
                    || offset.1 < 0.
                    || offset.1 >= ah
                {
                    return Some(false);
                }
                if pressed {
                    self.close_menus();
                    self.context_menu_position = offset;
                    self.context_menu_open = true;
                }
                Some(true)
            }
            PlatformEvent::PointerMoved { x, y, .. } if self.preview_hits.is_some() => {
                self.cursor = (x, y);
                let hits = self.preview_hits.as_ref()?;
                let outcome = hits.handle_pointer_move(&mut self.click_detector, Point::new(x, y));
                let next = outcome
                    .hovered
                    .and_then(|id| hits.message_for(id))
                    .and_then(|msg| self.button_info.iter().position(|h| h.message == *msg));
                let changed = next != self.hovered;
                self.hovered = next;
                Some(changed)
            }
            PlatformEvent::PointerButton {
                button: 0,
                pressed,
                x,
                y,
                ..
            } if self.preview_hits.is_some() => {
                let hits = self.preview_hits.as_ref()?;
                self.event_seq = self.event_seq.saturating_add(1);
                let outcome = hits.handle_pointer_button(
                    &mut self.click_detector,
                    0,
                    pressed,
                    Point::new(x, y),
                    self.event_seq as f64 * 0.25,
                );
                self.pressed = outcome
                    .pressed
                    .and_then(|id| hits.message_for(id))
                    .and_then(|msg| self.button_info.iter().position(|h| h.message == *msg));
                for msg in outcome.messages {
                    self.dispatch_message(msg);
                }
                Some(true)
            }
            PlatformEvent::PointerButton { .. } if self.preview_hits.is_some() => Some(false),
            _ => None,
        }
    }
}
