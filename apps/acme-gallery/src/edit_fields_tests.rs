//! Inputs page editing hosts: one Tab order across the `text_field` and the
//! `input_group`, typing only into the focused field, and hand-off to the
//! F6-F8 card hosts. Physical keyboard and IME acceptance stay manual.
use super::*;
use acme_platform::PlatformKey;

fn frame(g: &mut Gallery) {
    g.frame(FrameContext {
        window: WindowId(1),
        logical_width: 1100.0,
        logical_height: 700.0,
        scale_factor: 1.0,
    });
}

fn inputs() -> Gallery {
    let mut g = Gallery::new();
    g.selected_category = 2;
    frame(&mut g);
    g
}

fn press(g: &mut Gallery, key: PlatformKey, text: Option<&str>, shift: bool) -> bool {
    let changed = g.event(PlatformEvent::Key {
        window: WindowId(1),
        key,
        pressed: true,
        shift,
        ctrl: false,
        alt: false,
        meta: false,
        repeat: false,
        text: text.map(String::from),
        character: None,
    });
    frame(g);
    changed
}

fn tab(g: &mut Gallery, shift: bool) {
    assert!(press(g, PlatformKey::Tab, None, shift));
}

fn type_text(g: &mut Gallery, text: &str) {
    for ch in text.chars() {
        let s = ch.to_string();
        press(g, PlatformKey::Other, Some(&s), false);
    }
}

fn click(g: &mut Gallery, [x, y, w, h]: [f32; 4]) {
    let (x, y) = (x + w / 2.0, y - g.scroll + h / 2.0);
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

/// (name input, url input, url Open) focus.
fn focus(g: &Gallery) -> (bool, bool, bool) {
    (
        g.name_field.input.focused,
        g.url_field.input.focused,
        g.url_field.is_focused() && !g.url_field.input.focused,
    )
}

fn text_input_value(node: &WidgetNode<GalleryMessage>, key: &str) -> Option<String> {
    if let WidgetNode::TextInput(input) = node
        && input.key.as_str() == key
    {
        return Some(input.value.clone());
    }
    node.children()
        .iter()
        .find_map(|child| text_input_value(child, key))
}

#[test]
fn tab_walks_the_name_field_the_url_field_and_its_open_button_then_leaves() {
    let mut g = inputs();
    assert!(g.name_field.rect.is_some() && g.url_field.rect.is_some());
    tab(&mut g, false);
    assert_eq!(focus(&g), (true, false, false));
    tab(&mut g, false);
    assert_eq!(focus(&g), (false, true, false));
    tab(&mut g, false);
    assert_eq!(focus(&g), (false, false, true));
    tab(&mut g, false);
    assert_eq!(focus(&g), (false, false, false), "Tab leaves the last stop");

    tab(&mut g, true);
    assert_eq!(
        focus(&g),
        (false, false, true),
        "Shift+Tab enters at the end"
    );
    tab(&mut g, true);
    assert_eq!(focus(&g), (false, true, false));
    tab(&mut g, true);
    assert_eq!(focus(&g), (true, false, false));
    tab(&mut g, true);
    assert_eq!(focus(&g), (false, false, false));
}

#[test]
fn tab_scrolls_the_focused_field_into_view() {
    let mut g = inputs();
    let [_, top, _, height] = g.viewport_clip;
    tab(&mut g, false);
    let [_, y, _, h] = g.name_field.rect.expect("painted");
    let painted = y - g.scroll;
    assert!(
        painted >= top - 0.5 && painted + h <= top + height + 0.5,
        "{painted}"
    );
}

#[test]
fn typing_edits_only_the_focused_field_and_enter_or_open_submits_it() {
    let mut g = inputs();
    tab(&mut g, false);
    type_text(&mut g, "Ada 林");
    assert!(press(&mut g, PlatformKey::Enter, None, false));
    assert_eq!(g.name_field.submitted, "Ada 林");
    assert!(
        g.url_field.input.text.is_empty(),
        "the other field is untouched"
    );
    let page = g.inputs_page();
    assert_eq!(
        text_input_value(&page, "gallery_name__input").as_deref(),
        Some("Ada 林"),
        "the widget shows the host's text"
    );

    tab(&mut g, false);
    type_text(&mut g, "acme.dev");
    assert_eq!(g.name_field.input.text, "Ada 林");
    assert!(press(&mut g, PlatformKey::Enter, None, false));
    assert_eq!(g.url_field.submitted, "acme.dev");

    type_text(&mut g, "/docs");
    let open = g
        .button_info
        .iter()
        .find(|region| region.message == GalleryMessage::UrlFieldOpen)
        .expect("Open button")
        .rect;
    click(&mut g, open);
    assert_eq!(g.url_field.submitted, "acme.dev/docs");
    assert_eq!(g.name_field.submitted, "Ada 林");
}

#[test]
fn a_press_on_one_field_blurs_the_other() {
    let mut g = inputs();
    // Tab twice so both fields are inside the viewport.
    tab(&mut g, false);
    tab(&mut g, false);
    assert_eq!(focus(&g), (false, true, false));
    let name = g.name_field.rect.expect("painted");
    click(&mut g, name);
    assert_eq!(focus(&g), (true, false, false));
    assert!(
        g.edit_caret().is_some(),
        "the IME caret follows the focused field"
    );
    let url = g.url_field.rect.expect("painted");
    click(&mut g, url);
    assert_eq!(focus(&g), (false, true, false));
}

#[test]
fn card_hosts_and_window_blur_take_the_keyboard_from_the_fields() {
    let mut g = inputs();
    tab(&mut g, false);
    assert!(press(&mut g, PlatformKey::Function(6), None, false));
    assert!(g.radio_cards.active);
    assert_eq!(
        focus(&g),
        (false, false, false),
        "F6 hands the keyboard over"
    );
    type_text(&mut g, "x");
    assert!(
        g.name_field.input.text.is_empty(),
        "keys stay with the card host"
    );

    // Tab and Escape belong to an active segmented control, not the fields.
    assert!(press(&mut g, PlatformKey::Function(8), None, false));
    assert!(g.segments.active);
    press(&mut g, PlatformKey::Tab, None, false);
    assert!(!g.segments.active);
    assert_eq!(focus(&g), (false, false, false));

    tab(&mut g, false);
    assert!(g.name_field.input.focused);
    g.event(PlatformEvent::FocusChanged {
        window: WindowId(1),
        gained: false,
        node_id: 0,
    });
    assert_eq!(focus(&g), (false, false, false));
}

#[test]
fn a_press_on_a_field_takes_the_keyboard_back_from_a_card_host() {
    let mut g = inputs();
    tab(&mut g, false);
    assert!(press(&mut g, PlatformKey::Function(6), None, false));
    assert!(g.radio_cards.active);
    // F6 scrolled to the cards; bring the field back into view.
    let name = g.name_field.rect.expect("painted");
    g.scroll = (name[1] - g.viewport_clip[1]).clamp(0.0, g.max_scroll);
    frame(&mut g);
    assert!(g.radio_cards.active);
    click(&mut g, name);
    assert!(g.name_field.input.focused);
    assert!(!g.radio_cards.active, "the card host lets go");
    type_text(&mut g, "Ok");
    assert_eq!(g.name_field.input.text, "Ok");
}

#[test]
fn leaving_the_page_forgets_the_fields() {
    let mut g = inputs();
    tab(&mut g, false);
    g.dispatch_message(GalleryMessage::SelectCategory(7));
    frame(&mut g);
    assert_eq!(focus(&g), (false, false, false));
    assert!(g.name_field.rect.is_none() && g.url_field.rect.is_none());
    tab(&mut g, false);
    assert!(
        g.search.input.focused,
        "the Mobile page Tab order is the search"
    );
    assert!(!g.name_field.is_focused());
}
