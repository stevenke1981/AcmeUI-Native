//! Host-controlled desktop notification preview.
use super::*;
use acme_ui::overlay::{NotificationBuilder, notification};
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
                "Actions: {} · Closes: {} · Expired: {}",
                self.notification_actions, self.notification_closes, self.notification_expired
            )))
            .build()
    }
}
