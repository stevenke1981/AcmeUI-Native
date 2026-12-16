//! Foundations demo: CopyButton wired to the platform clipboard by the host.
//!
//! The widget stays a pure message emitter. The effect (clipboard write) lives
//! here in the app, behind a small seam so tests never touch the OS clipboard.

use super::*;
use acmeui_ui::foundations::{CopyState, copy_button};

/// Sample text shown next to the Copy button and written on click.
pub(super) const COPY_SAMPLE: &str = "cargo test --locked -p acme-ui-gallery";

/// Host-side clipboard seam (private to the app).
pub(super) trait ClipboardWriter {
    fn set_text(&mut self, text: &str) -> Result<(), String>;
}

/// Real clipboard, created lazily on first use.
#[derive(Default)]
pub(super) struct SystemClipboard {
    inner: Option<acmeui_platform::Clipboard>,
}

impl ClipboardWriter for SystemClipboard {
    fn set_text(&mut self, text: &str) -> Result<(), String> {
        if self.inner.is_none() {
            self.inner = Some(acmeui_platform::Clipboard::new()?);
        }
        match &self.inner {
            Some(clipboard) => clipboard.set_text(text),
            None => Err("clipboard unavailable".to_string()),
        }
    }
}

impl Gallery {
    pub(super) fn copy_examples(&self) -> WidgetNode<GalleryMessage> {
        let mut demo = column()
            .key("gallery_copy_demo")
            .gap(8.0)
            .child(label(
                "Click Copy to write the sample to the clipboard · 點選複製",
            ))
            .child(
                row()
                    .gap(12.0)
                    .items_center()
                    .child(label(COPY_SAMPLE))
                    .child(
                        copy_button::<GalleryMessage>(COPY_SAMPLE)
                            .key("gallery_copy_button")
                            .state(self.copy_state)
                            .on_copy(GalleryMessage::CopySample),
                    )
                    .build(),
            );
        if let Some(error) = &self.copy_error {
            demo = demo.child(
                acmeui_widgets::label_builder(format!("Copy failed: {error}"))
                    .text_color(acmeui_widgets::style::ColorToken::Danger)
                    .build(),
            );
        }
        demo.build()
    }

    pub(super) fn copy_sample(&mut self) {
        match self.clipboard.set_text(COPY_SAMPLE) {
            Ok(()) => {
                self.copy_state = CopyState::Copied;
                self.copy_error = None;
            }
            Err(reason) => {
                self.copy_state = CopyState::Idle;
                self.copy_error = Some(reason);
            }
        }
    }

    pub(super) fn reset_copy_feedback(&mut self) {
        self.copy_state = CopyState::Idle;
        self.copy_error = None;
    }
}
