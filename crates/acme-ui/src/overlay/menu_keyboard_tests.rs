use super::*;
use acmeui_widgets::{WidgetKey, WidgetNode, menu, menu_item, style::ColorToken};

fn key(value: &str) -> WidgetKey {
    value.into()
}

#[test]
fn menu_keyboard_navigation_and_activation_follow_the_visible_panel() {
    use MenuIntent::*;
    let parent = menu_item("more", "More")
        .on_click(2)
        .submenu(menu_item("locked", "Locked").disabled(true).on_click(99))
        .submenu(menu_item("first", "Nested first").on_click(3))
        .submenu(menu::<i32>("unused").separator().items.remove(0))
        .submenu(menu_item("last", "Nested last").on_click(4));
    let top = menu_item("first", "First").on_click(1);
    let locked = menu_item("locked", "Locked").disabled(true).on_click(99);
    macro_rules! check {
        ($builder:expr) => {{
            let build = || {
                $builder
                    .item(top.clone())
                    .separator()
                    .item(locked.clone())
                    .item(parent.clone())
                    .open(true)
            };
            for (current, intent, expected) in [
                (None, Next, "first"),
                (None, Previous, "more"),
                (Some("first"), Next, "more"),
                (Some("first"), Previous, "more"),
                (Some("more"), Next, "first"),
                (Some("more"), Previous, "first"),
                (Some("more"), First, "first"),
                (None, Last, "more"),
                (Some("stale"), Next, "first"),
                (Some("locked"), Previous, "more"),
            ] {
                assert_eq!(
                    build().navigate(current.map(key).as_ref(), intent),
                    MenuFocus {
                        item: Some(key(expected)),
                        submenu: None
                    }
                );
            }
            assert_eq!(build().activate(Some(&key("more"))), Some(2));
            for invalid in ["locked", "gone"] {
                assert_eq!(build().activate(Some(&key(invalid))), None);
            }
            let entered = build().navigate(Some(&key("more")), OpenSubmenu);
            assert_eq!(
                entered,
                MenuFocus {
                    item: Some(key("first")),
                    submenu: Some(key("more"))
                }
            );
            let sub = build().keyboard_focus(entered);
            assert_eq!(sub.activate(Some(&key("first"))), Some(3));
            assert_eq!(sub.activate(Some(&key("more"))), None);
            assert_eq!(
                sub.navigate(Some(&key("first")), Previous).item,
                Some(key("last"))
            );
            assert_eq!(
                sub.navigate(None, CloseSubmenu),
                MenuFocus {
                    item: Some(key("more")),
                    submenu: None
                }
            );
            assert_eq!(
                $builder.open(true).navigate(None, Next),
                MenuFocus::default()
            );
            assert_eq!(
                $builder
                    .open(true)
                    .item(locked.clone())
                    .navigate(None, Previous),
                MenuFocus::default()
            );
            assert_eq!(build().open(false).activate(Some(&key("first"))), None);
            let legacy: WidgetNode<_> = build().into();
            assert_eq!(
                WidgetNode::from(build().keyboard_focus(MenuFocus::default())),
                legacy
            );
            assert_eq!(
                WidgetNode::from(build().keyboard_focus(MenuFocus {
                    item: Some(key("locked")),
                    submenu: None
                })),
                legacy
            );
            let focused = WidgetNode::from(build().keyboard_focus(sub.navigate(None, Last)));
            assert_eq!(rings(&focused), ["Nested last"]);
        }};
    }
    check!(context_menu::<i32>("ctx"));
    check!(dropdown_menu::<i32>("dd"));
}

fn rings(node: &WidgetNode<i32>) -> Vec<&str> {
    let mut labels = Vec::new();
    if let WidgetNode::Button(b) = node
        && b.style.border_color == Some(ColorToken::Ring)
        && b.style.border_width == Some(2.)
    {
        labels.push(b.label.as_str());
    }
    labels.extend(node.children().iter().flat_map(rings));
    labels
}

#[test]
fn menu_keyboard_default_matches_legacy_widget_trees() {
    use acmeui_widgets::*;
    let item = menu_item("go", "Go").on_click(1);
    let context = || {
        context_menu("ctx")
            .anchor(label("Open"))
            .item(item.clone())
            .separator()
            .open(true)
    };
    let dropdown = || {
        dropdown_menu("dd")
            .trigger_label("Open")
            .item(item.clone())
            .separator()
            .open(true)
    };
    let expected_context = stack()
        .key("ctx")
        .child(label("Open"))
        .child(
            card()
                .variant(CardVariant::Outlined)
                .key("ctx_dropdown")
                .child(button("ctx_go", "Go").on_click(1))
                .child(separator()),
        )
        .build();
    // ROADMAP 189: the open trigger has an up chevron and is expanded.
    let trigger = crate::style::Styled::access_expanded(
        button("dd_trigger", "Open").trailing_icon(crate::IconName::ChevronUp),
        true,
    );
    let expected_dropdown = popover("dd", trigger)
        .content(
            card().variant(CardVariant::Outlined).padding(4.).child(
                column()
                    .gap(2.)
                    .child(
                        button("dd_go", "Go")
                            .variant(ButtonVariant::Ghost)
                            .on_click(1),
                    )
                    .child(separator()),
            ),
        )
        .open(true)
        .build();
    assert_eq!(WidgetNode::from(context()), expected_context);
    assert_eq!(
        WidgetNode::from(context().keyboard_focus(MenuFocus::default())),
        expected_context
    );
    assert_eq!(dropdown().build(), expected_dropdown);
    assert_eq!(
        dropdown().keyboard_focus(MenuFocus::default()).build(),
        expected_dropdown
    );
}

#[test]
fn menu_keyboard_passive_parent_keeps_its_name_and_empty_submenu_can_close() {
    use acmeui_widgets::CardVariant;
    let builder = || {
        context_menu("ctx")
            .item(
                menu_item("more", "More")
                    .submenu(menu_item("x", "Locked").on_click(1).disabled(true)),
            )
            .open(true)
    };
    let focus = builder().navigate(None, MenuIntent::First);
    let menu = builder().keyboard_focus(focus);
    assert_eq!(menu.activate(Some(&key("more"))), None);
    let node = WidgetNode::from(menu);
    let WidgetNode::Card(frame) = &node.children()[1].children()[0] else {
        panic!("missing focus frame")
    };
    assert_eq!(frame.variant, CardVariant::Interactive);
    let WidgetNode::Popover(anchor) = &frame.children[0] else {
        panic!("missing submenu anchor")
    };
    assert_eq!(anchor.submenu_label(), Some("More"));
    let entered = builder().navigate(Some(&key("more")), MenuIntent::OpenSubmenu);
    assert_eq!(entered.item, None);
    let sub = builder().keyboard_focus(entered);
    assert_eq!(sub.navigate(None, MenuIntent::Next).item, None);
    assert_eq!(
        sub.navigate(None, MenuIntent::CloseSubmenu).item,
        Some(key("more"))
    );
    assert_eq!(
        builder().open_submenu("gone").activate(Some(&key("more"))),
        None
    );
}
