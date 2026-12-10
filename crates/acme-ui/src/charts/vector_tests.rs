use super::*;
use crate::WidgetNode;
use acme_core::{DrawCommand, Painter, QuadPrimitive, Rect};
use acme_theme::Theme;
use acme_widgets::painter_bridge::theme_color;

fn chart_canvas(node: &WidgetNode<()>) -> Option<&acme_widgets::Canvas<()>> {
    if let WidgetNode::Canvas(canvas) = node {
        return Some(canvas);
    }
    node.children().iter().find_map(chart_canvas)
}

fn paint(node: &WidgetNode<()>, theme: &Theme) -> (String, Vec<QuadPrimitive>) {
    let canvas = chart_canvas(node).expect("data must paint on a Canvas");
    let mut painter = Painter::new();
    canvas.paint_into(&mut painter, Rect::new(10., 20., 120., 100.), theme);
    let quads = painter
        .finish()
        .commands()
        .iter()
        .filter_map(|cmd| match cmd {
            DrawCommand::Quad(q) => Some(*q),
            _ => None,
        })
        .collect();
    (canvas.accessible_label.clone().unwrap(), quads)
}

#[test]
fn vector_area_fills_to_zero_and_outlines_the_trend() {
    for theme in [Theme::light(), Theme::dark()] {
        let node = area_chart("sales")
            .point(ChartPoint::new("Mon", 0.))
            .point(ChartPoint::new("Tue", 8.))
            .build();
        let (name, quads) = paint(&node, &theme);
        assert!(name.contains("Tue") && name.contains('8'));
        let ink = theme_color(theme.colors.primary);
        let fill = theme_color(theme.colors.primary.with_alpha(0.3));
        let strips: Vec<_> = quads.iter().filter(|q| q.color == fill).collect();
        assert!(strips.len() > 2);
        assert!(
            strips.first().unwrap().rect.size.height.get()
                < strips.last().unwrap().rect.size.height.get()
        );
        let bottom = 120. - theme.spacing.px3;
        assert!(
            strips
                .iter()
                .all(|q| (q.rect.origin.y.get() + q.rect.size.height.get() - bottom).abs() < 0.001)
        );
        assert!(quads.iter().any(|q| q.color == ink));
        for node in [
            area_chart("empty").build(),
            area_chart("invalid")
                .point(ChartPoint::new("x", f32::NAN))
                .build(),
        ] {
            let (name, quads) = paint(&node, &theme);
            assert!(name.contains("no data"));
            assert!(quads.iter().all(|q| q.color != ink && q.color != fill));
        }
        let (_, one) = paint(
            &area_chart("one").point(ChartPoint::new("x", -3.)).build(),
            &theme,
        );
        assert_eq!(one.iter().filter(|q| q.color == ink).count(), 1);
    }
}

#[test]
fn vector_area_default_grid_is_optional_and_preserves_zero_axis() {
    let theme = Theme::light();
    let (_, default) = paint(&area_chart("a").build(), &theme);
    let (_, no_grid) = paint(&area_chart("a").show_grid(false).build(), &theme);
    assert_eq!(default.len(), no_grid.len() + 3);
    assert_eq!(default.last(), no_grid.last());
}

fn legend_text(node: &WidgetNode<()>, out: &mut Vec<(String, bool)>) {
    if let WidgetNode::Label(l) = node {
        out.push((l.text.clone(), l.decorative));
    }
    for child in node.children() {
        legend_text(child, out);
    }
}

#[test]
fn vector_pie_wedges_start_at_noon_and_keep_a_readable_legend() {
    for theme in [Theme::light(), Theme::dark()] {
        let (a, b) = (theme.colors.info, theme.colors.success);
        let node = pie_chart("pie")
            .slice(PieSlice::new("First", 0.125, a))
            .slice(PieSlice::new("Other", 0.375, b))
            .build();
        let (name, quads) = paint(&node, &theme);
        assert!(name.contains("2 slices"));
        for (x, y, c) in [(84., 56., a), (56., 56., b), (84., 84., b), (56., 84., b)] {
            let at = acme_core::Point::new(x, y);
            assert!(
                quads
                    .iter()
                    .any(|q| q.color == theme_color(c) && q.rect.contains(at))
            );
        }
        let mut labels = vec![];
        legend_text(&node, &mut labels);
        assert!(labels.contains(&("First — 0.125 (25%)".into(), false)));
        assert_eq!(labels.iter().filter(|(s, d)| s == "■" && *d).count(), 2);
        let only = pie_chart("single")
            .slice(PieSlice::new("Bad", f32::NAN, b))
            .slice(PieSlice::new("Minus", -2., b))
            .slice(PieSlice::new("Zero", 0., b))
            .slice(PieSlice::new("Good", 0.25, a))
            .build();
        let (_, quads) = paint(&only, &theme);
        assert_eq!(quads.len(), 1);
        assert_eq!(quads[0].color, theme_color(a));
        assert_eq!(quads[0].radius, 50.);
        let mut labels = vec![];
        legend_text(&only, &mut labels);
        assert!(labels.contains(&("Good — 0.25 (100%)".into(), false)));
        for empty in [
            pie_chart("empty").build(),
            pie_chart("bad")
                .slice(PieSlice::new("Missing", f32::INFINITY, a))
                .build(),
        ] {
            let (name, q) = paint(&empty, &theme);
            assert!(name.contains("no data") && q.is_empty());
        }
    }
}

#[test]
fn vector_donut_preserves_hole_slice_order_thickness_and_center_label() {
    for theme in [Theme::light(), Theme::dark()] {
        let (a, b) = (theme.colors.primary, theme.colors.success);
        let node = donut_chart("d")
            .thickness(10.)
            .center_label("Budget")
            .slice(DonutSlice::new("First", 1., a))
            .slice(DonutSlice::new("Other", 3., b))
            .build();
        let (name, quads) = paint(&node, &theme);
        assert!(name.contains("2 slices"));
        let mut labels = vec![];
        legend_text(&node, &mut labels);
        assert!(labels.contains(&("Budget".into(), false)));
        assert!(labels.contains(&("Other — 3 (75%)".into(), false)));
        assert_eq!(labels.iter().filter(|(s, d)| s == "■" && *d).count(), 2);
        assert!(
            quads
                .iter()
                .any(|q| q.border_color == theme_color(a) && q.border_width == 10.)
        );
        assert!(
            quads
                .iter()
                .any(|q| q.border_color == theme_color(b) && q.border_width == 10.)
        );

        let canvas = chart_canvas(&node).unwrap();
        let mut painter = Painter::new();
        canvas.paint_into(&mut painter, Rect::new(10., 20., 120., 100.), &theme);
        let scene = painter.finish();
        for (x, y, color) in [
            (102., 38., a),
            (38., 38., b),
            (102., 102., b),
            (38., 102., b),
        ] {
            let at = acme_core::Point::new(x, y);
            let mut inside = vec![true];
            let mut sampled = None;
            for cmd in scene.commands() {
                match cmd {
                    DrawCommand::PushClip(clip) => {
                        inside.push(*inside.last().unwrap() && clip.contains(at))
                    }
                    DrawCommand::PopClip => {
                        inside.pop();
                    }
                    DrawCommand::Quad(q) if *inside.last().unwrap() && q.rect.contains(at) => {
                        sampled = Some(q.border_color)
                    }
                    _ => {}
                }
            }
            assert_eq!(sampled, Some(theme_color(color)));
        }
        let one = donut_chart("one")
            .thickness(8.)
            .slice(DonutSlice::new("Bad", -1., b))
            .slice(DonutSlice::new("NaN", f32::NAN, b))
            .slice(DonutSlice::new("Good", 0.5, a))
            .build();
        let (_, q) = paint(&one, &theme);
        assert_eq!(q.len(), 1);
        assert_eq!(
            (q[0].radius, q[0].border_width, q[0].color),
            (50., 8., acme_core::Color::TRANSPARENT)
        );
        let mut labels = vec![];
        legend_text(&one, &mut labels);
        assert!(labels.contains(&("0.5".into(), false)));
        for empty in [
            donut_chart("empty").build(),
            donut_chart("invalid")
                .slice(DonutSlice::new("Bad", 0., a))
                .build(),
        ] {
            let (name, q) = paint(&empty, &theme);
            assert!(name.contains("no data") && q.is_empty());
        }
    }
}

#[test]
fn vector_scatter_maps_finite_coordinates_and_preserves_marker_styles() {
    for theme in [Theme::light(), Theme::dark()] {
        let node = scatter_chart("s")
            .point(ScatterPoint::new("Low", -3., 2.))
            .point(ScatterPoint::new("Mid", 0., 5.).size(1.5))
            .point(ScatterPoint::new("High", 3., 8.).size(2.))
            .build();
        let (name, quads) = paint(&node, &theme);
        assert!(name.contains("Low") && name.contains("High") && name.contains('8'));
        let ink = theme_color(theme.colors.primary);
        let marks: Vec<_> = quads
            .iter()
            .filter(|q| q.color == ink || q.border_color == ink)
            .collect();
        assert_eq!(marks.len(), 3);
        let centers: Vec<_> = marks
            .iter()
            .map(|q| {
                (
                    q.rect.origin.x.get() + q.radius,
                    q.rect.origin.y.get() + q.radius,
                )
            })
            .collect();
        let pad = theme.spacing.px3;
        assert_eq!(
            centers,
            [(10. + pad, 120. - pad), (70., 70.), (130. - pad, 20. + pad)]
        );
        assert!(marks[0].radius < marks[1].radius && marks[1].radius < marks[2].radius);
        assert_eq!(marks[1].border_color, ink);
        for empty in [
            scatter_chart("empty").build(),
            scatter_chart("invalid")
                .point(ScatterPoint::new("bad", f32::NAN, 0.))
                .build(),
        ] {
            let (name, q) = paint(&empty, &theme);
            assert!(name.contains("no data") && q.iter().all(|q| q.color != ink));
        }
        let one = scatter_chart("one")
            .point(ScatterPoint::new("same", f32::MAX, -f32::MAX))
            .build();
        let (_, q) = paint(&one, &theme);
        let mark = q.iter().find(|q| q.color == ink).unwrap();
        assert_eq!(
            (
                mark.rect.origin.x.get() + mark.radius,
                mark.rect.origin.y.get() + mark.radius
            ),
            (70., 70.)
        );
    }
}

#[test]
fn radial_fractional_total_uses_input_precision_and_offscreen_ring_is_culled() {
    let theme = Theme::light();
    let node = donut_chart("d")
        .slice(DonutSlice::new("A", 0.1, theme.colors.success))
        .slice(DonutSlice::new("B", 0.2, theme.colors.warning))
        .build();
    let mut labels = vec![];
    legend_text(&node, &mut labels);
    assert!(labels.contains(&("0.3".into(), false)));
    let mut painter = Painter::new();
    painter.with_clip(Rect::new(0., 0., 10., 10.), |p| {
        chart_canvas(&node)
            .unwrap()
            .paint_into(p, Rect::new(50., 50., 180., 180.), &theme)
    });
    assert_eq!(painter.finish().commands().len(), 2);
}
