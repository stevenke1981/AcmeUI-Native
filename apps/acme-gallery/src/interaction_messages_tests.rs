//! ROADMAP 215: pointer clicks on accordion titles, tag close controls and
//! the closed drawer indicator reach the Gallery's update.
use super::*;

fn frame(g: &mut Gallery) {
    g.frame(FrameContext {
        window: WindowId(1),
        logical_width: 1100.0,
        logical_height: 900.0,
        scale_factor: 1.0,
    });
}

fn regions(g: &Gallery, message: GalleryMessage) -> Vec<[f32; 4]> {
    g.button_info
        .iter()
        .filter(|h| h.message == message)
        .map(|h| h.rect)
        .collect()
}

/// Scrolls the `nth` region sending `message` into view and clicks its centre.
fn click_nth(g: &mut Gallery, message: GalleryMessage, nth: usize) {
    let r = regions(g, message)[nth];
    g.scroll = (r[1] - 200.0).clamp(0.0, g.max_scroll);
    frame(g);
    let r = regions(g, message)[nth];
    let (x, y) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0 - g.scroll);
    assert!((0.0..900.0).contains(&y), "region off screen at {y}");
    g.event(PlatformEvent::PointerMoved {
        window: WindowId(1),
        x,
        y,
    });
    for pressed in [true, false] {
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
    }
    frame(g);
}

#[test]
fn accordion_titles_toggle_their_own_section() {
    let mut g = Gallery::new();
    g.selected_category = 1;
    frame(&mut g);
    assert_eq!(g.accordion_open, [true, false]);
    click_nth(&mut g, GalleryMessage::AccordionToggle(1), 0);
    assert_eq!(g.accordion_open, [true, true]);
    click_nth(&mut g, GalleryMessage::AccordionToggle(0), 0);
    assert_eq!(g.accordion_open, [false, true]);
    // An index past the sections changes nothing.
    assert!(!g.dispatch_message(GalleryMessage::AccordionToggle(2)));
}

#[test]
fn tag_close_controls_remove_their_tag_and_restore_brings_them_back() {
    let mut g = Gallery::new();
    g.selected_category = 1;
    frame(&mut g);
    for index in 0..3 {
        assert_eq!(regions(&g, GalleryMessage::TagRemove(index)).len(), 1);
    }
    click_nth(&mut g, GalleryMessage::TagRemove(1), 0);
    assert_eq!(g.tags_removed, [false, true, false]);
    assert!(regions(&g, GalleryMessage::TagRemove(1)).is_empty());
    // A stale message for a removed tag is ignored.
    assert!(!g.dispatch_message(GalleryMessage::TagRemove(1)));
    click_nth(&mut g, GalleryMessage::TagRemove(0), 0);
    assert_eq!(g.tags_removed, [true, true, false]);
    click_nth(&mut g, GalleryMessage::TagsRestore, 0);
    assert_eq!(g.tags_removed, [false; 3]);
    assert!(!g.dispatch_message(GalleryMessage::TagsRestore));
}

#[test]
fn the_closed_drawer_indicator_opens_the_drawer() {
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    // The "Open Drawer" button, then the 32 px indicator.
    let toggles = regions(&g, GalleryMessage::DrawerToggle);
    assert_eq!(toggles.len(), 2, "{toggles:?}");
    assert_eq!([toggles[1][2], toggles[1][3]], [32.0, 32.0]);
    click_nth(&mut g, GalleryMessage::DrawerToggle, 1);
    assert!(g.drawer_open);
    // Open, the indicator gives way to the panel.
    assert_eq!(regions(&g, GalleryMessage::DrawerToggle).len(), 1);
}

/// ROADMAP 234: a pointer click on a tab selects it, and the selected tab
/// shows the theme's selected colours.
#[test]
fn tab_clicks_select_their_tab() {
    let mut g = Gallery::new();
    g.selected_category = 1;
    frame(&mut g);
    assert_eq!(g.tab_selected, 0);
    for index in 0..3 {
        assert_eq!(
            regions(&g, GalleryMessage::TabSelect(index)).len(),
            1,
            "{index}"
        );
    }
    click_nth(&mut g, GalleryMessage::TabSelect(2), 0);
    assert_eq!(g.tab_selected, 2);
    click_nth(&mut g, GalleryMessage::TabSelect(1), 0);
    assert_eq!(g.tab_selected, 1);
    // The selected tab again, or one past the tabs, changes nothing.
    assert!(!g.dispatch_message(GalleryMessage::TabSelect(1)));
    assert!(!g.dispatch_message(GalleryMessage::TabSelect(3)));
}

/// ROADMAP 234: a pointer click on a swatch chooses its colour; the picker
/// then names it.
#[test]
fn swatch_clicks_choose_their_colour() {
    let mut g = Gallery::new();
    g.selected_category = 1;
    frame(&mut g);
    assert_eq!(g.picked_color, None);
    for index in 0..4 {
        assert_eq!(
            regions(&g, GalleryMessage::ColorSelect(index)).len(),
            1,
            "{index}"
        );
    }
    click_nth(&mut g, GalleryMessage::ColorSelect(2), 0);
    assert_eq!(g.picked_color, Some(2));
    click_nth(&mut g, GalleryMessage::ColorSelect(0), 0);
    assert_eq!(g.picked_color, Some(0));
    assert!(!g.dispatch_message(GalleryMessage::ColorSelect(0)));
    assert!(!g.dispatch_message(GalleryMessage::ColorSelect(4)));
}
