//! Every acmeui-ui button that paints only a glyph names itself for assistive
//! technology: a screen reader would otherwise read "✕" or "◀".
//!
//! The components span every feature, so the test runs only when all of them
//! are enabled (`--features full` or `--all-features`).
#![cfg(all(
    feature = "foundations",
    feature = "inputs",
    feature = "layout",
    feature = "overlay",
    feature = "desktop",
    feature = "mobile",
    feature = "browser"
))]

use acmeui_ui::browser::carousel::{carousel, carousel_slide};
use acmeui_ui::browser::lightbox::lightbox;
use acmeui_ui::browser::zoom_view::zoom_view;
use acmeui_ui::desktop::title_bar::title_bar;
use acmeui_ui::desktop::window_controls::window_controls;
use acmeui_ui::foundations::alert::alert;
use acmeui_ui::foundations::banner::banner;
use acmeui_ui::foundations::tag::tag;
use acmeui_ui::inputs::date_picker::date_picker;
use acmeui_ui::inputs::icon_button::icon_button;
use acmeui_ui::inputs::number_input::number_input;
use acmeui_ui::inputs::tag_input::tag_input;
use acmeui_ui::inputs::time_picker::time_picker;
use acmeui_ui::inputs::transfer::transfer;
use acmeui_ui::layout::bottom_navigation::{BottomNavigationAction, bottom_navigation};
use acmeui_ui::layout::pagination::pagination;
use acmeui_ui::mobile::mobile_banner::mobile_banner;
use acmeui_ui::mobile::mobile_carousel::mobile_carousel;
use acmeui_ui::mobile::mobile_drawer::mobile_drawer;
use acmeui_ui::mobile::mobile_stepper::mobile_stepper;
use acmeui_ui::overlay::drawer::drawer;
use acmeui_ui::overlay::float_button::{FloatButtonSize, float_button};
use acmeui_ui::overlay::fullscreen::fullscreen;
use acmeui_ui::overlay::modal::modal;
use acmeui_ui::overlay::notification::notification;
use acmeui_ui::overlay::speed_dial::speed_dial;
use acmeui_ui::overlay::toast::toast;
use acmeui_ui::{IconName, WidgetNode};

type Msg = ();

/// (painted label, accessible name) of every button in `node`.
fn buttons(node: &WidgetNode<Msg>, out: &mut Vec<(String, Option<String>)>) {
    if let WidgetNode::Button(button) = node {
        // The accessibility bridge's order: an explicit name, a navigation
        // item's label, then an icon-only button's icon (ROADMAP 131).
        let icon_name = button
            .label
            .is_empty()
            .then(|| button.leading_icon.or(button.trailing_icon))
            .flatten()
            .map(|icon| icon.accessible_name());
        out.push((
            button.label.clone(),
            button
                .accessible_name()
                .or(button.navigation_label())
                .or(icon_name)
                .map(str::to_owned),
        ));
    }
    for child in node.children() {
        buttons(child, out);
    }
}

fn names(node: impl Into<WidgetNode<Msg>>) -> Vec<String> {
    let mut found = Vec::new();
    buttons(&node.into(), &mut found);
    found
        .into_iter()
        .filter(|(label, _)| !label.chars().any(char::is_alphanumeric))
        .map(|(label, name)| {
            name.unwrap_or_else(|| panic!("button {label:?} has no accessible name"))
        })
        .collect()
}

#[test]
fn glyph_buttons_carry_names() {
    let cases: Vec<(Vec<String>, &[&str])> = vec![
        (
            names(
                carousel("c")
                    .slide(carousel_slide("a", "A"))
                    .slide(carousel_slide("b", "B"))
                    .show_arrows(true),
            ),
            &["Previous slide", "Next slide"],
        ),
        (names(lightbox("l", "Photo").open(true)), &["Close"]),
        (
            names(zoom_view("z").show_controls(true)),
            &["Zoom out", "Zoom in"],
        ),
        (
            names(
                title_bar("t", "App")
                    .show_controls(true)
                    .on_minimize(())
                    .on_maximize(())
                    .on_close(()),
            ),
            &["Minimize", "Maximize", "Close"],
        ),
        (
            names(window_controls("w")),
            &["Minimize", "Maximize", "Close"],
        ),
        (
            names(alert("Saved").dismissible().build_default()),
            &["Dismiss"],
        ),
        (
            names(banner("Offline").dismissible().build_default()),
            &["Dismiss"],
        ),
        (names(tag("Rust").removable().build()), &["Remove Rust"]),
        (
            names(date_picker("d").year(2026).month(12).open(true)),
            &["Previous month", "Next month"],
        ),
        (names(number_input("n")), &["Decrease", "Increase"]),
        (
            names(tag_input("ti").tags(vec!["a", "b"])),
            &["Remove a", "Remove b"],
        ),
        (
            names(
                pagination("p")
                    .total(5)
                    .current(2)
                    .show_first_last(true)
                    .build(),
            ),
            &["First page", "Previous page", "Next page", "Last page"],
        ),
        (names(mobile_banner("Hi").on_dismiss(())), &["Dismiss"]),
        (names(mobile_stepper(1)), &["Decrease", "Increase"]),
        (
            names(
                modal("m", "Title")
                    .on_close(())
                    .open(true)
                    .closable(true)
                    .build(),
            ),
            &["Close"],
        ),
        (names(notification("Done").on_close(())), &["Close"]),
        (names(toast("Sent").dismissible(true).build()), &["Dismiss"]),
        // The same controls when they send messages: each builder has a
        // second branch for the clickable button.
        (
            names(
                carousel("c")
                    .slide(carousel_slide("a", "A"))
                    .slide(carousel_slide("b", "B"))
                    .show_arrows(true)
                    .on_prev(())
                    .on_next(()),
            ),
            &["Previous slide", "Next slide"],
        ),
        (
            names(lightbox("l", "Photo").open(true).on_close(())),
            &["Close"],
        ),
        (
            names(
                zoom_view("z")
                    .show_controls(true)
                    .on_zoom_in(())
                    .on_zoom_out(()),
            ),
            &["Zoom out", "Zoom in"],
        ),
        (
            names(
                date_picker("d")
                    .year(2026)
                    .month(12)
                    .open(true)
                    .on_prev_month(())
                    .on_next_month(()),
            ),
            &["Previous month", "Next month"],
        ),
        (
            names(tag_input("ti").tags(vec!["a", "b"]).on_remove(())),
            &["Remove a", "Remove b"],
        ),
        (
            names(
                pagination("p")
                    .total(5)
                    .current(2)
                    .show_first_last(true)
                    .on_page_change(())
                    .build(),
            ),
            &["First page", "Previous page", "Next page", "Last page"],
        ),
        (names(icon_button("i", IconName::Close)), &["Close"]),
        (names(float_button().icon(IconName::Plus)), &["Add"]),
        (
            names(
                float_button()
                    .size(FloatButtonSize::Mini)
                    .icon(IconName::Plus)
                    .label("Compose"),
            ),
            &["Compose"],
        ),
        (names(speed_dial().on_toggle(())), &["Open actions"]),
        (
            names(speed_dial().open(true).on_toggle(())),
            &["Close actions"],
        ),
        (
            names(
                bottom_navigation()
                    .action(BottomNavigationAction::new("Home").icon(IconName::User))
                    .show_labels(false)
                    .on_select(|_| ()),
            ),
            &["Home"],
        ),
        (
            names(time_picker("tp").open(true)),
            &[
                "Increase hour",
                "Decrease hour",
                "Increase minute",
                "Decrease minute",
            ],
        ),
        (names(transfer("tr")), &["Move to target", "Move to source"]),
        (
            names(
                mobile_carousel("mc")
                    .item(acmeui_ui::label("A"))
                    .item(acmeui_ui::label("B"))
                    .on_prev(())
                    .on_next(()),
            ),
            // ROADMAP 146: the dots show page numbers now, so they are no
            // longer glyph buttons; `mobile_carousel` tests their names.
            &["Previous slide", "Next slide"],
        ),
        (
            names(mobile_drawer("md").open(true).on_close(())),
            &["Close"],
        ),
        (
            names(drawer("dr").open(true).on_close(()).build()),
            &["Close"],
        ),
        (names(fullscreen("fs").on_close(()).build()), &["Close"]),
    ];
    for (case, (found, expected)) in cases.into_iter().enumerate() {
        assert_eq!(found, expected, "case {case}");
    }
}
