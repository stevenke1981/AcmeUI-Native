//! ROADMAP 104: glyphs that only decorate, or only show a state, are not read
//! as text by assistive technology.
//!
//! * Choice buttons are named by their plain text and expose the state as a
//!   toggle. Since ROADMAP 137 their painted text carries no state glyph
//!   either ("Pro", not "◉ Pro"); a check icon shows the choice.
//! * Passive glyphs next to the text they decorate (a "▾" after a select's
//!   value, a "⌕" before a search field, a markdown bullet) are decorative.
//!
//! The components span several features, so the test runs only when all of
//! them are enabled (`--features full` or `--all-features`).
#![cfg(all(
    feature = "foundations",
    feature = "inputs",
    feature = "layout",
    feature = "overlay",
    feature = "desktop",
    feature = "mobile",
    feature = "browser"
))]

use acmeui_ui::WidgetNode;
use acmeui_ui::browser::lightbox::lightbox;
use acmeui_ui::desktop::markdown_view::markdown_view;
use acmeui_ui::foundations::drag_region::drag_region;
use acmeui_ui::inputs::checkbox_cards::{CheckboxCardOption, checkbox_cards};
use acmeui_ui::inputs::combobox::combobox;
use acmeui_ui::inputs::date_range_picker::date_range_picker;
use acmeui_ui::inputs::multi_select::{multi_select, multi_select_option};
use acmeui_ui::inputs::radio_cards::{RadioCardOption, radio_cards};
use acmeui_ui::inputs::search_input::search_input;
use acmeui_ui::inputs::select::{SelectOption, select};
use acmeui_ui::inputs::slider_marks::{SliderMark, slider_marks};
use acmeui_ui::mobile::mobile_drawer::mobile_drawer;
use acmeui_ui::mobile::search_bar::search_bar;
use acmeui_ui::overlay::drawer::drawer;
use acmeui_ui::overlay::fullscreen::fullscreen;
use acmeui_ui::overlay::modal::modal;

type Msg = ();

fn pick(_: &str) {}
fn change(_: f32) {}

/// (painted label, accessible name, toggled) of every button in `node`.
fn buttons(node: &WidgetNode<Msg>, out: &mut Vec<(String, Option<String>, Option<bool>)>) {
    if let WidgetNode::Button(button) = node {
        out.push((
            button.label.clone(),
            button.accessible_name().map(str::to_owned),
            button.accessibility_toggled(),
        ));
    }
    for child in node.children() {
        buttons(child, out);
    }
}

fn all_buttons(node: impl Into<WidgetNode<Msg>>) -> Vec<(String, Option<String>, Option<bool>)> {
    let mut out = Vec::new();
    buttons(&node.into(), &mut out);
    out
}

/// Text of every label that assistive technology reads.
fn read_labels(node: &WidgetNode<Msg>, out: &mut Vec<String>) {
    if let WidgetNode::Label(label) = node
        && !label.decorative
    {
        out.push(label.text.clone());
    }
    for child in node.children() {
        read_labels(child, out);
    }
}

fn is_glyph_only(text: &str) -> bool {
    !text.trim().is_empty() && !text.chars().any(char::is_alphanumeric)
}

fn read_glyphs(node: impl Into<WidgetNode<Msg>>) -> Vec<String> {
    let mut out = Vec::new();
    read_labels(&node.into(), &mut out);
    out.into_iter().filter(|text| is_glyph_only(text)).collect()
}

fn radio_option(value: &str, title: &str) -> RadioCardOption {
    RadioCardOption {
        value: value.into(),
        title: title.into(),
        description: None,
    }
}

fn checkbox_option(value: &str, title: &str) -> CheckboxCardOption {
    CheckboxCardOption {
        value: value.into(),
        title: title.into(),
        description: None,
    }
}

#[test]
fn radio_cards_are_named_by_title_and_expose_the_choice() {
    let cards = radio_cards::<Msg>()
        .option(radio_option("free", "Free · 免費"))
        .option(radio_option("pro", "Pro"))
        .selected("pro")
        .on_select(pick);
    assert_eq!(
        all_buttons(cards),
        [
            (
                "Free · 免費".into(),
                Some("Free · 免費".into()),
                Some(false)
            ),
            ("Pro".into(), Some("Pro".into()), Some(true)),
        ]
    );
}

#[test]
fn checkbox_cards_are_named_by_title_and_expose_the_check_even_when_focused() {
    let mut cards = checkbox_cards::<Msg>()
        .option(checkbox_option("mail", "Email"))
        .option(checkbox_option("sms", "SMS"))
        .selected(vec!["sms"])
        .on_toggle(pick);
    cards.focused = Some("mail".into());
    assert_eq!(
        all_buttons(cards),
        [
            ("Email".into(), Some("Email".into()), Some(false)),
            ("SMS".into(), Some("SMS".into()), Some(true)),
        ]
    );
}

#[test]
fn slider_marks_are_named_by_their_label_and_expose_the_active_mark() {
    let marks = slider_marks::<Msg>(50.0)
        .mark(SliderMark {
            value: 0.0,
            label: "Low".into(),
        })
        .mark(SliderMark {
            value: 50.0,
            label: "50".into(),
        })
        .on_change(change);
    assert_eq!(
        all_buttons(marks),
        [
            ("Low".into(), Some("Low".into()), Some(false)),
            ("50".into(), Some("50".into()), Some(true)),
        ]
    );
}

#[test]
fn passive_glyphs_beside_text_are_decorative() {
    let cases: Vec<(&str, WidgetNode<Msg>)> = vec![
        (
            "lightbox placeholder",
            lightbox::<Msg>("photo", "Photo").into(),
        ),
        (
            "markdown bullet",
            markdown_view::<Msg>("md", "- Milk").into(),
        ),
        (
            "multi_select chip",
            multi_select::<Msg>("tags")
                .option(multi_select_option("Red", "red"))
                .selected_values(vec!["red".into()])
                .into(),
        ),
        ("search_input icon", search_input::<Msg>("find").into()),
        (
            "select arrow",
            select::<Msg>("size")
                .option(SelectOption {
                    label: "Small".into(),
                    value: "s".into(),
                })
                .selected_index(Some(0))
                .into(),
        ),
        ("mobile_drawer handle", mobile_drawer::<Msg>("nav").into()),
        ("drawer handle", drawer::<Msg>("panel").build()),
        (
            "fullscreen passive close",
            fullscreen::<Msg>("view").build(),
        ),
        (
            "modal passive close",
            modal::<Msg>("dialog", "Title").open(true).into(),
        ),
        ("search_bar icon", search_bar::<Msg>("query").into()),
        ("drag_region grip", drag_region::<Msg>("grip").into()),
        ("date range arrow", date_range_picker::<Msg>().into()),
    ];
    for (case, node) in cases {
        assert_eq!(read_glyphs(node), Vec::<String>::new(), "{case}");
    }
}

#[test]
fn the_passive_glyphs_are_still_painted() {
    // Decorative labels keep their text: only the accessibility tree skips them.
    fn painted(node: &WidgetNode<Msg>, out: &mut Vec<String>) {
        if let WidgetNode::Label(label) = node {
            out.push(label.text.clone());
        }
        for child in node.children() {
            painted(child, out);
        }
    }
    fn decorative_canvases(node: &WidgetNode<Msg>) -> usize {
        let own = usize::from(matches!(node, WidgetNode::Canvas(c) if c.decorative));
        own + node
            .children()
            .iter()
            .map(decorative_canvases)
            .sum::<usize>()
    }
    // ROADMAP 147: the select caret is a decorative ChevronDown canvas, no
    // longer a "▾" label.
    let mut out = Vec::new();
    let select: WidgetNode<Msg> = select::<Msg>("size").into();
    painted(&select, &mut out);
    assert!(!out.contains(&"▾".to_string()), "{out:?}");
    assert_eq!(decorative_canvases(&select), 1);
    // ROADMAP 142: the passive modal close is a decorative Close icon
    // canvas, still painted and still out of the accessibility tree.
    let modal: WidgetNode<Msg> = modal::<Msg>("dialog", "Title").open(true).into();
    painted(&modal, &mut out);
    assert!(!out.contains(&"✕".to_string()), "{out:?}");
    assert_eq!(decorative_canvases(&modal), 1);
}

#[test]
fn the_combobox_toggle_is_named_by_what_it_does() {
    for (open, name) in [(false, "Show options"), (true, "Hide options")] {
        let toggle = all_buttons(combobox::<Msg>("city").open(open).on_toggle(()));
        assert_eq!(toggle.len(), 1);
        assert_eq!(toggle[0].1.as_deref(), Some(name), "open={open}");
    }
}

/// ROADMAP 142: every close, dismiss and remove button draws the Close
/// icon and is named by what it does; none paints a "✕" label.
#[test]
fn close_buttons_draw_the_close_icon_and_are_named() {
    use acmeui_ui::desktop::title_bar::title_bar;
    use acmeui_ui::desktop::window_controls::window_controls;
    use acmeui_ui::foundations::alert::alert;
    use acmeui_ui::foundations::banner::banner;
    use acmeui_ui::foundations::tag::tag;
    use acmeui_ui::inputs::tag_input::tag_input;
    use acmeui_ui::mobile::mobile_banner::mobile_banner;
    use acmeui_ui::overlay::notification::notification;
    use acmeui_ui::overlay::toast::toast;
    fn closers(node: &WidgetNode<Msg>, out: &mut Vec<(String, Option<String>, bool)>) {
        if let WidgetNode::Button(b) = node
            && b.accessible_name()
                .is_some_and(|n| n == "Close" || n == "Dismiss" || n.starts_with("Remove "))
        {
            out.push((
                b.label.clone(),
                b.accessible_name().map(str::to_owned),
                b.leading_icon == Some(acmeui_ui::IconName::Close),
            ));
        }
        for child in node.children() {
            closers(child, out);
        }
    }
    let cases: Vec<(&str, WidgetNode<Msg>, &str)> = vec![
        (
            "lightbox",
            lightbox::<Msg>("lb", "Photo")
                .open(true)
                .on_close(())
                .into(),
            "Close",
        ),
        (
            "lightbox passive",
            lightbox::<Msg>("lb", "Photo").open(true).into(),
            "Close",
        ),
        (
            "title_bar",
            title_bar::<Msg>("tb", "App").on_close(()).into(),
            "Close",
        ),
        (
            "window_controls",
            window_controls::<Msg>("wc").on_close(()).into(),
            "Close",
        ),
        (
            "alert",
            alert::<Msg>("Saved").dismissible().build_default(),
            "Dismiss",
        ),
        (
            "banner",
            banner::<Msg>("Update").dismissible().build_default(),
            "Dismiss",
        ),
        ("tag", tag::<Msg>("Rust").removable().build(), "Remove Rust"),
        (
            "tag_input",
            tag_input::<Msg>("ti").tags(vec!["Go"]).on_remove(()).into(),
            "Remove Go",
        ),
        (
            "mobile_banner",
            mobile_banner::<Msg>("Saved").on_dismiss(()).into(),
            "Dismiss",
        ),
        (
            "mobile_drawer",
            mobile_drawer::<Msg>("md").open(true).on_close(()).into(),
            "Close",
        ),
        (
            "drawer",
            drawer::<Msg>("d").open(true).on_close(()).into(),
            "Close",
        ),
        (
            "fullscreen",
            fullscreen::<Msg>("f").on_close(()).build(),
            "Close",
        ),
        (
            "modal",
            modal::<Msg>("m", "Title").open(true).on_close(()).into(),
            "Close",
        ),
        (
            "notification",
            notification::<Msg>("N").on_close(()).into(),
            "Close",
        ),
        (
            "toast",
            toast::<Msg>("Saved").on_dismiss(()).into(),
            "Dismiss",
        ),
    ];
    for (case, node, name) in cases {
        let mut found = Vec::new();
        closers(&node, &mut found);
        assert!(!found.is_empty(), "{case}: no close button");
        for (label, accessible, icon) in found {
            assert_eq!(label, "", "{case}");
            assert_eq!(accessible.as_deref(), Some(name), "{case}");
            assert!(icon, "{case}: draws the Close icon");
        }
    }
}
