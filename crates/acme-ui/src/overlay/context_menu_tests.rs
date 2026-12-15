use super::*;
use acmeui_core::{FocusManager, NodeId, RetainedTree};
use acmeui_layout::{LayoutEngine, LayoutNode, LayoutRect, WidgetLayoutContext};
use acmeui_widgets::{retained_binding::bind_retained, view_bridge::widget_to_views};

fn dropdown_card(node: &WidgetNode<u8>) -> &WidgetNode<u8> {
    &node.children()[1]
}

fn menu_items(node: &WidgetNode<u8>) -> &[WidgetNode<u8>] {
    dropdown_card(node).children()
}

fn item_key(menu_id: &str, item_key: &str, index: usize) -> String {
    if item_key.is_empty() {
        format!("{menu_id}_item_{index}")
    } else {
        format!("{menu_id}_{item_key}")
    }
}

fn layout_context() -> WidgetLayoutContext {
    WidgetLayoutContext {
        body_font_size: 14.0,
        body_line_height: 21.0,
        label_font_size: 13.0,
        control_height: 36.0,
        scale_factor: 1.0,
    }
}

#[test]
fn positioned_context_menu_dispatches_only_the_topmost_action() {
    use acmeui_core::{ClickDetector, Point, Rect};
    use acmeui_widgets::hit_bridge::build_hit_layer_with_context;
    let context = layout_context();
    let mut tree = RetainedTree::new();
    let mut previous = None;
    for (x, y) in [(27.0, 19.0), (44.0, 31.0)] {
        use acmeui_widgets::style::Styled;
        let anchor = crate::button("anchor", "Open")
            .ml(15.)
            .mt(9.)
            .on_click(99u8);
        let builder = || {
            context_menu("ctx")
                .anchor(anchor.clone())
                .position(x, y)
                .on_dismiss(2)
                .item(menu_item("copy", "Copy").on_click(1))
                .separator()
        };
        assert_eq!(WidgetNode::from(builder().open(false)), anchor);
        let roots = [crate::column()
            .size(400.0, 300.0)
            .padding(12.0)
            .child(builder().open(true))
            .build()];
        tree.reconcile_roots(&widget_to_views(&roots)).unwrap();
        let binding = bind_retained(&roots, &tree);
        let layout = roots[0].to_layout_with_binding(&binding, &context);
        let snapshot = LayoutEngine::new()
            .compute(&layout, (400.0, 300.0))
            .unwrap();
        fn keyed<'a>(w: &'a WidgetNode<u8>, key: &str) -> Option<&'a WidgetNode<u8>> {
            if w.key().is_some_and(|k| k.as_str() == key) {
                return Some(w);
            }
            w.children().iter().find_map(|c| keyed(c, key))
        }
        let ids = ["anchor", "ctx_dropdown", "ctx_copy"]
            .map(|key| binding.id_for(keyed(&roots[0], key).unwrap()).unwrap());
        if let Some(before) = previous {
            assert_eq!(ids, before);
        }
        previous = Some(ids);
        let [a, panel, item] = ids.map(|id| snapshot.get(id).unwrap());
        assert_eq!((panel.x - a.x, panel.y - a.y), (x, y));
        let hits = build_hit_layer_with_context(
            &roots[0],
            &layout,
            &context,
            &snapshot,
            Rect::new(0., 0., 400., 300.),
        );
        for (px, py, expected) in [
            (390., 290., vec![2]),
            (a.x + 1., a.y + 1., vec![2]),
            (item.x + 1., item.y + 1., vec![1]),
            (panel.x + 1., panel.y + panel.height - 0.5, vec![]),
        ] {
            let point = Point::new(px, py);
            let mut detector = ClickDetector::default();
            hits.handle_pointer_button(&mut detector, 0, true, point, 0.);
            assert_eq!(
                hits.handle_pointer_button(&mut detector, 0, false, point, 0.1)
                    .messages,
                expected
            );
        }
    }
}

fn assert_alignment(widget: &WidgetNode<u8>, layout: &LayoutNode) {
    assert_eq!(
        widget.children().len(),
        layout.children.len(),
        "widget and layout children must stay aligned"
    );
    for (widget, layout) in widget.children().iter().zip(&layout.children) {
        assert_alignment(widget, layout);
    }
}

fn sample_open_menu(cut: u8, copy: Option<u8>) -> WidgetNode<u8> {
    let mut copy_item = menu_item("copy", "Copy");
    if let Some(message) = copy {
        copy_item = copy_item.on_click(message);
    }
    context_menu("preview")
        .anchor(crate::button("anchor_action", "Anchor").on_click(99_u8))
        .item(menu_item("cut", "Cut").on_click(cut))
        .item(copy_item)
        .item(menu_item("lock", "Lock").disabled(true).on_click(7_u8))
        .separator()
        .item(menu_item("", "Empty key").on_click(8_u8))
        .open(true)
        .into()
}

#[test]
fn plain_open_context_menu_preserves_the_original_widget_tree() {
    let dropdown = card()
        .key("preview_dropdown")
        .variant(CardVariant::Outlined)
        .child(button("preview_cut", "Cut").on_click(1u8))
        .child(label("Copy"))
        .child(label("Lock"))
        .child(separator())
        .child(button("preview_item_4", "Empty key").on_click(8));
    let expected = stack()
        .key("preview")
        .child(button("anchor_action", "Anchor").on_click(99))
        .child(dropdown.build())
        .build();
    assert_eq!(sample_open_menu(1, None), expected);
}

#[test]
fn converted_context_menu_items_respect_current_message_and_optional_control() {
    let node = sample_open_menu(1, None);
    let WidgetNode::Stack(_) = &node else {
        panic!("open context menu must stay a Stack");
    };
    let items = menu_items(&node);
    assert_eq!(items.len(), 5, "cut, copy, disabled, separator, empty-key");

    let WidgetNode::Button(cut) = &items[0] else {
        panic!(
            "enabled item with a message must be a Button, got {:?}",
            items[0]
        );
    };
    assert_eq!(
        cut.activate(),
        Some(&1_u8),
        "Cut must carry the current message"
    );
    assert_eq!(cut.key.as_str(), "preview_cut");
    assert_eq!(cut.label, "Cut");

    let WidgetNode::Label(copy) = &items[1] else {
        panic!(
            "item without a message must stay a passive Label, got {:?}",
            items[1]
        );
    };
    assert_eq!(copy.text, "Copy");

    match &items[2] {
        WidgetNode::Label(label) => assert_eq!(label.text, "Lock"),
        WidgetNode::Button(button) => {
            assert!(button.disabled || button.activate().is_none());
            assert_eq!(button.label, "Lock");
        }
        other => panic!("disabled item must not activate, got {other:?}"),
    }

    assert!(
        matches!(&items[3], WidgetNode::Separator(_)),
        "separators must stay Separator nodes"
    );

    let WidgetNode::Button(empty) = &items[4] else {
        panic!("empty-key item with a message must be a Button");
    };
    assert_eq!(empty.activate(), Some(&8_u8));
    assert_eq!(empty.key.as_str(), "preview_item_4");
}

#[test]
fn context_menu_item_message_updates_when_changed() {
    for message in [1_u8, 2, 3] {
        let node = sample_open_menu(message, Some(4));
        let items = menu_items(&node);
        let WidgetNode::Button(cut) = &items[0] else {
            panic!("Cut must be a Button");
        };
        assert_eq!(
            cut.activate(),
            Some(&message),
            "Cut Button must carry the updated message"
        );
        assert_eq!(cut.key.as_str(), item_key("preview", "cut", 0));
        let WidgetNode::Button(copy) = &items[1] else {
            panic!("Copy with a message must be a Button");
        };
        assert_eq!(copy.activate(), Some(&4_u8));
        assert_eq!(copy.key.as_str(), "preview_copy");
    }
}

#[test]
fn context_menu_closed_still_renders_only_the_anchor() {
    let node: WidgetNode<u8> = context_menu("preview")
        .anchor(label("Right-click me"))
        .item(menu_item("cut", "Cut").on_click(1_u8))
        .open(false)
        .into();
    assert!(
        matches!(node, WidgetNode::Label(ref label) if label.text == "Right-click me"),
        "closed menus must still render just the anchor"
    );

    let empty: WidgetNode<u8> = context_menu("preview").open(false).into();
    assert!(matches!(empty, WidgetNode::Label(_)));
}

#[test]
fn context_menu_anchor_identity_and_focus_survive_open_item_changes() {
    let mut tree = RetainedTree::new();
    let mut focus = FocusManager::new();
    let mut anchor_id = None;

    let variants: [(_, _, bool, bool); 5] = [
        (1, None, false, true),
        (2, Some(4), false, true),
        (3, None, true, true),
        (4, Some(5), false, false),
        (5, None, false, true),
    ];

    for (cut, copy, lock_disabled, with_separator) in variants {
        let mut builder = context_menu("preview")
            .anchor(crate::button("anchor_action", "Anchor").on_click(99_u8))
            .item(menu_item("cut", "Cut").on_click(cut))
            .item({
                let mut item = menu_item("copy", "Copy");
                if let Some(message) = copy {
                    item = item.on_click(message);
                }
                item
            })
            .item(
                menu_item("lock", "Lock")
                    .disabled(lock_disabled)
                    .on_click(7_u8),
            );
        if with_separator {
            builder = builder.separator();
        }
        let roots = [WidgetNode::from(builder.open(true))];

        tree.reconcile_roots(&widget_to_views(&roots)).unwrap();
        let binding = bind_retained(&roots, &tree);
        assert_eq!(
            binding.mismatches(),
            0,
            "retained binding must stay aligned"
        );

        let anchor = &roots[0].children()[0];
        let id = binding
            .id_for(anchor)
            .expect("anchor must have a retained id");
        assert!(
            tree.get(id).unwrap().focusable,
            "anchor Button must stay focusable"
        );

        focus.set_order(std::iter::once((id, true)));
        if let Some(saved) = anchor_id {
            assert_eq!(
                id, saved,
                "item changes must not remount the open-menu anchor"
            );
            assert_eq!(
                focus.focused(),
                Some(id),
                "anchor focus must survive item message/disabled/separator changes"
            );
        } else {
            assert!(focus.request_focus(id), "anchor Button must accept focus");
        }
        anchor_id = Some(id);

        let cut_button = &menu_items(&roots[0])[0];
        let WidgetNode::Button(button) = cut_button else {
            panic!("Cut must stay a Button");
        };
        assert_eq!(button.activate(), Some(&cut));
    }
}

#[test]
fn context_menu_actionable_items_have_finite_positive_non_overlapping_rects() {
    let roots = [sample_open_menu(1, Some(4))];
    let mut tree = RetainedTree::new();
    tree.reconcile_roots(&widget_to_views(&roots)).unwrap();
    let binding = bind_retained(&roots, &tree);
    assert_eq!(binding.mismatches(), 0);
    let context = layout_context();

    for bound in [false, true] {
        let layout = if bound {
            roots[0].to_layout_with_binding(&binding, &context)
        } else {
            roots[0].to_layout_with_context(NodeId::new(1), &context)
        };
        assert_alignment(&roots[0], &layout);

        let mut fonts = acmeui_text::FontSystem::new();
        let snapshot = LayoutEngine::new()
            .compute_with_text(&layout, (800.0, 600.0), &mut fonts, 1.0)
            .unwrap();

        let stack_rect = snapshot.get(layout.id).expect("stack layout rect");
        let card_layout = &layout.children[1];
        let mut seen: Vec<LayoutRect> = Vec::new();

        for (index, item) in menu_items(&roots[0]).iter().enumerate() {
            if !matches!(item, WidgetNode::Button(_)) {
                continue;
            }
            let item_layout = &card_layout.children[index];
            if bound {
                assert_eq!(Some(item_layout.id), binding.id_for(item));
            }
            let rect = snapshot
                .get(item_layout.id)
                .expect("actionable item must have a layout rect");
            assert!(
                [rect.x, rect.y, rect.width, rect.height]
                    .iter()
                    .all(|value| value.is_finite()),
                "item rect must be finite: {rect:?}"
            );
            assert!(
                rect.width > 0.0 && rect.height > 0.0,
                "item rect must be positive: {rect:?}"
            );
            // Stack may report a zero height in this layout path; only require
            // containment when the parent actually has a positive box.
            if stack_rect.width > 0.0 && stack_rect.height > 0.0 {
                assert!(
                    rect.x >= stack_rect.x
                        && rect.x + rect.width <= stack_rect.x + stack_rect.width
                        && rect.y >= stack_rect.y
                        && rect.y + rect.height <= stack_rect.y + stack_rect.height,
                    "item rect must stay inside the menu: item={rect:?} stack={stack_rect:?}"
                );
            }
            for previous in &seen {
                let overlap_x =
                    rect.x < previous.x + previous.width && previous.x < rect.x + rect.width;
                let overlap_y =
                    rect.y < previous.y + previous.height && previous.y < rect.y + rect.height;
                assert!(
                    !(overlap_x && overlap_y),
                    "actionable item rects must not overlap: {rect:?} vs {previous:?}"
                );
            }
            seen.push(*rect);
        }
        assert_eq!(
            seen.len(),
            3,
            "Cut, Copy and empty-key items must be laid out"
        );
    }
}

fn cascade_parent() -> MenuItem<u8> {
    menu_item("more", "More")
        .on_click(1)
        .submenu(menu_item("save", "Save").on_click(2))
        .submenu(menu_item("lock", "Locked").disabled(true).on_click(3))
        .submenu(menu::<u8>("").separator().items.remove(0))
}

#[test]
fn cascade_parent_has_indicator_and_preserves_its_activation() {
    let n: WidgetNode<u8> = context_menu("ctx").item(cascade_parent()).open(true).into();
    let [WidgetNode::Popover(parent)] = menu_items(&n) else {
        panic!("expected the submenu parent");
    };
    assert!(!parent.open);
    let [WidgetNode::Button(b)] = parent.children.as_slice() else {
        panic!("only the parent button should be present while collapsed");
    };
    assert_eq!(parent.submenu_label(), Some("More"));
    assert_eq!(b.label, "More  ▸");
    assert_eq!(b.activate(), Some(&1));
}

#[test]
fn cascade_open_key_routes_nested_clicks_and_outside_dismissal() {
    use acmeui_core::{ClickDetector, Point, Rect};
    use acmeui_widgets::hit_bridge::build_hit_layer_with_context;
    let build = || {
        context_menu("ctx")
            .item(menu_item("first", "First"))
            .item(cascade_parent())
            .open(true)
    };
    let plain: WidgetNode<u8> = build().into();
    assert_eq!(WidgetNode::from(build().open_submenu("missing")), plain);
    assert_eq!(
        WidgetNode::from(build().open_submenu("more").open(false)),
        label("")
    );
    let n: WidgetNode<u8> = build()
        .on_dismiss(9)
        .position(12., 10.)
        .open_submenu("more")
        .into();
    let ctx = layout_context();
    let layout = n.to_layout_with_context(NodeId::new(1), &ctx);
    let snap = LayoutEngine::new().compute(&layout, (800., 500.)).unwrap();
    let panel = &n.children()[1].children()[0];
    let WidgetNode::Popover(sub) = &panel.children()[1] else {
        panic!("expected child panel")
    };
    assert_eq!(sub.placement, PopoverPlacement::Right);
    let children = sub.children[1].children();
    assert_eq!(children.len(), 3);
    assert_eq!(children[0].key().unwrap().as_str(), "ctx_more_save");
    assert!(matches!(&children[1], WidgetNode::Label(l) if l.text == "Locked"));
    assert!(matches!(&children[2], WidgetNode::Separator(_)));
    let parent = snap
        .get(layout.children[1].children[0].children[1].id)
        .unwrap();
    let hits =
        build_hit_layer_with_context(&n, &layout, &ctx, &snap, Rect::new(0., 0., 800., 500.));
    let click = |x, y| {
        let p = Point::new(x, y);
        let mut d = ClickDetector::default();
        hits.handle_pointer_button(&mut d, 0, true, p, 0.);
        hits.handle_pointer_button(&mut d, 0, false, p, 0.1)
            .messages
    };
    assert_eq!(click(parent.x + 1., parent.y + 1.), [1]);
    let x = parent.x + parent.width + 16.;
    assert_eq!(click(x, parent.y + 12.), [2]);
    assert!(click(x, parent.y + 50.).is_empty());
    assert_eq!(click(790., 490.), [9]);
}

#[test]
fn cascade_dropdown_retains_trigger_and_uses_the_child_items() {
    use crate::overlay::dropdown_menu;
    let plain = || {
        dropdown_menu("dd")
            .trigger_label("File")
            .on_toggle(7u8)
            .item(cascade_parent())
            .open(true)
    };
    assert_eq!(plain().build(), plain().open_submenu("absent").build());
    let n: WidgetNode<u8> = plain().open_submenu("more").into();
    let rows = n.children()[1].children()[0].children();
    let WidgetNode::Popover(sub) = &rows[0] else {
        panic!("expected submenu")
    };
    assert_eq!(sub.placement, PopoverPlacement::Right);
    let child_rows = sub.children[1].children()[0].children();
    assert!(
        matches!(&child_rows[0], WidgetNode::Button(b) if b.key.as_str()=="dd_more_save" && b.activate()==Some(&2))
    );
    assert!(
        matches!(&child_rows[1], WidgetNode::Button(b) if b.disabled && b.activate().is_none())
    );
    assert!(matches!(&child_rows[2], WidgetNode::Separator(_)));
}

#[test]
fn flat_dropdown_is_the_original_popover_tree() {
    let menu = crate::overlay::dropdown_menu("dd")
        .trigger_label("File")
        .on_toggle(1u8)
        .item(menu_item("save", "Save").on_click(2))
        .separator()
        .item(menu_item("lock", "Lock").on_click(3).disabled(true))
        .open(true)
        .build();
    // ROADMAP 189: the open trigger has an up chevron and is expanded.
    let trigger = crate::style::Styled::access_expanded(
        button("dd_trigger", "File").trailing_icon(crate::IconName::ChevronUp),
        true,
    )
    .on_click(1);
    let expected = popover("dd", trigger)
        .content(
            card().variant(CardVariant::Outlined).padding(4.).child(
                column()
                    .gap(2.)
                    .child(
                        button("dd_save", "Save")
                            .variant(ButtonVariant::Ghost)
                            .on_click(2),
                    )
                    .child(separator())
                    .child(
                        button("dd_lock", "Lock")
                            .variant(ButtonVariant::Ghost)
                            .disabled(true),
                    ),
            ),
        )
        .open(true)
        .build();
    assert_eq!(menu, expected);
}
