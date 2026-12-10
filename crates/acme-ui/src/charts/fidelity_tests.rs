use super::*;
use crate::WidgetNode;
use acme_core::NodeId;
use acme_layout::LayoutEngine;
use acme_theme::{Theme, ThemeColor};

fn colored_labels(node: &WidgetNode<()>, ink: &mut Vec<(String, ThemeColor)>) {
    if let WidgetNode::Label(l) = node
        && let Some(color) = l.color
    {
        ink.push((l.text.clone(), color));
    }
    for c in node.children() {
        colored_labels(c, ink);
    }
}

#[test]
fn fidelity_pie_and_donut_use_each_slice_color_for_segments_and_legend_markers() {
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
        let mut ink = Vec::new();
        colored_labels(&node, &mut ink);
        for color in [a, b] {
            assert!(ink.iter().any(|(s, c)| *c == color && s.starts_with('█')));
            assert!(ink.contains(&("■".to_owned(), color)));
        }
    }
}

#[test]
fn fidelity_scatter_sizes_the_panel_and_toggles_row_guides() {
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
        let guides = chart.children()[1]
            .children()
            .iter()
            .filter(|c| matches!(c, WidgetNode::Separator(_)))
            .count();
        assert_eq!(guides, usize::from(grid));
    }
}
