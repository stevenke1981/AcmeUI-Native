//! ROADMAP 235 W6: a frame that reuses the last layout is the frame a full
//! rebuild would give. Every test drives a reusing gallery and a twin that
//! always rebuilds through the same events and compares them after each frame.

use super::*;
use acmeui_platform::PlatformKey;
use std::time::{Duration, Instant};

const NOTO_SANS: &[u8] = include_bytes!("../tests/fonts/NotoSans-Regular.ttf");
const WINDOW: WindowId = WindowId(1);
const MOBILE: usize = 7;

struct DiscardClipboard;

impl ClipboardWriter for DiscardClipboard {
    fn set_text(&mut self, _: &str) -> Result<(), String> {
        Ok(())
    }
}

fn gallery(category: usize) -> Gallery {
    let mut gallery = Gallery::new();
    gallery.fonts = FontSystem::with_fonts([NOTO_SANS.to_vec()]);
    gallery.theme_pack = "default".into();
    gallery.dark = false;
    gallery.selected_category = category;
    gallery.clipboard = Box::new(DiscardClipboard);
    gallery
}

fn moved(x: f32, y: f32) -> PlatformEvent {
    PlatformEvent::PointerMoved {
        window: WINDOW,
        x,
        y,
    }
}

fn button_event(pressed: bool, (x, y): (f32, f32), button: u16) -> PlatformEvent {
    PlatformEvent::PointerButton {
        window: WINDOW,
        pressed,
        x,
        y,
        button,
        pointer: 0,
        shift: false,
        ctrl: false,
        alt: false,
    }
}

fn scrolled(delta_y: f32) -> PlatformEvent {
    PlatformEvent::Scroll {
        window: WINDOW,
        delta_x: 0.0,
        delta_y,
        lines: false,
        x: 600.0,
        y: 300.0,
        shift: false,
        ctrl: false,
        alt: false,
        meta: false,
    }
}

fn key(key: PlatformKey, text: Option<&str>) -> PlatformEvent {
    PlatformEvent::Key {
        window: WINDOW,
        key,
        pressed: true,
        shift: false,
        ctrl: false,
        alt: false,
        meta: false,
        repeat: false,
        text: text.map(str::to_owned),
        character: text.map(str::to_owned),
    }
}

fn resized(context: &FrameContext) -> PlatformEvent {
    PlatformEvent::Resized {
        window: WINDOW,
        logical_width: context.logical_width,
        logical_height: context.logical_height,
        scale_factor: context.scale_factor,
    }
}

/// The window point over the middle of a hit region, if it is on screen.
fn centre(gallery: &Gallery, index: usize) -> Option<(f32, f32)> {
    let hit = &gallery.button_info[index];
    let [x, y, w, h] = hit.rect;
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    if !hit.scrolled {
        return Some((x, y));
    }
    let y = y - gallery.scroll;
    let [_, top, _, height] = gallery.viewport_clip;
    (y > top && y < top + height).then_some((x, y))
}

fn point_of(gallery: &Gallery, message: GalleryMessage) -> (f32, f32) {
    let index = gallery
        .button_info
        .iter()
        .position(|h| h.message == message)
        .unwrap_or_else(|| panic!("{message:?}"));
    centre(gallery, index).unwrap_or_else(|| panic!("{message:?} is off screen"))
}

struct Twins {
    reusing: Gallery,
    rebuilding: Gallery,
    context: FrameContext,
    /// Taken before either gallery, so no deadline or spinner epoch is earlier.
    start: Instant,
    ticks: u32,
}

impl Twins {
    fn new(category: usize) -> Self {
        let start = Instant::now();
        let mut rebuilding = gallery(category);
        rebuilding.reuse.disabled = true;
        let mut twins = Self {
            reusing: gallery(category),
            rebuilding,
            context: FrameContext {
                window: WINDOW,
                logical_width: 1100.0,
                logical_height: 700.0,
                scale_factor: 1.0,
            },
            start,
            ticks: 0,
        };
        twins.frame("first");
        twins
    }

    fn both(&mut self, f: impl Fn(&mut Gallery)) {
        f(&mut self.reusing);
        f(&mut self.rebuilding);
    }

    fn event(&mut self, event: PlatformEvent) -> bool {
        let redraw = self.reusing.event(event.clone());
        assert_eq!(redraw, self.rebuilding.event(event.clone()), "{event:?}");
        redraw
    }

    fn click(&mut self, at: (f32, f32)) {
        self.event(moved(at.0, at.1));
        self.event(button_event(true, at, 0));
        self.event(button_event(false, at, 0));
    }

    /// A background tick at a time that is before every deadline, or, when
    /// `late`, after every one of them.
    fn tick(&mut self, late: bool) {
        let now = if late {
            self.start + Duration::from_secs(1_000_000)
        } else {
            self.start
        };
        let changed = self.reusing.background_tick_at(now);
        let twin_changed = self.rebuilding.background_tick_at(now);
        assert_eq!(changed, twin_changed, "tick");
        // The spinners' epochs differ by construction time; give both frames
        // one animation phase.
        self.ticks += 1;
        let elapsed = Duration::from_millis(u64::from(self.ticks) * 70);
        self.both(|g| g.spinner.elapsed = elapsed);
    }

    /// Frame both and compare them. Returns whether the layout was reused.
    fn frame(&mut self, what: &str) -> bool {
        let before = self.reusing.reuse.reused;
        let scene = self.reusing.frame(self.context.clone());
        let rebuilt = self.rebuilding.frame(self.context.clone());
        let (a, b) = (scene.commands(), rebuilt.commands());
        if a != b {
            let at = a.iter().zip(b).position(|(a, b)| a != b);
            panic!(
                "{what}: {} commands, {} rebuilt, first difference at {at:?}: {:?} / {:?}",
                a.len(),
                b.len(),
                at.and_then(|i| a.get(i)),
                at.and_then(|i| b.get(i)),
            );
        }
        assert_eq!(scene.clear_color(), rebuilt.clear_color(), "{what}");
        let (a, b) = (&self.reusing, &self.rebuilding);
        // Read by the next tick, so a stale value would not show in this frame.
        assert_eq!(a.spinner.visible, b.spinner.visible, "{what}");
        let regions = |g: &Gallery| {
            g.button_info
                .iter()
                .map(|h| (h.rect, h.message, h.scrolled))
                .collect::<Vec<_>>()
        };
        assert_eq!(regions(a), regions(b), "{what}: hit regions");
        assert_eq!(a.hit_nodes, b.hit_nodes, "{what}: hit nodes");
        let state = |g: &Gallery| {
            (
                g.scroll,
                g.max_scroll,
                g.hovered,
                g.pressed,
                g.selected_category,
                g.spinner.visible,
                g.hit(),
            )
        };
        assert_eq!(state(a), state(b), "{what}: state");
        for x in [100.0, 320.0, 620.0, 900.0] {
            for y in [20.0, 130.0, 290.0, 450.0, 610.0] {
                let probe = |g: &Gallery| {
                    g.hit_layer
                        .hit_test(Point::new(x, y))
                        .map(|h| (h.id, h.tag))
                };
                assert_eq!(probe(a), probe(b), "{what}: hit at {x},{y}");
            }
        }
        a.reuse.reused > before
    }
}

/// SplitMix64.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }

    fn point(&mut self, gallery: &Gallery) -> (f32, f32) {
        if self.below(4) > 0 && !gallery.button_info.is_empty() {
            for _ in 0..20 {
                if let Some(point) = centre(gallery, self.below(gallery.button_info.len())) {
                    return point;
                }
            }
        }
        (self.below(1100) as f32, self.below(700) as f32)
    }
}

#[test]
fn random_event_sequences_match_a_gallery_that_always_rebuilds() {
    use PlatformKey::*;
    let keys = [
        Tab,
        Escape,
        Enter,
        Space,
        ArrowUp,
        ArrowDown,
        ArrowLeft,
        ArrowRight,
        Function(6),
        Function(7),
        Function(8),
        Home,
        End,
        Backspace,
        Delete,
    ];
    let (mut hover_reuses, mut scroll_reuses, mut frames) = (0, 0, 0);
    for page in 0..CATEGORIES.len() {
        let mut rng = Rng(0x235 + page as u64);
        let mut twins = Twins::new(page);
        let (mut hover_pending, mut scroll_pending) = (false, false);
        for step in 0..90 {
            let what = format!("page {page} step {step}");
            let at = rng.point(&twins.reusing);
            match rng.below(100) {
                0..=29 => {
                    let before = twins.reusing.hovered;
                    twins.event(moved(at.0, at.1));
                    hover_pending |= twins.reusing.hovered != before;
                }
                30..=46 => {
                    twins.event(scrolled(rng.below(900) as f32 - 450.0));
                    scroll_pending = true;
                }
                47..=60 => twins.click(at),
                61..=62 => {
                    twins.event(button_event(rng.below(2) == 0, at, 0));
                }
                63..=64 => {
                    twins.event(button_event(true, at, 1));
                    twins.event(button_event(false, at, 1));
                }
                65..=75 => {
                    let text = (rng.below(4) == 0).then_some("a");
                    let code = if text.is_some() {
                        Space
                    } else {
                        keys[rng.below(keys.len())]
                    };
                    twins.event(key(code, text));
                }
                76..=79 => {
                    twins.context.logical_width = [700.0, 900.0, 1100.0][rng.below(3)];
                    twins.context.logical_height = [500.0, 700.0][rng.below(2)];
                    // Half the time the frame context changes with no event.
                    if rng.below(2) == 0 {
                        let event = resized(&twins.context);
                        twins.event(event);
                    }
                }
                80..=81 => twins.context.scale_factor = [1.0, 1.5, 2.0][rng.below(3)],
                82..=86 => twins.tick(rng.below(4) == 0),
                87..=88 => {
                    let window = WINDOW;
                    let event = match rng.below(3) {
                        0 => PlatformEvent::PointerLeft { window },
                        1 => PlatformEvent::CursorLeft { window },
                        _ => PlatformEvent::FocusChanged {
                            window,
                            gained: rng.below(2) == 0,
                            node_id: 0,
                        },
                    };
                    twins.event(event);
                }
                89..=91 => {
                    let category = rng.below(CATEGORIES.len());
                    twins.both(|g| {
                        g.dispatch_message(GalleryMessage::SelectCategory(category));
                    });
                }
                92..=93 => twins.both(|g| {
                    g.dispatch_message(GalleryMessage::NotificationShow);
                }),
                // A drag, as the swipe row takes, with a scroll in the middle.
                _ => {
                    let from = twins.reusing.swipe.rect.map_or(at, |[x, y, w, h]| {
                        (x + w * 0.6, y + h / 2.0 - twins.reusing.scroll)
                    });
                    twins.event(button_event(true, from, 0));
                    twins.event(moved(from.0 - 90.0, from.1));
                    if rng.below(3) == 0 {
                        twins.event(scrolled(-20.0));
                    }
                    twins.frame(&format!("{what} mid drag"));
                    twins.event(moved(from.0 - 150.0, from.1));
                    twins.event(button_event(false, (from.0 - 150.0, from.1), 0));
                }
            }
            if rng.below(10) < 6 {
                let reused = twins.frame(&what);
                frames += 1;
                hover_reuses += usize::from(reused && hover_pending);
                scroll_reuses += usize::from(reused && scroll_pending);
                (hover_pending, scroll_pending) = (false, false);
            }
        }
    }
    println!("{frames} frames, {hover_reuses} reused after hover, {scroll_reuses} after scroll");
    assert!(hover_reuses > 20, "{hover_reuses} of {frames}");
    assert!(scroll_reuses > 40, "{scroll_reuses} of {frames}");
}

#[test]
fn plain_hover_and_page_scroll_reuse_the_layout_on_every_page() {
    for page in 0..CATEGORIES.len() {
        let mut twins = Twins::new(page);
        for category in [1, 2] {
            let at = point_of(&twins.reusing, GalleryMessage::SelectCategory(category));
            assert!(twins.event(moved(at.0, at.1)), "page {page}: hover");
            assert!(twins.frame("hover"), "page {page}: hover rebuilt");
        }
        for delta in [-300.0, -5_000.0, 120.0] {
            twins.event(scrolled(delta));
            assert!(twins.frame("scroll"), "page {page}: scroll rebuilt");
        }
        // Several plain changes before one frame, with moves that change
        // nothing among them.
        twins.event(scrolled(40.0));
        twins.event(moved(5.0, 5.0));
        twins.event(moved(6.0, 5.0));
        let at = point_of(&twins.reusing, GalleryMessage::ToggleTheme);
        twins.event(moved(at.0, at.1));
        twins.event(moved(at.0 + 1.0, at.1));
        assert!(twins.frame("accumulated"), "page {page}: accumulated");
    }
}

#[test]
fn a_frame_with_no_event_or_only_an_unchanged_move_rebuilds() {
    let mut twins = Twins::new(MOBILE);
    assert!(!twins.frame("idle"));
    twins.event(moved(5.0, 5.0));
    assert!(!twins.frame("move that changes nothing"));
    // A direct change to the state shows even after an earlier plain event.
    twins.event(scrolled(-10.0));
    assert!(twins.frame("scroll"));
    let before = twins.reusing.frame(twins.context.clone());
    twins.reusing.banner_visible = false;
    twins.rebuilding.banner_visible = false;
    let after = twins.reusing.frame(twins.context.clone());
    assert_ne!(before.commands(), after.commands());
}

/// After a hover that would be reused alone, each of these must rebuild,
/// whether it comes before or after the hover.
#[test]
fn anything_else_before_the_frame_rebuilds() {
    type Step = (&'static str, usize, fn(&mut Twins));
    let steps: [Step; 14] = [
        ("click on the theme button", MOBILE, |t| {
            let at = point_of(&t.reusing, GalleryMessage::ToggleTheme);
            t.click(at);
        }),
        ("press", MOBILE, |t| {
            t.event(button_event(true, (600.0, 300.0), 0));
        }),
        ("key", 2, |t| {
            t.event(key(PlatformKey::Function(6), None));
        }),
        ("tick", MOBILE, |t| t.tick(false)),
        ("message", MOBILE, |t| {
            t.both(|g| {
                g.dispatch_message(GalleryMessage::MobileBannerDismiss);
            });
        }),
        ("accessibility action", MOBILE, |t| {
            t.both(|g| {
                g.accessibility_tree_update();
                let target = acmeui_accessibility::to_access_id(g.hit_nodes[0]);
                g.accessibility_action(
                    WINDOW,
                    accesskit::ActionRequest {
                        action: accesskit::Action::Focus,
                        target,
                        data: None,
                    },
                );
            });
        }),
        ("resized event", MOBILE, |t| {
            let event = resized(&t.context);
            t.event(event);
        }),
        ("pointer left", MOBILE, |t| {
            t.event(PlatformEvent::PointerLeft { window: WINDOW });
        }),
        ("width", MOBILE, |t| t.context.logical_width = 900.0),
        ("height", MOBILE, |t| t.context.logical_height = 640.0),
        ("scale", MOBILE, |t| t.context.scale_factor = 2.0),
        ("window", MOBILE, |t| t.context.window = WindowId(2)),
        ("dark", MOBILE, |t| t.both(|g| g.dark = !g.dark)),
        ("theme pack", MOBILE, |t| {
            t.both(|g| g.theme_pack = "nord".into());
        }),
    ];
    for (name, page, step) in steps {
        for hover_first in [true, false] {
            let mut twins = Twins::new(page);
            let hover = |twins: &mut Twins| {
                let at = point_of(&twins.reusing, GalleryMessage::SelectCategory(1));
                twins.event(moved(at.0, at.1));
            };
            if hover_first {
                hover(&mut twins);
                step(&mut twins);
            } else {
                // A context change is read by the frame, so order is moot.
                step(&mut twins);
                hover(&mut twins);
            }
            assert!(!twins.frame(name), "{name}, hover first {hover_first}");
        }
    }
}

/// Events that earlier handlers consume, or that they act on before passing
/// them on, change the page.
#[test]
fn handled_and_side_effecting_events_rebuild() {
    // A press outside the radio cards ends their keyboard focus ring, without
    // any message.
    let mut twins = Twins::new(2);
    twins.event(key(PlatformKey::Function(6), None));
    assert!(twins.reusing.checkbox_cards.active || twins.reusing.radio_cards.active);
    twins.frame("cards focused");
    let at = point_of(&twins.reusing, GalleryMessage::SelectCategory(2));
    twins.event(moved(at.0, at.1));
    twins.event(button_event(true, (at.0, 690.0), 0));
    assert!(!(twins.reusing.checkbox_cards.active || twins.reusing.radio_cards.active));
    assert!(!twins.frame("press outside the cards"));

    // A swipe drag that reveals the row, then a scroll that cancels a drag.
    let mut twins = Twins::new(MOBILE);
    let row = twins.reusing.swipe.rect.expect("swipe row");
    twins.event(scrolled(-(row[1] - 200.0)));
    assert!(twins.frame("scroll to the row"));
    let from = (
        row[0] + row[2] * 0.6,
        row[1] + row[3] / 2.0 - twins.reusing.scroll,
    );
    twins.event(button_event(true, from, 0));
    twins.event(moved(from.0 - 150.0, from.1));
    twins.event(button_event(false, (from.0 - 150.0, from.1), 0));
    assert!(twins.reusing.swipe.state.revealed());
    assert!(!twins.frame("swipe release"));
    twins.event(button_event(true, from, 0));
    assert!(twins.reusing.swipe.pointer.is_some());
    twins.frame("drag");
    twins.event(scrolled(-10.0));
    assert!(!twins.frame("scroll that cancels a drag"));

    // Moving onto the notification pauses its countdown, which its label says.
    let mut twins = Twins::new(4);
    let deadline = twins.start + Duration::from_secs(10_000);
    twins.both(|g| g.notification_deadline = Some(deadline));
    let rect = twins.reusing.notification_rect.expect("notification");
    twins.event(scrolled(-(rect[1] - 200.0)));
    twins.frame("scroll to the notification");
    let at = (rect[0] + 4.0, rect[1] + 4.0 - twins.reusing.scroll);
    twins.event(moved(at.0, at.1));
    assert!(twins.reusing.notification_paused.is_some());
    assert!(!twins.frame("hover pause"));
    // Nor may a pause or resume ride on an already pending repaint.
    twins.event(scrolled(-1.0));
    twins.event(moved(2.0, 2.0));
    assert!(twins.reusing.notification_paused.is_none());
    assert!(!twins.frame("resume after a scroll"));
    twins.event(scrolled(-1.0));
    twins.event(moved(at.0, at.1 - 2.0));
    assert!(twins.reusing.notification_paused.is_some());
    assert!(!twins.frame("hover pause after a scroll"));

    // The open dropdown routes moves to its own preview handler.
    let mut twins = Twins::new(4);
    twins.both(|g| {
        g.dispatch_message(GalleryMessage::DropdownToggle);
    });
    twins.frame("dropdown");
    assert!(twins.reusing.preview_hits.is_some());
    twins.event(moved(600.0, 300.0));
    assert!(!twins.frame("move over an open dropdown"));
}

#[test]
fn reused_frames_still_update_spinner_visibility() {
    let mut twins = Twins::new(MOBILE);
    let step = twins.reusing.max_scroll / 30.0;
    let mut seen = [false; 2];
    for n in 0..30 {
        twins.event(scrolled(-step));
        assert!(twins.frame(&format!("step {n}")));
        seen[usize::from(twins.reusing.spinner.visible)] = true;
        twins.tick(false);
        twins.frame("tick");
    }
    assert_eq!(
        seen, [true; 2],
        "the spinners never left or entered the view"
    );
}
