//! ROADMAP 134: the line and bar chart data API — named series over
//! categories, negative values, missing values, a fixed scale and the
//! accessible summary.

use super::series::{Domain, axis_value};
use super::*;
use crate::WidgetNode;
use acmeui_core::{Color, DrawCommand, Logical, Painter, Point, Rect};
use acmeui_theme::Theme;
use acmeui_widgets::painter_bridge::theme_color;

type Node = WidgetNode<()>;

const W: f32 = 320.0;
const H: f32 = 200.0;

fn paint(node: &Node) -> Vec<DrawCommand> {
    let WidgetNode::Canvas(c) = node else {
        panic!("expected Canvas")
    };
    let mut painter = Painter::new();
    c.paint_into(&mut painter, Rect::new(0.0, 0.0, W, H), &Theme::light());
    painter.finish().commands().to_vec()
}

fn label(node: &Node) -> String {
    let WidgetNode::Canvas(c) = node else {
        panic!("expected Canvas")
    };
    c.accessible_label.clone().expect("a label")
}

fn color(token: fn(&Theme) -> acmeui_theme::ThemeColor) -> Color {
    theme_color(token(&Theme::light()))
}

/// Line meshes, as (colour, every vertex).
fn lines(commands: &[DrawCommand]) -> Vec<(Color, Vec<Point<Logical>>)> {
    commands
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Mesh { triangles, color } => {
                Some((*color, triangles.iter().flatten().copied().collect()))
            }
            _ => None,
        })
        .collect()
}

/// Filled quads of `color`, as rects.
fn quads_of(commands: &[DrawCommand], color: Color) -> Vec<Rect<Logical>> {
    commands
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Quad(q) if q.color == color && q.border_width == 0.0 => Some(q.rect),
            _ => None,
        })
        .collect()
}

/// Horizontal border lines, as their y.
fn horizontal_rules(commands: &[DrawCommand]) -> Vec<f32> {
    let border = color(|t| t.colors.border);
    commands
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Quad(q)
                if q.color == border
                    && q.rect.size.height.get() <= 1.0
                    && q.rect.size.width.get() > 100.0 =>
            {
                Some(q.rect.origin.y.get() + q.rect.size.height.get() * 0.5)
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_domain_fits_the_data_from_zero_or_takes_a_fixed_range() {
    let fit = |values: &[f32], top, range| Domain::fit(values.iter().copied(), top, range);
    assert_eq!(fit(&[3.0, 9.0], None, None), Domain { min: 0.0, max: 9.0 });
    assert_eq!(
        fit(&[0.2], None, None),
        Domain { min: 0.0, max: 1.0 },
        "at least 1"
    );
    assert_eq!(
        fit(&[-4.0, 6.0], None, None),
        Domain {
            min: -4.0,
            max: 6.0
        }
    );
    assert_eq!(
        fit(&[f32::NAN, 5.0, f32::INFINITY], None, None),
        Domain { min: 0.0, max: 5.0 }
    );
    assert_eq!(
        fit(&[250.0], Some(100.0), None),
        Domain {
            min: 0.0,
            max: 100.0
        },
        "bar top"
    );
    assert_eq!(
        fit(&[5.0], None, Some((-10.0, 10.0))),
        Domain {
            min: -10.0,
            max: 10.0
        }
    );
    for bad in [(5.0, 5.0), (9.0, 1.0), (f32::NAN, 1.0)] {
        assert_eq!(
            fit(&[3.0], None, Some(bad)),
            Domain { min: 0.0, max: 3.0 },
            "{bad:?} ignored"
        );
    }
    let d = Domain {
        min: -10.0,
        max: 30.0,
    };
    assert_eq!(
        (d.ratio(-10.0), d.ratio(0.0), d.ratio(30.0), d.ratio(99.0)),
        (0.0, 0.25, 1.0, 1.0)
    );
}

#[test]
fn line_series_draw_one_line_each_in_palette_order() {
    let node: Node = line_chart("l")
        .categories(["Mon", "Tue", "Wed", "Thu"])
        .series(ChartSeries::new("Revenue", [10.0, 30.0, 20.0, 40.0]))
        .series(ChartSeries::new("Cost", [5.0, 8.0, 12.0, 9.0]))
        .series(ChartSeries::new("Refunds", [1.0, 2.0, 1.0, 3.0]))
        .show_dots(false)
        .build();
    let colors: Vec<Color> = lines(&paint(&node)).iter().map(|(c, _)| *c).collect();
    assert_eq!(
        colors,
        [
            color(|t| t.colors.primary),
            color(|t| t.colors.success),
            color(|t| t.colors.info)
        ]
    );
    assert_eq!(
        label(&node),
        "Line chart, 3 series over 4 categories: Revenue 10 to 40; Cost 5 to 12; Refunds 1 to 3"
    );
}

#[test]
fn a_missing_value_breaks_the_line_and_draws_no_dot() {
    let primary = color(|t| t.colors.primary);
    let node: Node = line_chart("l")
        .series(ChartSeries::new("", [1.0, 2.0, f32::NAN, 3.0, 4.0]))
        .build();
    let commands = paint(&node);
    let meshes = lines(&commands);
    assert_eq!(meshes.len(), 2, "two runs either side of the gap");
    // Four outer dots of 8 px in the series colour, none for the gap.
    let dots = quads_of(&commands, primary)
        .into_iter()
        .filter(|r| r.size.width.get() == 8.0)
        .count();
    assert_eq!(dots, 4);
    // The gap's x (the middle category) is not crossed by either run.
    let mid = W * 0.5;
    for (_, vertices) in &meshes {
        let (lo, hi) = vertices.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
            (lo.min(p.x.get()), hi.max(p.x.get()))
        });
        assert!(
            hi < mid - 10.0 || lo > mid + 10.0,
            "run {lo}..{hi} spans the gap"
        );
    }
    assert_eq!(label(&node), "Line chart, 5 points: 1 to 4 (1 missing)");

    // Without dots, a lone value between gaps still draws a small dot.
    let lone: Node = line_chart("l")
        .series(ChartSeries::new("", [f32::NAN, 2.0, f32::NAN]))
        .show_dots(false)
        .build();
    let commands = paint(&lone);
    assert!(lines(&commands).is_empty());
    assert_eq!(quads_of(&commands, primary).len(), 1, "the lone value");
}

#[test]
fn negative_line_values_fall_below_a_zero_line() {
    let node: Node = line_chart("l")
        .points([ChartPoint::new("a", -20.0), ChartPoint::new("b", 60.0)])
        .show_dots(false)
        .build();
    let commands = paint(&node);
    let rules = horizontal_rules(&commands);
    // Domain -20..60: zero is a quarter of the way up the plot.
    let pad = Theme::light().spacing.px3;
    let (top, bottom) = (pad, H - pad);
    let zero = bottom - 0.25 * (bottom - top);
    assert!(
        rules.iter().any(|y| (y - zero).abs() < 0.6),
        "a zero rule at {zero}, got {rules:?}"
    );
    let (_, vertices) = &lines(&commands)[0];
    let lowest = vertices.iter().map(|p| p.y.get()).fold(f32::MIN, f32::max);
    assert!(lowest > zero + 10.0, "the negative point is below zero");
}

#[test]
fn a_fixed_value_range_sets_the_line_scale() {
    let top_of = |node: &Node| {
        let (_, vertices) = &lines(&paint(node))[0];
        vertices.iter().map(|p| p.y.get()).fold(f32::MAX, f32::min)
    };
    let fitted: Node = line_chart("l")
        .series(ChartSeries::new("", [10.0, 50.0]))
        .show_dots(false)
        .build();
    let fixed: Node = line_chart("l")
        .series(ChartSeries::new("", [10.0, 50.0]))
        .value_range(0.0, 100.0)
        .show_dots(false)
        .build();
    assert!(
        top_of(&fixed) > top_of(&fitted) + 40.0,
        "50 of 100 sits lower than 50 of 50"
    );
}

#[test]
fn bar_series_group_by_category_and_colour_by_series() {
    let node: Node = bar_chart("b")
        .categories(["Q1", "Q2", "Q3"])
        .series(ChartSeries::new("North", [40.0, 60.0, 80.0]))
        .series(ChartSeries::new("South", [30.0, f32::NAN, 50.0]))
        .build();
    let commands = paint(&node);
    let north = quads_of(&commands, color(|t| t.colors.primary));
    let south = quads_of(&commands, color(|t| t.colors.success));
    assert_eq!(north.len(), 3);
    assert_eq!(south.len(), 2, "the missing value draws no bar");
    // In each group the second series sits right beside the first.
    for (n, s) in [(north[0], south[0]), (north[2], south[1])] {
        let n_right = n.origin.x.get() + n.size.width.get();
        assert!(
            (s.origin.x.get() - n_right).abs() < 0.01,
            "{n:?} then {s:?}"
        );
    }
    // 80 of 100 is twice as tall as 40.
    let ratio = north[2].size.height.get() / north[0].size.height.get();
    assert!((ratio - 2.0).abs() < 0.01, "{ratio}");
    assert_eq!(
        label(&node),
        "Bar chart, 2 series over 3 categories: North 40 to 80; South 30 to 50"
    );
}

#[test]
fn negative_bars_hang_below_the_zero_baseline() {
    let node: Node = bar_chart("b")
        .bars([BarEntry::new("Gain", 50.0), BarEntry::new("Loss", -50.0)])
        .build();
    let commands = paint(&node);
    let rules = horizontal_rules(&commands);
    assert_eq!(rules.len(), 1, "one baseline");
    let zero = rules[0];
    let gain = quads_of(&commands, color(|t| t.colors.primary))[0];
    let loss = quads_of(&commands, color(|t| t.colors.success))[0];
    let gain_bottom = gain.origin.y.get() + gain.size.height.get();
    assert!((gain_bottom - zero).abs() < 0.6, "the gain stands on zero");
    assert!(
        (loss.origin.y.get() - zero).abs() < 0.6,
        "the loss hangs from zero"
    );
    // A gain and a loss of the same size are the same height.
    assert!((gain.size.height.get() - loss.size.height.get()).abs() < 0.01);
    assert_eq!(label(&node), "Bar chart, 2 bars: -50 to 50");
}

#[test]
fn bulk_data_matches_entries_added_one_at_a_time() {
    let one: Node = bar_chart("b")
        .bar(BarEntry::new("a", 10.0))
        .bar(BarEntry::new("b", 20.0))
        .build();
    let bulk: Node = bar_chart("b")
        .bars([BarEntry::new("a", 10.0), BarEntry::new("b", 20.0)])
        .build();
    assert_eq!(paint(&one), paint(&bulk));
    let one: Node = line_chart("l")
        .point(ChartPoint::new("a", 1.0))
        .point(ChartPoint::new("b", 2.0))
        .build();
    let bulk: Node = line_chart("l")
        .points([ChartPoint::new("a", 1.0), ChartPoint::new("b", 2.0)])
        .build();
    assert_eq!(paint(&one), paint(&bulk));
    // A named series of the same values draws the same marks.
    let series: Node = line_chart("l")
        .categories(["a", "b"])
        .series(ChartSeries::new("", [1.0, 2.0]))
        .build();
    assert_eq!(paint(&one), paint(&series));
}

#[test]
fn points_lead_and_name_the_categories_for_extra_series() {
    let node: Node = line_chart("l")
        .points([ChartPoint::new("Jan", 3.0), ChartPoint::new("Feb", 4.0)])
        .series(ChartSeries::new("Target", [5.0, 5.0, 6.0]))
        .build();
    assert_eq!(
        label(&node),
        "Line chart, 2 series over 3 categories: Series 1 3 to 4; Target 5 to 6"
    );
    let empty: Node = line_chart("l").build();
    assert_eq!(label(&empty), "Line chart, no data");
    let blank: Node = bar_chart("b")
        .series(ChartSeries::new("Only", [f32::NAN]))
        .build();
    assert_eq!(
        label(&blank),
        "Bar chart, 1 series over 1 category: Only no values"
    );
}

// ---------------------------------------------------------------------------
// ROADMAP 138: axis labels and legends
// ---------------------------------------------------------------------------

/// Every node of `node` with its laid-out rect, in tree order.
fn laid_out(node: &Node) -> Vec<(&Node, acmeui_layout::LayoutRect)> {
    use acmeui_core::NodeId;
    let ctx = acmeui_layout::WidgetLayoutContext {
        body_font_size: 16.0,
        body_line_height: 22.0,
        label_font_size: 14.0,
        control_height: 32.0,
        scale_factor: 1.0,
    };
    let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
    let mut fonts = acmeui_text::FontSystem::new();
    let snapshot = acmeui_layout::LayoutEngine::new()
        .compute_with_text(&layout, (900.0, 700.0), &mut fonts, 1.0)
        .unwrap();
    fn walk<'a>(
        n: &'a Node,
        l: &acmeui_layout::LayoutNode,
        snap: &acmeui_layout::LayoutSnapshot,
        out: &mut Vec<(&'a Node, acmeui_layout::LayoutRect)>,
    ) {
        out.push((n, *snap.get(l.id).expect("laid out")));
        for (c, lc) in n.children().iter().zip(&l.children) {
            walk(c, lc, snap, out);
        }
    }
    let mut out = Vec::new();
    walk(node, &layout, &snapshot, &mut out);
    out
}

fn label_centres(nodes: &[(&Node, acmeui_layout::LayoutRect)], texts: &[&str]) -> Vec<f32> {
    texts
        .iter()
        .map(|t| {
            let (_, r) = nodes
                .iter()
                .find(|(n, _)| matches!(n, WidgetNode::Label(l) if l.text == *t))
                .unwrap_or_else(|| panic!("label {t}"));
            r.x + r.width * 0.5
        })
        .collect()
}

/// Paint the chart's canvas in its laid-out rect.
fn paint_in_place(nodes: &[(&Node, acmeui_layout::LayoutRect)]) -> Vec<DrawCommand> {
    let (canvas, r) = nodes
        .iter()
        .find(|(n, _)| matches!(n, WidgetNode::Canvas(c) if c.accessible_label.is_some()))
        .expect("the plot canvas");
    let WidgetNode::Canvas(c) = canvas else {
        unreachable!()
    };
    let mut painter = Painter::new();
    c.paint_into(
        &mut painter,
        Rect::new(r.x, r.y, r.width, r.height),
        &Theme::light(),
    );
    painter.finish().commands().to_vec()
}

#[test]
fn axis_values_drop_trailing_zeros() {
    assert_eq!(
        [
            axis_value(100.0),
            axis_value(-12.5),
            axis_value(0.333),
            axis_value(-0.001)
        ],
        ["100", "-12.5", "0.33", "0"]
    );
}

#[test]
fn undecorated_charts_stay_a_single_canvas() {
    assert!(matches!(
        bar_chart::<()>("b").build(),
        WidgetNode::Canvas(_)
    ));
    assert!(matches!(
        line_chart::<()>("l").build(),
        WidgetNode::Canvas(_)
    ));
    let off: Node = bar_chart("b").axis_labels(false).legend(false).build();
    assert!(matches!(off, WidgetNode::Canvas(_)));
}

#[test]
fn decorated_charts_wrap_the_keyed_canvas_with_decorative_captions() {
    let node: Node = bar_chart("sales")
        .categories(["Q1", "Q2"])
        .series(ChartSeries::new("North", [40.0, 60.0]))
        .series(ChartSeries::new("South", [-10.0, 20.0]))
        .axis_labels(true)
        .legend(true)
        .build();
    assert!(matches!(&node, WidgetNode::Column(_)));
    assert_eq!(node.key().map(|k| k.as_str()), Some("sales"));
    let mut labels = Vec::new();
    let mut canvases = Vec::new();
    fn collect<'a>(n: &'a Node, labels: &mut Vec<(String, bool)>, canvases: &mut Vec<&'a Node>) {
        match n {
            WidgetNode::Label(l) => labels.push((l.text.clone(), l.decorative)),
            WidgetNode::Canvas(_) => canvases.push(n),
            _ => {}
        }
        for c in n.children() {
            collect(c, labels, canvases);
        }
    }
    collect(&node, &mut labels, &mut canvases);
    let texts: Vec<&str> = labels.iter().map(|(t, _)| t.as_str()).collect();
    // Value range (max, then min), categories, then the legend.
    // ROADMAP 144: ticks from -50 to 100 by 50, categories, then the legend.
    assert_eq!(
        texts,
        ["100", "50", "0", "-50", "Q1", "Q2", "North", "South"]
    );
    assert!(
        labels.iter().all(|(_, decorative)| *decorative),
        "{labels:?}"
    );
    // The plot keeps its key and summary; the swatches are decorative.
    let WidgetNode::Canvas(plot) = canvases[0] else {
        unreachable!()
    };
    assert_eq!(plot.id.as_ref().map(|k| k.as_str()), Some("sales_chart"));
    assert!(
        plot.accessible_label
            .as_deref()
            .unwrap()
            .starts_with("Bar chart, 2 series")
    );
    assert!(
        canvases[1..]
            .iter()
            .all(|c| matches!(c, WidgetNode::Canvas(c) if c.decorative))
    );
    assert_eq!(canvases.len(), 3, "the plot and two swatches");
}

#[test]
fn category_labels_sit_under_their_bars_and_points() {
    let bars: Node = bar_chart("b")
        .bars([
            BarEntry::new("Mon", 30.0),
            BarEntry::new("Tue", 60.0),
            BarEntry::new("Wed", 90.0),
        ])
        .axis_labels(true)
        .build();
    let nodes = laid_out(&bars);
    let labels = label_centres(&nodes, &["Mon", "Tue", "Wed"]);
    let commands = paint_in_place(&nodes);
    let centres: Vec<f32> = (0..3)
        .map(|i| {
            let fill = theme_color(super::series::series_color(&Theme::light(), i));
            let r = quads_of(&commands, fill)[0];
            r.origin.x.get() + r.size.width.get() * 0.5
        })
        .collect();
    for (label, bar) in labels.iter().zip(&centres) {
        assert!((label - bar).abs() < 0.75, "label {label} vs bar {bar}");
    }

    let line: Node = line_chart("l")
        .points([
            ChartPoint::new("Mon", 30.0),
            ChartPoint::new("Tue", 60.0),
            ChartPoint::new("Wed", 90.0),
        ])
        .axis_labels(true)
        .build();
    let nodes = laid_out(&line);
    let labels = label_centres(&nodes, &["Mon", "Tue", "Wed"]);
    let commands = paint_in_place(&nodes);
    let dots: Vec<f32> = quads_of(&commands, color(|t| t.colors.primary))
        .iter()
        .filter(|r| r.size.width.get() == 8.0)
        .map(|r| r.origin.x.get() + 4.0)
        .collect();
    assert_eq!(dots.len(), 3);
    for (label, dot) in labels.iter().zip(&dots) {
        assert!((label - dot).abs() < 0.75, "label {label} vs point {dot}");
    }
}

/// ROADMAP 144: every value label centres on its gridline, and the
/// range snaps to ticks of 1, 2 or 5 times a power of ten.
#[test]
fn value_labels_centre_on_their_gridlines() {
    for node in [
        line_chart("l")
            .series(ChartSeries::new("", [-20.0, 60.0]))
            .height(180.0)
            .axis_labels(true)
            .build(),
        bar_chart("b")
            .bars([BarEntry::new("a", 47.0), BarEntry::new("b", 93.0)])
            .height(220.0)
            .axis_labels(true)
            .build(),
    ] {
        let node: Node = node;
        let nodes = laid_out(&node);
        let (_, plot) = nodes
            .iter()
            .find(|(n, _)| matches!(n, WidgetNode::Canvas(_)))
            .unwrap();
        let guide = color(|t| t.colors.border.with_alpha(0.45));
        let mut lines: Vec<f32> = quads_of(&paint_in_place(&nodes), guide)
            .iter()
            .map(|r| r.origin.y.get() + r.size.height.get() * 0.5)
            .collect();
        lines.sort_by(f32::total_cmp);
        let mut centres: Vec<(String, f32)> = nodes
            .iter()
            .filter_map(|(n, r)| match n {
                WidgetNode::Label(l) if r.x + r.width <= plot.x => {
                    Some((l.text.clone(), r.y + r.height * 0.5))
                }
                _ => None,
            })
            .collect();
        centres.sort_by(|a, b| a.1.total_cmp(&b.1));
        assert_eq!(lines.len(), centres.len(), "{centres:?} {lines:?}");
        for ((text, y), line) in centres.iter().zip(&lines) {
            assert!((y - line).abs() < 1.0, "{text} at {y}, gridline {line}");
        }
        let texts: Vec<&str> = centres.iter().map(|(t, _)| t.as_str()).collect();
        assert!(
            texts == ["60", "40", "20", "0", "-20"]
                || texts == ["100", "80", "60", "40", "20", "0"],
            "{texts:?}"
        );
    }
}

#[test]
fn nice_ticks_use_one_two_or_five_steps() {
    use super::series::nice_ticks;
    for ((min, max), (lo, hi), ticks) in [
        (
            (0.0, 93.0),
            (0.0, 100.0),
            vec![100.0, 80.0, 60.0, 40.0, 20.0, 0.0],
        ),
        (
            (-10.0, 60.0),
            (-20.0, 60.0),
            vec![60.0, 40.0, 20.0, 0.0, -20.0],
        ),
        ((24.0, 80.0), (20.0, 80.0), vec![80.0, 60.0, 40.0, 20.0]),
        ((0.0, 1.0), (0.0, 1.0), vec![1.0, 0.8, 0.6, 0.4, 0.2, 0.0]),
        ((5.0, 5.0), (5.0, 5.0), vec![5.0]),
    ] {
        let (domain, got) = nice_ticks(Domain { min, max });
        assert_eq!((domain.min, domain.max), (lo, hi), "{min}..{max}");
        assert_eq!(got.len(), ticks.len(), "{min}..{max}: {got:?}");
        for (g, t) in got.iter().zip(&ticks) {
            assert!((g - t).abs() < 1e-5, "{min}..{max}: {got:?}");
        }
    }
    // A flat range's one gridline is mid-height, not NaN.
    let flat = Domain { min: 5.0, max: 5.0 };
    assert_eq!(super::series::tick_fractions(flat, &[5.0]), [0.5]);
    // Opposite extremes keep their range rather than overflowing.
    let (wide, _) = nice_ticks(Domain {
        min: f32::MIN,
        max: f32::MAX,
    });
    assert!(wide.min.is_finite() && wide.max.is_finite());
}

#[test]
fn a_one_series_bar_legend_names_each_category_in_its_colour() {
    let node: Node = bar_chart("b")
        .bars([BarEntry::new("Q1", 1.0), BarEntry::new("Q2", 2.0)])
        .legend(true)
        .build();
    let mut texts = Vec::new();
    fn collect(n: &Node, out: &mut Vec<String>) {
        if let WidgetNode::Label(l) = n {
            out.push(l.text.clone());
        }
        for c in n.children() {
            collect(c, out);
        }
    }
    collect(&node, &mut texts);
    assert_eq!(texts, ["Q1", "Q2"], "a legend only, no axis labels");
    let line: Node = line_chart("l")
        .points([ChartPoint::new("a", 1.0)])
        .legend(true)
        .build();
    let mut texts = Vec::new();
    collect(&line, &mut texts);
    assert_eq!(texts, ["Series 1"]);
}

// ---------------------------------------------------------------------------
// ROADMAP 143: area and scatter axis labels
// ---------------------------------------------------------------------------

#[test]
fn area_points_sit_under_their_labels() {
    let node: Node = area_chart("a")
        .point(ChartPoint::new("Mon", 30.0))
        .point(ChartPoint::new("Tue", 60.0))
        .point(ChartPoint::new("Wed", 45.0))
        .axis_labels(true)
        .build();
    assert_eq!(node.key().map(|k| k.as_str()), Some("a"));
    let nodes = laid_out(&node);
    let labels = label_centres(&nodes, &["Mon", "Tue", "Wed"]);
    let fill = color(|t| t.colors.primary.with_alpha(0.3));
    let mut xs: Vec<f32> = paint_in_place(&nodes)
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Mesh {
                triangles, color, ..
            } if *color == fill => Some(triangles.clone()),
            _ => None,
        })
        .flatten()
        .flatten()
        .map(|p| p.x.get())
        .collect();
    xs.sort_by(f32::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    assert_eq!(xs.len(), 3, "{xs:?}");
    for (label, x) in labels.iter().zip(&xs) {
        assert!((label - x).abs() < 0.75, "label {label} vs point {x}");
    }
    let texts: Vec<_> = nodes
        .iter()
        .filter_map(|(n, _)| match n {
            WidgetNode::Label(l) => Some(l.text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["60", "40", "20", "0", "Mon", "Tue", "Wed"]);
}

#[test]
fn scatter_ranges_sit_at_the_plot_edges() {
    let node: Node = scatter_chart("s")
        .point(ScatterPoint::new("a", -2.0, 10.0))
        .point(ScatterPoint::new("b", 8.0, 40.0))
        .axis_labels(true)
        .build();
    assert_eq!(node.key().map(|k| k.as_str()), Some("s"));
    let nodes = laid_out(&node);
    let find = |t: &str| {
        nodes
            .iter()
            .find(|(n, _)| matches!(n, WidgetNode::Label(l) if l.text == t))
            .map(|(_, r)| *r)
            .unwrap_or_else(|| panic!("label {t}"))
    };
    let (x_min, x_max) = (find("-2"), find("8"));
    let (y_max, y_min) = (find("40"), find("10"));
    // ROADMAP 144: 10 to 40 in steps of 10; the x range -2 to 8 is already
    // on its ticks.
    find("30");
    find("20");
    let ink = color(|t| t.colors.primary);
    let mut dots: Vec<f32> = quads_of(&paint_in_place(&nodes), ink)
        .iter()
        .map(|r| r.origin.x.get() + r.size.width.get() * 0.5)
        .collect();
    dots.sort_by(f32::total_cmp);
    assert_eq!(dots.len(), 2);
    assert!(
        (x_min.x - dots[0]).abs() < 0.75,
        "{} vs {}",
        x_min.x,
        dots[0]
    );
    assert!((x_max.x + x_max.width - dots[1]).abs() < 0.75);
    let (_, plot) = nodes
        .iter()
        .find(|(n, _)| matches!(n, WidgetNode::Canvas(_)))
        .unwrap();
    // The value labels centre on the inner plot edges (12 px inset).
    let centre = |r: acmeui_layout::LayoutRect| r.y + r.height * 0.5;
    assert!(y_max.x + y_max.width <= plot.x);
    assert!(
        (centre(y_max) - (plot.y + 12.0)).abs() < 0.5,
        "max on the top tick"
    );
    assert!((centre(y_min) - (plot.y + plot.height - 12.0)).abs() < 0.5);
}

#[test]
fn empty_and_flat_scatters_label_honestly() {
    // No points: no "inf" ranges, still a single canvas.
    let empty: Node = scatter_chart("s").axis_labels(true).build();
    assert!(matches!(empty, WidgetNode::Canvas(_)));
    // One point: one x label and one value label.
    let one: Node = scatter_chart("s")
        .point(ScatterPoint::new("a", 3.0, 5.0))
        .axis_labels(true)
        .build();
    let mut texts = Vec::new();
    fn collect(n: &Node, out: &mut Vec<String>) {
        if let WidgetNode::Label(l) = n {
            out.push(l.text.clone());
        }
        for c in n.children() {
            collect(c, out);
        }
    }
    collect(&one, &mut texts);
    assert_eq!(texts, ["5", "3"]);
    // Without the option both stay single canvases.
    assert!(matches!(
        area_chart::<()>("a").build(),
        WidgetNode::Canvas(_)
    ));
    let plain: Node = scatter_chart("s")
        .point(ScatterPoint::new("a", 1.0, 2.0))
        .build();
    assert!(matches!(plain, WidgetNode::Canvas(_)));
}

/// ROADMAP 144: a short chart labels only its end ticks, still on their
/// gridlines, and a scatter's x range snaps to ticks too.
#[test]
fn short_charts_label_their_ends_and_scatter_x_snaps() {
    let node: Node = bar_chart("b")
        .bars([BarEntry::new("a", 47.0), BarEntry::new("b", 93.0)])
        .height(100.0)
        .axis_labels(true)
        .build();
    let nodes = laid_out(&node);
    let (_, plot) = nodes
        .iter()
        .find(|(n, _)| matches!(n, WidgetNode::Canvas(_)))
        .unwrap();
    let values: Vec<(String, f32)> = nodes
        .iter()
        .filter_map(|(n, r)| match n {
            WidgetNode::Label(l) if r.x + r.width <= plot.x => {
                Some((l.text.clone(), r.y + r.height * 0.5))
            }
            _ => None,
        })
        .collect();
    let texts: Vec<&str> = values.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(texts, ["100", "0"]);
    assert!((values[0].1 - (plot.y + 12.0)).abs() < 1.0, "{values:?}");
    assert!((values[1].1 - (plot.y + plot.height - 12.0)).abs() < 1.0);
    // All six gridlines are still drawn.
    let guide = color(|t| t.colors.border.with_alpha(0.45));
    assert_eq!(quads_of(&paint_in_place(&nodes), guide).len(), 6);

    let scatter: Node = scatter_chart("s")
        .point(ScatterPoint::new("a", 3.0, 24.0))
        .point(ScatterPoint::new("b", 97.0, 80.0))
        .axis_labels(true)
        .build();
    let mut texts = Vec::new();
    fn collect(n: &Node, out: &mut Vec<String>) {
        if let WidgetNode::Label(l) = n {
            out.push(l.text.clone());
        }
        for c in n.children() {
            collect(c, out);
        }
    }
    collect(&scatter, &mut texts);
    // y 20 to 80 from the top down, then (ROADMAP 157) x on every tick,
    // 0 to 100 by 20.
    assert_eq!(
        texts,
        ["80", "60", "40", "20", "0", "20", "40", "60", "80", "100"]
    );
}

/// ROADMAP 157: each scatter x label sits on its own vertical gridline:
/// the ends at the plot edges, the others centred. A narrow chart labels
/// only the ends, but keeps every gridline.
#[test]
fn scatter_x_ticks_sit_on_their_vertical_gridlines() {
    let points = [
        ScatterPoint::new("a", 3.0, 24.0),
        ScatterPoint::new("b", 97.0, 80.0),
    ];
    let node: Node = scatter_chart("s")
        .point(points[0].clone())
        .point(points[1].clone())
        .axis_labels(true)
        .build();
    let nodes = laid_out(&node);
    let (_, plot) = nodes
        .iter()
        .find(|(n, _)| matches!(n, WidgetNode::Canvas(_)))
        .unwrap();
    let below: Vec<(String, acmeui_layout::LayoutRect)> = nodes
        .iter()
        .filter_map(|(n, r)| match n {
            WidgetNode::Label(l) if r.y >= plot.y + plot.height => Some((l.text.clone(), *r)),
            _ => None,
        })
        .collect();
    let texts: Vec<&str> = below.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(texts, ["0", "20", "40", "60", "80", "100"]);
    let border = color(|t| t.colors.border);
    let mut columns: Vec<f32> = quads_of(&paint_in_place(&nodes), border)
        .iter()
        .filter(|r| r.size.width.get() <= 1.5 && r.size.height.get() > 100.0)
        .map(|r| r.origin.x.get() + r.size.width.get() * 0.5)
        .collect();
    columns.sort_by(f32::total_cmp);
    assert_eq!(columns.len(), 6, "{columns:?}");
    let last = below.len() - 1;
    for (i, ((text, r), x)) in below.iter().zip(&columns).enumerate() {
        let anchor = match i {
            0 => r.x,
            _ if i == last => r.x + r.width,
            _ => r.x + r.width * 0.5,
        };
        assert!(
            (anchor - x).abs() < 0.75,
            "{text}: {anchor} vs gridline {x}"
        );
    }
    // A label fills its cell, so its text alignment puts the ink on the
    // tick: the ends hug the plot edges, the others are centred.
    let aligns: Vec<_> = nodes
        .iter()
        .filter_map(|(n, r)| match n {
            WidgetNode::Label(l) if r.y >= plot.y + plot.height => l.style.text_align,
            _ => None,
        })
        .collect();
    use crate::style::TextAlign::{Center, Left, Right};
    assert_eq!(aligns, [Left, Center, Center, Center, Center, Right]);
    // The ends are the plot's inner edges.
    assert!((columns[0] - (plot.x + 12.0)).abs() < 0.5);
    assert!((columns[5] - (plot.x + plot.width - 12.0)).abs() < 0.5);

    let narrow: Node = scatter_chart("s")
        .point(points[0].clone())
        .point(points[1].clone())
        .width(120.0)
        .axis_labels(true)
        .build();
    let nodes = laid_out(&narrow);
    let (_, plot) = nodes
        .iter()
        .find(|(n, _)| matches!(n, WidgetNode::Canvas(_)))
        .unwrap();
    let texts: Vec<String> = nodes
        .iter()
        .filter_map(|(n, r)| match n {
            WidgetNode::Label(l) if r.y >= plot.y + plot.height => Some(l.text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["0", "100"], "crowded: only the ends");
    let columns = quads_of(&paint_in_place(&nodes), border)
        .iter()
        .filter(|r| r.size.width.get() <= 1.5 && r.size.height.get() > 100.0)
        .count();
    assert_eq!(columns, 6);
    // Without a grid, no vertical lines.
    let plain: Node = scatter_chart("s")
        .point(points[0].clone())
        .point(points[1].clone())
        .show_grid(false)
        .axis_labels(true)
        .build();
    let nodes = laid_out(&plain);
    let columns = quads_of(&paint_in_place(&nodes), border)
        .iter()
        .filter(|r| r.size.width.get() <= 1.5 && r.size.height.get() > 100.0)
        .count();
    assert_eq!(columns, 0);
}
