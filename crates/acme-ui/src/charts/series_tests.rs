//! ROADMAP 134: the line and bar chart data API — named series over
//! categories, negative values, missing values, a fixed scale and the
//! accessible summary.

use super::series::Domain;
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
