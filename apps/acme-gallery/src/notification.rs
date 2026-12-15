//! Host-controlled desktop notification preview.
use super::*;
use acmeui_ui::overlay::{NotificationBuilder, notification};
use std::time::{Duration, Instant};

/// The desktop notification preview. The component is stateless: the Gallery
/// reads its `duration_secs` and owns the deadline.
fn desktop_notification() -> NotificationBuilder<GalleryMessage> {
    notification("Saved · 已儲存")
        .key("gallery_notification")
        .description("Undo the last change or close this notification.")
        .action("Undo", GalleryMessage::NotificationAction)
        .on_close(GalleryMessage::NotificationClose)
}

/// When a notification shown at `now` should dismiss itself, if it does.
pub(super) fn desktop_notification_deadline(now: Instant) -> Option<Instant> {
    desktop_notification()
        .duration_secs
        .map(|secs| now + Duration::from_secs(u64::from(secs)))
}

impl Gallery {
    /// Record where the shown desktop notification is painted.
    pub(super) fn update_notification_rect(
        &mut self,
        description: &WidgetNode<GalleryMessage>,
        root: &LayoutNode,
        snapshot: &acmeui_layout::LayoutSnapshot,
    ) {
        self.notification_rect = (self.selected_category == 4 && self.notification_visible)
            .then(|| {
                let (_, node) =
                    overlay_preview::find_preview_node(description, root, "gallery_notification")?;
                let r = snapshot.get(node.id)?;
                Some([r.x, r.y, r.width, r.height])
            })
            .flatten();
    }

    /// Record whether the pointer (window coordinates, `None` once it leaves
    /// the window) is over the notification, then pause or resume the
    /// countdown (see [`Gallery::notification_hold`]).
    pub(super) fn notification_hover(&mut self, pointer: Option<(f32, f32)>, now: Instant) -> bool {
        let [cx, cy, cw, ch] = self.viewport_clip;
        let over = pointer
            .zip(self.notification_rect)
            .is_some_and(|((x, y), [rx, ry, rw, rh])| {
                let page_y = y + self.scroll;
                (cx..cx + cw).contains(&x)
                    && (cy..cy + ch).contains(&y)
                    && (rx..rx + rw).contains(&x)
                    && (ry..ry + rh).contains(&page_y)
            });
        self.notification_pointer_over = over;
        self.notification_hold(now)
    }

    /// Whether assistive-technology focus is on a node inside the shown
    /// notification, such as its Undo or Close button.
    fn notification_has_focus(&self) -> bool {
        let Some([rx, ry, rw, rh]) = self.notification_rect else {
            return false;
        };
        self.accessibility
            .focus
            .and_then(|node| self.node_rect(node))
            .is_some_and(|([x, y, w, h], scrolled)| {
                let (cx, cy) = (x + w / 2.0, y + h / 2.0);
                scrolled && (rx..rx + rw).contains(&cx) && (ry..ry + rh).contains(&cy)
            })
    }

    /// ROADMAP 110 and 124: pause the countdown while the pointer is over the
    /// notification or focus is inside it, and resume it with the time that
    /// was left once neither holds. Returns whether the state changed.
    pub(super) fn notification_hold(&mut self, now: Instant) -> bool {
        let held = self.notification_pointer_over || self.notification_has_focus();
        match (held, self.notification_deadline, self.notification_paused) {
            (true, Some(at), _) => {
                self.notification_paused = Some(at.saturating_duration_since(now));
                self.notification_deadline = None;
                true
            }
            (false, None, Some(left)) => {
                self.notification_deadline = Some(now + left);
                self.notification_paused = None;
                true
            }
            _ => false,
        }
    }

    /// Dismiss the shown notification once its deadline passes.
    pub(super) fn expire_desktop_notification(&mut self, now: Instant) -> bool {
        // Closing clears the deadline, so a pending one means it is shown.
        if self.notification_deadline.is_none_or(|at| now < at) {
            return false;
        }
        self.notification_visible = false;
        self.notification_deadline = None;
        self.notification_expired = self.notification_expired.saturating_add(1);
        true
    }

    pub(super) fn desktop_notification_examples(&self) -> WidgetNode<GalleryMessage> {
        let content = if self.notification_visible {
            desktop_notification().into()
        } else {
            button("gallery_notification_show", "Show notification")
                .on_click(GalleryMessage::NotificationShow)
        };
        column()
            .key("gallery_notification_demo")
            .gap(8.0)
            .child(content)
            .child(label(format!(
                "Actions: {} · Closes: {} · Expired: {}{}",
                self.notification_actions,
                self.notification_closes,
                self.notification_expired,
                if self.notification_paused.is_some() {
                    " · Countdown paused"
                } else {
                    ""
                }
            )))
            .build()
    }
}
