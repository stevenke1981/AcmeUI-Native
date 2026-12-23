//! ROADMAP 237: real pointer events change the values the inputs show.
use super::value_inputs::ValueMessage;
use super::*;

fn frame(g: &mut Gallery) {
    g.frame(FrameContext {
        window: WindowId(1),
        logical_width: 1100.0,
        logical_height: 900.0,
        scale_factor: 1.0,
    });
}

fn inputs_page() -> Gallery {
    let mut g = Gallery::new();
    g.selected_category = 2;
    frame(&mut g);
    g
}

/// Scroll the page region to y 300 and return it as seen in the window.
fn reveal(g: &mut Gallery, find: impl Fn(&Gallery) -> [f32; 4]) -> [f32; 4] {
    g.scroll = (find(g)[1] - 300.0).clamp(0.0, g.max_scroll);
    frame(g);
    let [x, y, w, h] = find(g);
    let y = y - g.scroll;
    assert!((0.0..900.0).contains(&y), "off screen at {y}");
    [x, y, w, h]
}

fn moved(g: &mut Gallery, x: f32, y: f32) {
    g.event(PlatformEvent::PointerMoved {
        window: WindowId(1),
        x,
        y,
    });
    frame(g);
}

fn button(g: &mut Gallery, x: f32, y: f32, pressed: bool) {
    g.event(PlatformEvent::PointerButton {
        window: WindowId(1),
        pressed,
        x,
        y,
        button: 0,
        pointer: 0,
        shift: false,
        ctrl: false,
        alt: false,
    });
    frame(g);
}

fn click(g: &mut Gallery, message: ValueMessage) {
    let wanted = GalleryMessage::Value(message);
    let [x, y, w, h] = reveal(g, |g| {
        let hit = g.button_info.iter().find(|h| h.message == wanted);
        hit.unwrap_or_else(|| panic!("{wanted:?}")).rect
    });
    moved(g, x + w / 2.0, y + h / 2.0);
    button(g, x + w / 2.0, y + h / 2.0, true);
    button(g, x + w / 2.0, y + h / 2.0, false);
}

#[test]
fn clicks_choose_values() {
    let mut g = inputs_page();
    click(&mut g, ValueMessage::CityToggle);
    assert!(g.values.city_open);
    click(&mut g, ValueMessage::City(1));
    assert_eq!((g.values.city, g.values.city_open), (Some(1), false));
    click(&mut g, ValueMessage::ToppingsToggle);
    click(&mut g, ValueMessage::Toppings(0b101));
    click(&mut g, ValueMessage::Toppings(0b100));
    assert_eq!(g.values.toppings, 0b100);
    click(&mut g, ValueMessage::Guests(3.0));
    click(&mut g, ValueMessage::Guests(4.0));
    assert_eq!(g.values.guests, 4.0);
    click(&mut g, ValueMessage::Stars(5));
    assert_eq!(g.values.stars, 5);
    click(&mut g, ValueMessage::TimeToggle);
    click(&mut g, ValueMessage::Time(10, 30));
    click(&mut g, ValueMessage::Time(10, 29));
    assert_eq!(g.values.time, (10, 29));
}

#[test]
fn drags_move_the_sliders_in_a_scrolled_page() {
    let mut g = inputs_page();
    // The only sliders with values: volume, then price.
    assert_eq!(g.sliders.len(), 2);
    let track = |g: &mut Gallery, i: usize| {
        reveal(g, |g| {
            let b = g.sliders[i].1.bounds;
            [
                b.origin.x.get(),
                b.origin.y.get(),
                b.size.width.get(),
                b.size.height.get(),
            ]
        })
    };
    let at = |[x, y, w, h]: [f32; 4], ratio: f32| (x + 8.0 + (w - 16.0) * ratio, y + h / 2.0);

    let r = track(&mut g, 0);
    assert!(g.scroll > 0.0);
    let (x, y) = at(r, 0.8);
    moved(&mut g, x, y);
    assert_eq!(g.values.volume, 40.0, "a hover changes nothing");
    button(&mut g, x, y, true);
    assert_eq!(g.values.volume, 80.0);
    let (x, y) = at(r, 0.25);
    moved(&mut g, x, y + 200.0);
    assert_eq!(g.values.volume, 25.0, "the drag left the track");
    button(&mut g, x, y + 200.0, false);
    moved(&mut g, at(r, 0.9).0, y);
    assert_eq!(g.values.volume, 25.0, "released");

    let r = track(&mut g, 1);
    let y = at(r, 0.0).1;
    button_at(&mut g, at(r, 0.2).0, y);
    for ratio in [0.3, 0.6, 0.9] {
        moved(&mut g, at(r, ratio).0, y);
    }
    assert_eq!(g.values.price, (70.0, 70.0));
    moved(&mut g, at(r, 0.95).0, y);
    assert_eq!(g.values.price, (70.0, 70.0), "stopped at the other thumb");
    moved(&mut g, at(r, 0.4).0, y);
    assert_eq!(g.values.price, (40.0, 70.0), "and comes back");
    // Several moves before the next frame keep the thumb.
    for ratio in [0.5, 0.2, 0.6] {
        g.event(PlatformEvent::PointerMoved {
            window: WindowId(1),
            x: at(r, ratio).0,
            y,
        });
    }
    assert_eq!(g.values.price, (60.0, 70.0));
    // The release may go to another window; a hover then changes nothing.
    g.event(PlatformEvent::FocusChanged {
        window: WindowId(1),
        gained: false,
        node_id: 0,
    });
    moved(&mut g, at(r, 0.1).0, y);
    assert_eq!(
        g.values.price,
        (60.0, 70.0),
        "the lost focus ended the drag"
    );
}

fn button_at(g: &mut Gallery, x: f32, y: f32) {
    moved(g, x, y);
    button(g, x, y, true);
}
