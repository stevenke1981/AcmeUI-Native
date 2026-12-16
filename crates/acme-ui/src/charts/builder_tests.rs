//! Builder contract tests for every chart (checklist E5).
//!
//! These tests only build widget trees and convert them to layout nodes. They
//! never shape text, compute layout or paint, so they need no font and no GPU.
//! Painting is covered by `vector_tests`, `fidelity_tests` and `contrast_tests`.

use super::*;
use crate::WidgetNode;
use acmeui_core::NodeId;
use acmeui_layout::{LayoutKind, LayoutNode, Length};
use acmeui_theme::{Theme, ThemeColor};

type Node = WidgetNode<()>;

/// Slice colours do not affect structure; any theme colour will do.
fn ink() -> ThemeColor {
    Theme::light().colors.primary
}

/// Every widget key in the tree, depth first.
fn keys(node: &Node) -> Vec<String> {
    let mut out = Vec::new();
    collect_keys(node, &mut out);
    out
}

fn collect_keys(node: &Node, out: &mut Vec<String>) {
    if let Some(key) = node.key() {
        out.push(key.as_str().to_owned());
    }
    for child in node.children() {
        collect_keys(child, out);
    }
}

fn layout(node: &Node) -> LayoutNode {
    node.to_layout(NodeId::new(1))
}

fn bar(id: &str) -> Node {
    bar_chart(id)
        .bar(BarEntry::new("Q1", 40.))
        .bar(BarEntry::new("Q2", 80.))
        .build()
}

fn line(id: &str) -> Node {
    line_chart(id)
        .point(ChartPoint::new("Mon", 1.))
        .point(ChartPoint::new("Tue", 3.))
        .build()
}

fn area(id: &str) -> Node {
    area_chart(id)
        .point(ChartPoint::new("Mon", 1.))
        .point(ChartPoint::new("Tue", -2.))
        .build()
}

fn gauge_node(id: &str) -> Node {
    gauge(id).value(40.).label("CPU").build()
}

/// ROADMAP 218: the gauge is a column as wide as its size: a dial canvas
/// only as tall as the arc, the value at 18 px, then the label in the muted token. With
/// no label the column ends at the value.
#[test]
fn the_gauge_is_a_dial_over_its_value() {
    let node = gauge_node("c");
    let WidgetNode::Column(col) = &node else {
        panic!("expected a Column");
    };
    assert_eq!(keys(&node), ["c_chart", "c_gauge"]);
    assert_eq!(col.style.align_items, Some(crate::AlignItems::Center));
    assert_eq!(col.style.width, Some(crate::Length::Px(120.)));
    let [
        WidgetNode::Canvas(dial),
        WidgetNode::Label(value),
        WidgetNode::Label(caption),
    ] = node.children()
    else {
        panic!("expected dial, value and label: {:?}", node.children());
    };
    assert_eq!((dial.width, dial.height), (Some(120.), Some(63.)));
    assert_eq!(dial.accessible_label.as_deref(), Some("CPU: 40%"));
    assert!(dial.on_click.is_none());
    assert_eq!((value.text.as_str(), value.font_size), ("40%", Some(18.)));
    assert_eq!(caption.text, "CPU");
    assert_eq!(
        caption.style.text_color,
        Some(acmeui_widgets::style::ColorToken::MutedForeground)
    );

    let bare: Node = gauge("e").build();
    assert_eq!(keys(&bare), ["e_chart", "e_gauge"]);
    assert_eq!(bare.children().len(), 2);
}

fn scatter(id: &str) -> Node {
    scatter_chart(id)
        .point(ScatterPoint::new("a", 1., 2.))
        .point(ScatterPoint::new("b", 3., 4.))
        .build()
}

fn spark(id: &str) -> Node {
    sparkline(id).value(1.).value(4.).value(2.).build()
}

fn pie(id: &str) -> Node {
    pie_chart(id)
        .slice(PieSlice::new("Sales", 40., ink()))
        .slice(PieSlice::new("Ops", 0., ink()))
        .slice(PieSlice::new("Support", 15., ink()))
        .build()
}

fn donut(id: &str) -> Node {
    donut_chart(id)
        .center_label("55")
        .slice(DonutSlice::new("Ok", 50., ink()))
        .slice(DonutSlice::new("Error", 5., ink()))
        .build()
}

type Build = fn(&str) -> Node;

/// Every painted chart, built from an id.
const PAINTED: &[(&str, Build)] = &[
    ("bar", bar),
    ("line", line),
    ("area", area),
    ("gauge", gauge_node),
    ("scatter", scatter),
    ("sparkline", spark),
    ("pie", pie),
    ("donut", donut),
];

#[test]
fn painted_chart_builders_keep_documented_defaults() {
    let b = bar_chart::<()>("b");
    assert_eq!(
        (b.id.as_str(), b.width, b.height, b.max_value),
        ("b", 320., 200., 100.)
    );
    assert!(b.bars.is_empty());

    let l = line_chart::<()>("l");
    assert_eq!((l.width, l.height, l.show_dots), (320., 200., true));
    assert!(l.data.is_empty());

    let a = area_chart::<()>("a");
    assert_eq!(a.height, 200.);
    assert!(a.data.is_empty());

    let p = pie_chart::<()>("p");
    assert_eq!(p.size, 180.);
    assert!(p.slices.is_empty());

    let d = donut_chart::<()>("d");
    assert_eq!(
        (d.size, d.thickness, d.center_label.as_deref()),
        (180., 40., None)
    );
    assert!(d.slices.is_empty());

    let g = gauge::<()>("g");
    assert_eq!(
        (g.value, g.size, g.label.as_str(), g.max),
        (0., 120., "", 100.)
    );

    let s = scatter_chart::<()>("s");
    assert_eq!((s.width, s.height, s.show_grid), (300., 200., true));
    assert!(s.points.is_empty());

    let k = sparkline::<()>("k");
    assert_eq!((k.width, k.height), (120., 24.));
    assert!(k.data.is_empty());
}

#[test]
fn canvas_charts_are_keyed_fixed_size_leaves() {
    // ROADMAP 218: the gauge is a column; see `the_gauge_is_a_dial_over_its_value`.
    let cases: [(Node, &str, f32, f32); 5] = [
        (bar("c"), "c_chart", 320., 200.),
        (line("c"), "c_chart", 320., 200.),
        (area("c"), "c_chart", 320., 200.),
        (scatter("c"), "c_scatter", 300., 200.),
        (spark("c"), "c_sparkline", 120., 24.),
    ];
    for (node, key, width, height) in cases {
        let WidgetNode::Canvas(canvas) = &node else {
            panic!("{key}: expected a Canvas");
        };
        assert_eq!(keys(&node), [key]);
        assert_eq!(
            (canvas.width, canvas.height),
            (Some(width), Some(height)),
            "{key}"
        );
        assert!(
            canvas
                .accessible_label
                .as_deref()
                .is_some_and(|l| !l.is_empty()),
            "{key}"
        );
        assert!(
            canvas.on_click.is_none(),
            "{key}: charts are non-interactive"
        );

        let layout = layout(&node);
        assert_eq!(layout.style.kind, LayoutKind::Leaf, "{key}");
        assert_eq!(
            (layout.style.width, layout.style.height),
            (Length::Px(width), Length::Px(height)),
            "{key}"
        );
        assert!(layout.children.is_empty(), "{key}");
    }
}

#[test]
fn canvas_charts_follow_size_setters() {
    let node: Node = bar_chart("s").width(200.).height(90.).build();
    let WidgetNode::Canvas(c) = &node else {
        panic!("bar")
    };
    assert_eq!((c.width, c.height), (Some(200.), Some(90.)));

    let node: Node = area_chart("s").height(64.).build();
    let WidgetNode::Canvas(c) = &node else {
        panic!("area")
    };
    assert_eq!((c.width, c.height), (Some(320.), Some(64.)));

    let node: Node = gauge("s").size(80.).build();
    let WidgetNode::Canvas(c) = &node.children()[0] else {
        panic!("gauge")
    };
    assert_eq!((c.width, c.height), (Some(80.), Some(44.)));

    let node: Node = sparkline("s").width(60.).height(12.).build();
    let WidgetNode::Canvas(c) = &node else {
        panic!("sparkline")
    };
    assert_eq!((c.width, c.height), (Some(60.), Some(12.)));
}

/// The legend keeps one two-label row per slice, including zero-weight ones.
fn assert_legend(legend: &Node, id: &str, slices: usize) {
    assert!(
        matches!(legend, WidgetNode::Column(_)),
        "{id}: legend is a Column"
    );
    assert_eq!(
        legend.key().map(|k| k.as_str()),
        Some(&*format!("{id}_legend"))
    );
    assert_eq!(legend.children().len(), slices, "{id}: one row per slice");
    for row in legend.children() {
        assert!(matches!(row, WidgetNode::Row(_)));
        assert_eq!(row.children().len(), 2, "{id}: swatch and text");
    }
}

#[test]
fn pie_is_a_column_of_plot_and_legend() {
    let node = pie("p");
    assert!(matches!(node, WidgetNode::Column(_)));
    assert_eq!(keys(&node), ["p_chart", "p_plot", "p_legend"]);
    let [plot, legend] = node.children() else {
        panic!("pie has plot and legend")
    };
    let WidgetNode::Canvas(plot) = plot else {
        panic!("pie plot is a Canvas")
    };
    assert_eq!((plot.width, plot.height), (Some(180.), Some(180.)));
    assert_legend(legend, "p", 3);

    let layout = layout(&node);
    assert_eq!(layout.style.kind, LayoutKind::Column);
    assert_eq!(layout.children.len(), 2);
    assert_eq!(layout.children[0].style.kind, LayoutKind::Leaf);
    assert_eq!(layout.children[1].children.len(), 3);
}

#[test]
fn donut_stacks_the_center_label_over_the_ring() {
    let node = donut("d");
    assert!(matches!(node, WidgetNode::Column(_)));
    assert_eq!(keys(&node), ["d_chart", "d_plot", "d_legend"]);
    let [ring, legend] = node.children() else {
        panic!("donut has ring stack and legend")
    };
    assert!(matches!(ring, WidgetNode::Stack(_)));
    let [plot, center] = ring.children() else {
        panic!("ring stack holds the plot and the center column")
    };
    assert!(matches!(plot, WidgetNode::Canvas(_)));
    assert!(matches!(center, WidgetNode::Column(_)));
    assert_legend(legend, "d", 2);

    let layout = layout(&node);
    assert_eq!(layout.style.kind, LayoutKind::Column);
    let ring = &layout.children[0];
    assert_eq!(ring.style.kind, LayoutKind::Stack);
    assert_eq!(
        (ring.style.width, ring.style.height),
        (Length::Px(180.), Length::Px(180.))
    );
    assert_eq!(ring.children.len(), 2);
}

#[test]
fn empty_charts_still_build_their_keyed_structure() {
    let pie: Node = pie_chart("p").build();
    assert_eq!(keys(&pie), ["p_chart", "p_plot", "p_legend"]);
    assert_legend(&pie.children()[1], "p", 0);

    let donut: Node = donut_chart("d").build();
    assert_eq!(keys(&donut), ["d_chart", "d_plot", "d_legend"]);
    assert_legend(&donut.children()[1], "d", 0);

    for node in [
        bar_chart::<()>("e").build(),
        line_chart("e").build(),
        area_chart("e").build(),
        scatter_chart("e").build(),
        sparkline("e").build(),
    ] {
        assert!(matches!(node, WidgetNode::Canvas(_)));
        assert_eq!(keys(&node).len(), 1);
        assert_eq!(layout(&node).style.kind, LayoutKind::Leaf);
    }
}

#[test]
fn chart_keys_are_stable_unique_and_derived_from_the_id() {
    for (name, build) in PAINTED {
        let first = keys(&build("sales"));
        assert!(!first.is_empty(), "{name}: has keys");
        assert_eq!(first, keys(&build("sales")), "{name}: same id, same keys");

        let mut unique = first.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), first.len(), "{name}: keys are unique");

        for key in &first {
            assert!(
                key.starts_with("sales_"),
                "{name}: {key} uses the id prefix"
            );
        }
        let renamed: Vec<_> = first
            .iter()
            .map(|k| k.replacen("sales_", "costs_", 1))
            .collect();
        assert_eq!(keys(&build("costs")), renamed, "{name}: keys follow the id");
    }
}

#[test]
fn chart_keys_do_not_depend_on_data() {
    let few: Node = line_chart("t").point(ChartPoint::new("a", 1.)).build();
    let many: Node = (0..50)
        .fold(line_chart("t"), |b, i| {
            b.point(ChartPoint::new(i.to_string(), i as f32))
        })
        .build();
    assert_eq!(keys(&few), keys(&many));

    let one: Node = pie_chart("t").slice(PieSlice::new("a", 1., ink())).build();
    assert_eq!(keys(&one), keys(&pie("t")));
}

#[test]
fn placeholder_charts_render_a_keyless_card_with_only_the_title() {
    let stubs: [(Node, &str); 12] = [
        (box_plot("Box"), "Box"),
        (bubble_chart("Bubble"), "Bubble"),
        (candlestick_chart("Candle"), "Candle"),
        (funnel_chart("Funnel"), "Funnel"),
        (heatmap("Heat"), "Heat"),
        (histogram("Histo"), "Histo"),
        (parallel_coordinates("Parallel"), "Parallel"),
        (radar_chart("Radar"), "Radar"),
        (radial_bar("Radial"), "Radial"),
        (timeline_chart("Timeline"), "Timeline"),
        (treemap("Tree"), "Tree"),
        (waterfall("Water"), "Water"),
    ];
    for (node, title) in stubs {
        assert!(matches!(node, WidgetNode::Card(_)), "{title}: a Card");
        // Stubs take no id, so their identity is positional.
        assert!(keys(&node).is_empty(), "{title}: no keys");
        let [WidgetNode::Label(label)] = node.children() else {
            panic!("{title}: one Label child");
        };
        assert_eq!(label.text, title);
        assert_eq!(layout(&node).children.len(), 1, "{title}");
    }
}
