use super::*;
use crate::copy_button_demo::COPY_SAMPLE;
use acmeui_ui::foundations::CopyState;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Shared {
    writes: Vec<String>,
    fail: Option<String>,
}

struct Fake(Arc<Mutex<Shared>>);

impl ClipboardWriter for Fake {
    fn set_text(&mut self, text: &str) -> Result<(), String> {
        let mut s = self.0.lock().unwrap();
        match &s.fail {
            Some(reason) => Err(reason.clone()),
            None => {
                s.writes.push(text.to_string());
                Ok(())
            }
        }
    }
}

fn frame(g: &mut Gallery) {
    g.frame(FrameContext {
        window: WindowId(1),
        logical_width: 1100.0,
        logical_height: 1000.0,
        scale_factor: 1.0,
    });
}

fn click(g: &mut Gallery, message: GalleryMessage) {
    let find = |g: &Gallery| {
        g.button_info
            .iter()
            .find(|h| h.message == message)
            .unwrap()
            .rect
    };
    let r = find(g);
    g.scroll = (r[1] - 100.0).clamp(0.0, g.max_scroll);
    frame(g);
    let r = find(g);
    let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0 - g.scroll);
    g.event(PlatformEvent::PointerMoved {
        window: WindowId(1),
        x,
        y,
    });
    for pressed in [true, false] {
        assert!(g.event(PlatformEvent::PointerButton {
            window: WindowId(1),
            pressed,
            x,
            y,
            button: 0,
            pointer: 0,
            shift: false,
            ctrl: false,
            alt: false
        }));
    }
    frame(g);
}

fn setup() -> (Gallery, Arc<Mutex<Shared>>) {
    let shared = Arc::new(Mutex::new(Shared::default()));
    let mut g = Gallery::new();
    g.clipboard = Box::new(Fake(shared.clone()));
    g.selected_category = 1;
    frame(&mut g);
    (g, shared)
}

fn tree(g: &Gallery) -> String {
    format!("{:?}", g.render_page())
}

#[test]
fn copy_click_writes_sample_text_and_shows_copied_label() {
    let (mut g, shared) = setup();
    assert!(tree(&g).contains("\"Copy\""));
    click(&mut g, GalleryMessage::CopySample);
    assert_eq!(shared.lock().unwrap().writes, vec![COPY_SAMPLE.to_string()]);
    assert_eq!(g.copy_state, CopyState::Copied);
    let t = tree(&g);
    assert!(t.contains("Copied"), "copied label missing");
    assert!(!t.contains("Copy failed"));
}

#[test]
fn copy_failure_keeps_idle_and_shows_readable_error() {
    let (mut g, shared) = setup();
    shared.lock().unwrap().fail = Some("clipboard busy".into());
    click(&mut g, GalleryMessage::CopySample);
    assert!(shared.lock().unwrap().writes.is_empty());
    assert_eq!(g.copy_state, CopyState::Idle);
    let t = tree(&g);
    assert!(t.contains("Copy failed: clipboard busy"));
    assert!(!t.contains("Copied"));
}

#[test]
fn copy_success_after_failure_clears_error() {
    let (mut g, shared) = setup();
    shared.lock().unwrap().fail = Some("clipboard busy".into());
    click(&mut g, GalleryMessage::CopySample);
    assert!(tree(&g).contains("Copy failed"));
    shared.lock().unwrap().fail = None;
    click(&mut g, GalleryMessage::CopySample);
    assert_eq!(g.copy_state, CopyState::Copied);
    assert!(g.copy_error.is_none());
    assert!(!tree(&g).contains("Copy failed"));
}

#[test]
fn switching_page_resets_copy_feedback() {
    let (mut g, _shared) = setup();
    click(&mut g, GalleryMessage::CopySample);
    assert_eq!(g.copy_state, CopyState::Copied);
    g.dispatch_message(GalleryMessage::SelectCategory(2));
    assert_eq!(g.copy_state, CopyState::Idle);
    assert!(g.copy_error.is_none());
}
