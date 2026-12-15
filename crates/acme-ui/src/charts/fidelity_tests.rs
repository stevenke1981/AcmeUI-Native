use super::*;
use crate::WidgetNode;
use acmeui_core::NodeId;
use acmeui_layout::LayoutEngine;
use acmeui_theme::Theme;

/// The fill of every decorative legend swatch in `node`, painted in a 10 px
/// square: one solid quad each.
pub(super) fn swatches(node: &WidgetNode<()>, theme: &Theme) -> Vec<acmeui_core::Color> {
    let mut out = Vec::new();
    if let WidgetNode::Canvas(c) = node
        && c.decorative
    {
        let mut painter = acmeui_core::Painter::new();
        c.paint_into(
            &mut painter,
            acmeui_core::Rect::new(0.0, 0.0, 10.0, 10.0),
            theme,
        );
        let drawn = painter.finish();
        if let [acmeui_core::DrawCommand::Quad(q)] = drawn.commands() {
            if q.rect.size.width.get() == 10.0 && q.rect.size.height.get() == 10.0 {
                out.push(q.color);
            }
        }
    }
    for c in node.children() {
        out.extend(swatches(c, theme));
    }
    out
}

#[test]
fn fidelity_pie_and_donut_use_each_slice_color_for_legend_markers() {
    let colors = Theme::dark().colors;
    let (a, b) = (colors.info, colors.warning);
    for node in [
        pie_chart("p")
            .slice(PieSlice::new("One", 1., a))
            .slice(PieSlice::new("Two", 2., b))
            .build(),
        donut_chart("d")
            .slice(DonutSlice::new("One", 1., a))
            .slice(DonutSlice::new("Two", 2., b))
            .build(),
    ] {
        // ROADMAP 155: the markers are drawn swatches in each slice colour.
        let swatches = swatches(&node, &Theme::dark());
        for color in [a, b] {
            assert!(
                swatches.contains(&acmeui_widgets::painter_bridge::theme_color(color)),
                "{swatches:?}"
            );
        }
    }
}

#[test]
fn fidelity_scatter_sizes_the_canvas_and_toggles_grid_lines() {
    for grid in [true, false] {
        let chart = scatter_chart::<()>("sc")
            .point(ScatterPoint::new("A", 1., 2.))
            .point(ScatterPoint::new("B", 3., 4.))
            .width(231.)
            .height(147.)
            .show_grid(grid)
            .build();
        let layout = chart.to_layout(NodeId::new(1));
        let snap = LayoutEngine::new().compute(&layout, (600., 400.)).unwrap();
        let r = snap.get(layout.id).unwrap();
        assert_eq!((r.width, r.height), (231., 147.));
        let WidgetNode::Canvas(canvas) = chart else {
            panic!("expected Canvas")
        };
        let theme = Theme::light();
        let mut painter = acmeui_core::Painter::new();
        canvas.paint_into(
            &mut painter,
            acmeui_core::Rect::new(0., 0., r.width, r.height),
            &theme,
        );
        let border = acmeui_widgets::theme_color(theme.colors.border);
        let scene = painter.finish();
        let guides = scene.commands().iter().filter(|cmd| {
            matches!(cmd, acmeui_core::DrawCommand::Quad(q) if q.color == border && q.rect.size.height.get() == 1.)
        }).count();
        assert_eq!(guides, if grid { 3 } else { 0 });
    }
}
