//! ROADMAP 237: a real press on each part of an input sends the new value.
use super::*;
use crate::WidgetNode;
use acmeui_core::{ClickDetector, NodeId, Point, Rect};
use acmeui_widgets::hit_bridge::{HitRegistry, build_hit_layer};

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    Fixed,
    Toggle,
    Text(String),
    List(Vec<String>),
    Number(f64),
    Pair(f64, f64),
    Transfer(TransferState),
}

fn text(v: &str) -> Msg {
    Msg::Text(v.to_owned())
}
fn list(v: &[String]) -> Msg {
    Msg::List(v.to_vec())
}
fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|v| (*v).to_owned()).collect()
}

const SIZE: (f32, f32) = (400.0, 400.0);

/// Lay the input out in a 400 px square as a host does, with real text.
fn registry(node: WidgetNode<Msg>) -> HitRegistry<Msg> {
    let page = crate::column::<Msg>().size(SIZE.0, SIZE.1).child(node);
    let page = page.build();
    let context = acmeui_layout::WidgetLayoutContext {
        body_font_size: 14.0,
        body_line_height: 21.0,
        label_font_size: 13.0,
        control_height: 34.0,
        scale_factor: 1.0,
    };
    let layout = page.to_layout_with_context(NodeId::new(1), &context);
    let snapshot = acmeui_layout::LayoutEngine::new()
        .compute_with_text(&layout, SIZE, &mut acmeui_text::FontSystem::new(), 1.0)
        .unwrap();
    let viewport = Rect::new(0.0, 0.0, SIZE.0, SIZE.1);
    build_hit_layer(&page, &layout, &snapshot, viewport)
}

/// What a click in the middle of each region sends, top to bottom and left to
/// right.
fn clicks(node: impl Into<WidgetNode<Msg>>) -> Vec<Msg> {
    let hits = registry(node.into());
    let mut centers: Vec<(f32, f32)> = hits
        .layer
        .to_flat_entries()
        .iter()
        .filter(|e| hits.messages.contains_key(&e.id))
        .map(|e| {
            let (o, s) = (e.bounds.origin, e.bounds.size);
            (
                o.y.get() + s.height.get() / 2.0,
                o.x.get() + s.width.get() / 2.0,
            )
        })
        .collect();
    centers.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut sent = Vec::new();
    for (y, x) in centers {
        let mut detector = ClickDetector::new();
        for pressed in [true, false] {
            let at = Point::new(x, y);
            sent.extend(
                hits.handle_pointer_button(&mut detector, 0, pressed, at, 0.0)
                    .messages,
            );
        }
    }
    sent
}

fn open_select() -> SelectBuilder<Msg> {
    select("s")
        .option(SelectOption::new("Taipei", "tpe"))
        .option(SelectOption::new("Tainan", "tnn"))
        .open(true)
}

#[test]
fn select_sends_the_option_and_its_toggle() {
    let full = || {
        open_select()
            .on_value(text)
            .on_toggle(Msg::Toggle)
            .on_select(Msg::Fixed)
    };
    assert_eq!(clicks(full()), [Msg::Toggle, text("tpe"), text("tnn")]);
    assert_eq!(clicks(full().open(false)), [Msg::Toggle]);
    assert_eq!(clicks(full().disabled(true)), []);
    assert_eq!(
        clicks(open_select().on_select(Msg::Fixed)),
        [Msg::Fixed, Msg::Fixed]
    );
    assert_eq!(clicks(open_select()), []);
}

#[test]
fn tree_select_and_cascader_send_the_node_and_its_path() {
    let tree = || {
        tree_select("t")
            .option(tree_select_node("Docs", "d").child(tree_select_node("Tax", "x")))
            .open(true)
            .placeholder("Pick")
    };
    let full = tree().on_value(text).on_toggle(Msg::Toggle);
    assert_eq!(clicks(full), [Msg::Toggle, text("d"), text("x")]);
    assert_eq!(
        clicks(tree().open(false).on_toggle(Msg::Toggle)),
        [Msg::Toggle]
    );
    assert_eq!(
        clicks(tree().on_change(Msg::Fixed)),
        [Msg::Fixed, Msg::Fixed]
    );

    let cascade = || {
        cascader("c")
            .option(cascader_option("Asia", "as").child(cascader_option("Taiwan", "tw")))
            .option(cascader_option("Europe", "eu"))
            .selected_path(strings(&["as", "tw"]))
            .open(true)
    };
    let mut sent = clicks(cascade().on_value(list).on_toggle(Msg::Toggle));
    assert_eq!(sent.remove(0), Msg::Toggle);
    assert_eq!(sent.len(), 3);
    for path in [&["as"][..], &["as", "tw"], &["eu"]] {
        assert!(sent.contains(&Msg::List(strings(path))), "{path:?}");
    }
    assert_eq!(clicks(cascade().on_change(Msg::Fixed)).len(), 3);
    assert_eq!(
        clicks(cascade().open(false).on_toggle(Msg::Toggle)),
        [Msg::Toggle]
    );
}

#[test]
fn multi_select_sends_the_whole_new_selection() {
    let node = || {
        multi_select("m")
            .option(multi_select_option("A", "a"))
            .option(multi_select_option("B", "b"))
            .selected_values(strings(&["b"]))
            .open(true)
    };
    let full = || node().on_value(list).on_toggle(Msg::Toggle);
    assert_eq!(
        clicks(full()),
        // The row, the ✕ of the chip in it, then both options.
        [
            Msg::Toggle,
            Msg::List(vec![]),
            Msg::List(strings(&["b", "a"])),
            Msg::List(vec![])
        ]
    );
    assert_eq!(clicks(full().disabled(true)), []);
    assert_eq!(
        clicks(node().on_change(Msg::Fixed)),
        [Msg::Fixed, Msg::Fixed, Msg::Fixed]
    );
}

/// Every clickable part with a key ending in `suffix`: its expanded and
/// selected state.
fn states(node: &WidgetNode<Msg>, suffix: &str) -> Vec<(Option<bool>, Option<bool>)> {
    let mut found = Vec::new();
    if let WidgetNode::Column(c) = node
        && c.message.is_some()
        && c.key.as_ref().is_some_and(|k| k.as_str().contains(suffix))
    {
        let state = node.access_state();
        found.push(state.map_or((None, None), |s| (s.expanded, s.selected)));
    }
    for child in node.children() {
        found.extend(states(child, suffix));
    }
    found
}

#[test]
fn clickable_parts_report_their_state_and_the_root_keeps_its_key() {
    let nodes = |open: bool| -> [WidgetNode<Msg>; 3] {
        [
            tree_select("i")
                .option(tree_select_node("Docs", "d"))
                .option(tree_select_node("Art", "a"))
                .selected_value(Some("d".into()))
                .open(open)
                .on_toggle(Msg::Toggle)
                .on_value(text)
                .into(),
            cascader("i")
                .option(cascader_option("Asia", "as"))
                .option(cascader_option("Europe", "eu"))
                .selected_path(strings(&["as"]))
                .open(open)
                .on_toggle(Msg::Toggle)
                .on_value(list)
                .into(),
            multi_select("i")
                .option(multi_select_option("A", "a"))
                .option(multi_select_option("B", "b"))
                .selected_values(strings(&["a"]))
                .open(open)
                .on_toggle(Msg::Toggle)
                .on_value(list)
                .into(),
        ]
    };
    for open in [false, true] {
        for node in nodes(open) {
            assert_eq!(states(&node, "i-toggle"), [(Some(open), None)]);
            let WidgetNode::Column(root) = &node else {
                panic!("{node:?}")
            };
            assert_eq!(root.key.as_ref().map(|k| k.as_str()), Some("i"));
        }
    }
    let [tree, cascade, multi] = nodes(true);
    let chosen = [(None, Some(true)), (None, Some(false))];
    assert_eq!(states(&tree, "-select"), chosen);
    assert_eq!(states(&cascade, "-select"), chosen);
    assert_eq!(states(&multi, "i-o"), chosen);
}

#[test]
fn suggestion_lists_send_the_suggestion() {
    let auto = || {
        autocomplete("a")
            .option(autocomplete_option("Rust", "rs"))
            .open(true)
    };
    assert!(clicks(auto().on_value(text)).contains(&text("rs")));
    assert!(!clicks(auto().on_value(text).disabled(true)).contains(&text("rs")));
    assert!(clicks(auto().on_select(Msg::Fixed)).contains(&Msg::Fixed));
    let people = || {
        mentions("m")
            .option(SelectOption::new("Ada", "ada"))
            .open(true)
    };
    assert!(clicks(people().on_value(text)).contains(&text("ada")));
    assert!(clicks(people().on_select(Msg::Fixed)).contains(&Msg::Fixed));
}

#[test]
fn number_input_sends_the_next_value_within_its_range() {
    let node = |value: f64| number_input("n").value(value).on_value(Msg::Number);
    assert_eq!(clicks(node(3.0)), [Msg::Number(2.0), Msg::Number(4.0)]);
    assert_eq!(clicks(node(0.0)), [Msg::Number(1.0)]);
    let fine = node(0.2).step(0.1).max(0.25);
    assert_eq!(clicks(fine), [Msg::Number(0.1), Msg::Number(0.25)]);
    let bad_step = node(3.0).step(f64::NAN);
    assert_eq!(clicks(bad_step), [Msg::Number(2.0), Msg::Number(4.0)]);
    assert_eq!(clicks(node(3.0).disabled(true)), []);
    assert_eq!(
        clicks(number_input("n").value(3.0).on_change(Msg::Fixed)),
        [Msg::Fixed, Msg::Fixed]
    );
    // Rounding noise goes, large values stay.
    let sum = clicks(number_input("n").value(0.1).step(0.2).on_value(Msg::Number));
    assert_eq!(sum, [Msg::Number(0.0), Msg::Number(0.3)]);
    let tiny = number_input("n").value(0.0).max(1.0).step(1.5e-10);
    let tiny = clicks(tiny.on_value(Msg::Number));
    assert_eq!(tiny, [Msg::Number(1.5e-10)]);
    let big = number_input("n").value(1e300).max(1e301).step(1e299);
    assert_eq!(clicks(big.on_value(Msg::Number))[1], Msg::Number(1.1e300));
}

#[test]
fn rating_sends_the_clicked_star() {
    let stars = |n: u32| Msg::Number(f64::from(n));
    let node = || {
        rating("r")
            .value(2)
            .max(3)
            .on_value(|n| Msg::Number(n.into()))
    };
    assert_eq!(clicks(node()), [stars(1), stars(2), stars(3)]);
    assert_eq!(clicks(node().on_change(Msg::Fixed)).len(), 3);
    assert_eq!(clicks(node().readonly(true)), []);
    let fixed = rating("r").on_change(Msg::Fixed);
    assert_eq!(clicks(fixed), [Msg::Fixed]);
}

#[test]
fn time_picker_steps_wrap_and_send_both_parts() {
    let time = |h: u32, m: u32| Msg::Pair(h.into(), m.into());
    let node = time_picker("t")
        .hour(23)
        .minute(0)
        .on_value(|h, m| Msg::Pair(h.into(), m.into()))
        .on_toggle(Msg::Toggle);
    let sent = clicks(node.open(true));
    assert_eq!(sent.len(), 6);
    for expected in [time(0, 0), time(22, 0), time(23, 1), time(23, 59)] {
        assert_eq!(sent.iter().filter(|m| **m == expected).count(), 1);
    }
    let count = |m: &Msg| sent.iter().filter(|s| *s == m).count();
    assert_eq!(count(&Msg::Toggle), 2);
    let closed = time_picker("t").on_toggle(Msg::Toggle);
    assert_eq!(clicks(closed), [Msg::Toggle]);
    let fixed = time_picker("t").open(true).on_change(Msg::Fixed);
    assert_eq!(clicks(fixed), vec![Msg::Fixed; 4]);
}

#[test]
fn tag_input_sends_the_tags_that_are_left() {
    let node = || tag_input("t").tags(vec!["a", "b", "a"]);
    let sent = clicks(node().on_value(list).on_remove(Msg::Fixed));
    for left in [["b", "a"], ["a", "a"], ["a", "b"]] {
        assert!(sent.contains(&Msg::List(strings(&left))), "{left:?}");
    }
    assert!(!sent.contains(&Msg::Fixed));
}

#[test]
fn transfer_selects_and_moves_enabled_items() {
    let state = |s: &[&str], t: &[&str], ss: &[&str], ts: &[&str]| {
        Msg::Transfer(TransferState {
            source: strings(s),
            target: strings(t),
            source_selected: strings(ss),
            target_selected: strings(ts),
        })
    };
    let node = || {
        transfer("x")
            .source_item(transfer_item("A", "a"))
            .source_item(transfer_item("B", "b"))
            .source_item(transfer_item("Off", "off").disabled(true))
            .target_item(transfer_item("C", "c"))
            .source_selected(strings(&["b", "off"]))
    };
    let sent = clicks(node().on_value(|s| Msg::Transfer(s.clone())));
    let expected = [
        state(&["a", "b", "off"], &["c"], &["b", "off", "a"], &[]),
        state(&["a", "b", "off"], &["c"], &["off"], &[]),
        state(&["a", "b", "off"], &["c"], &["b", "off"], &["c"]),
        // The disabled item stays, still selected.
        state(&["a", "off"], &["c", "b"], &["off"], &[]),
    ];
    assert_eq!(sent.len(), expected.len(), "{sent:?}");
    for message in &expected {
        assert!(sent.contains(message), "{message:?} in {sent:?}");
    }
    assert_eq!(clicks(node().on_change(Msg::Fixed)), [Msg::Fixed]);
    let back = node()
        .target_selected(strings(&["c"]))
        .source_selected(vec![])
        .on_value(|s| Msg::Transfer(s.clone()));
    assert!(clicks(back).contains(&state(&["a", "b", "off", "c"], &[], &[], &[])));
}

/// Press at `path[0]`, then move along the rest. The track is 400 px wide, so
/// 0 to 1 spans x 8 to 392.
fn drag(node: impl Into<WidgetNode<Msg>>, path: &[f32]) -> Vec<Msg> {
    let hits = registry(node.into());
    let mut detector = ClickDetector::new();
    let at = |ratio: f32| Point::new(8.0 + 384.0 * ratio, 10.0);
    let mut sent = hits
        .handle_pointer_button(&mut detector, 0, true, at(path[0]), 0.0)
        .messages;
    for ratio in &path[1..] {
        sent.extend(hits.handle_pointer_move(&mut detector, at(*ratio)).messages);
    }
    sent
}

#[test]
fn slider_sends_the_stepped_value_under_the_pointer() {
    let node = || {
        slider("s")
            .min(-10.0)
            .max(10.0)
            .step(5.0)
            .on_value(|v| Msg::Number(v.into()))
    };
    assert_eq!(
        drag(node(), &[0.0, 0.3, 0.76, 1.4, -1.0]),
        [-10.0, -5.0, 5.0, 10.0, -10.0].map(Msg::Number)
    );
    let one = slider("s").min(50.0).max(50.0);
    let one = one.on_value(|v| Msg::Number(v.into()));
    assert_eq!(drag(one, &[1.0]), [Msg::Number(50.0)]);
    // The old message still belongs to a click.
    assert_eq!(drag(slider("s").on_change(Msg::Fixed), &[0.5]), []);
    assert_eq!(clicks(slider("s").on_change(Msg::Fixed)), [Msg::Fixed]);
}

#[test]
fn range_slider_moves_the_grabbed_thumb_up_to_the_other() {
    let node = |low, high| {
        range_slider("r")
            .low_value(low)
            .high_value(high)
            .step(10.0)
            .on_value(Msg::Pair)
    };
    let pair = Msg::Pair;
    // A press moves the nearest thumb.
    assert_eq!(drag(node(20.0, 70.0), &[0.31]), [pair(30.0, 70.0)]);
    assert_eq!(drag(node(20.0, 70.0), &[0.9]), [pair(20.0, 90.0)]);
    // A long move keeps the thumb it started with and stops at the other.
    assert_eq!(drag(node(20.0, 70.0), &[0.2, 0.6])[1], pair(60.0, 70.0));
    assert_eq!(drag(node(20.0, 70.0), &[0.2, 0.9])[1], pair(70.0, 70.0));
    assert_eq!(drag(node(20.0, 70.0), &[0.7, 0.0])[1], pair(20.0, 20.0));
    // Slowly past the other thumb it stays stopped, until the pointer comes
    // back; several moves before the next frame keep the thumb too.
    let slow = drag(node(20.0, 70.0), &[0.2, 0.5, 0.68, 0.73, 0.9, 0.6]);
    let low = |v| pair(v, 70.0);
    assert_eq!(slow, [20.0, 50.0, 70.0, 70.0, 70.0, 60.0].map(low));
    let down = drag(node(20.0, 70.0), &[0.7, 0.22, 0.17, 0.4]);
    assert_eq!(down, [70.0, 20.0, 20.0, 40.0].map(|v| pair(20.0, v)));
    // Two thumbs in one place part in the direction of the pointer.
    assert_eq!(drag(node(50.0, 50.0), &[0.5, 0.8])[1], pair(50.0, 80.0));
    assert_eq!(drag(node(50.0, 50.0), &[0.5, 0.2])[1], pair(20.0, 50.0));
    assert_eq!(drag(node(20.0, 70.0).disabled(true), &[0.2, 0.6]), []);
}
