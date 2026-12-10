//! Window input and painting for the interactive Overlay page previews.
use super::*;
use acme_widgets::hit_bridge::{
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
    src: &acme_layout::LayoutSnapshot,
    dst: &mut acme_layout::LayoutSnapshot,
    scroll: f32,
) {
    if let Some(&r) = src.get(layout.id) {
        dst.insert(
            layout.id,
            acme_layout::LayoutRect {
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
        snapshot: &acme_layout::LayoutSnapshot,
        context: &WidgetLayoutContext,
        scroll_id: NodeId,
        frame: &FrameContext,
        theme: &Theme,
        painter: &mut Painter<'_>,
    ) {
        self.preview_hits = None;
        let modal = self.modal_visible && self.modal_dismissible;
        if self.selected_category != 4 || (!self.context_menu_open && !modal) {
            return;
        }
        let viewport = Rect::new(0., 0., frame.logical_width, frame.logical_height);
        if modal
            && let Some((panel, panel_layout)) =
                find_preview_node(widget, layout, "gallery_modal_backdrop")
        {
            // Floating modal paint and hit testing share window-space geometry.
            let mut screen = acme_layout::LayoutSnapshot::default();
            copy_rects(panel_layout, snapshot, &mut screen, self.scroll);
            self.preview_hits = Some(build_hit_layer_with_context(
                panel,
                panel_layout,
                context,
                &screen,
                viewport,
            ));
            acme_widgets::painter_bridge::paint_widget_tree_with_viewport(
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
        } else if let Some((panel, panel_layout)) =
            find_preview_node(widget, layout, "gallery_context_menu")
        {
            if let Some((WidgetNode::Popover(sub), anchor)) =
                find_preview_node(panel, panel_layout, "gallery_context_menu_more_submenu")
                && let Some((child_layout, child_snapshot)) =
                    sub.overlay_layout(anchor, snapshot, context)
            {
                let child = &sub.children[1];
                let mut index = self.button_info.len();
                collect_hit_regions_with_nodes(
                    child,
                    &child_layout,
                    &child_snapshot,
                    true,
                    &mut self.button_info,
                    Some(&mut self.hit_nodes),
                );
                let clip = self.viewport_clip;
                painter.with_clip(Rect::new(clip[0], clip[1], clip[2], clip[3]), |painter| {
                    render_content_painter(
                        painter,
                        child,
                        &child_layout,
                        &child_snapshot,
                        theme,
                        frame.scale_factor,
                        self.scroll,
                        clip,
                        &mut index,
                        self.hovered,
                        self.pressed,
                        &mut self.fonts,
                        &mut self.atlas,
                    );
                });
            }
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

    pub(super) fn overlay_preview_event(&mut self, event: &PlatformEvent) -> Option<bool> {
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
                    self.reset_hover_press();
                    self.context_submenu_open = false;
                    self.context_menu_position = offset;
                    self.context_menu_open = true;
                }
                Some(true)
            }
            PlatformEvent::Key {
                key: acme_platform::PlatformKey::Escape,
                pressed: true,
                ..
            } if self.context_menu_open => {
                Some(self.dispatch_message(GalleryMessage::ContextMenuDismiss))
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
