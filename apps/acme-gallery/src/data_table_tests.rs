//! ROADMAP 204: the Data page's table paints its header and cells on their
//! columns, read back from the painted Scene's text runs.
use super::*;
use acmeui_core::DrawCommand;

fn context(theme: &Theme) -> WidgetLayoutContext {
    WidgetLayoutContext {
        body_font_size: theme.typography.body,
        body_line_height: theme.typography.body * theme.typography.line_height,
        label_font_size: theme.typography.label,
        control_height: 36.0,
        scale_factor: 1.0,
    }
}

#[test]
fn the_table_example_lays_its_text_on_three_columns() {
    let mut g = Gallery::new();
    for dark in [false, true] {
        g.dark = dark;
        let theme = g.current_theme();
        let widget = g.data_table_example();
        let layout = widget.to_layout_with_context(NodeId::new(1), &context(&theme));
        let snapshot = g
            .layout
            .compute_with_text(&layout, (800.0, 600.0), &mut g.fonts, 1.0)
            .unwrap();
        let mut painter = Painter::new();
        let mut index = 0;
        render_content_painter(
            &mut painter,
            &widget,
            &layout,
            &snapshot,
            &theme,
            1.0,
            0.0,
            [0.0, 0.0, 800.0, 600.0],
            &mut index,
            None,
            None,
            &mut g.fonts,
            &mut g.atlas,
        );
        let scene = painter.finish();
        let runs: Vec<(f32, f32)> = scene
            .commands()
            .iter()
            .filter_map(|c| match c {
                DrawCommand::Text(t) if !t.glyphs.is_empty() => {
                    Some((t.origin.x.get(), t.origin.y.get()))
                }
                _ => None,
            })
            .collect();
        let left = runs.iter().map(|r| r.0).fold(f32::MAX, f32::min);
        // The header and three rows on the 160 px Role and Status columns.
        for offset in [160.0, 320.0] {
            let mut ys: Vec<f32> = runs
                .iter()
                .filter(|r| (r.0 - left - offset).abs() < 0.5)
                .map(|r| r.1)
                .collect();
            ys.sort_by(f32::total_cmp);
            assert_eq!(ys.len(), 4, "dark={dark}: column at +{offset}: {runs:?}");
            assert!(
                ys.windows(2).all(|w| w[1] - w[0] >= 20.0),
                "dark={dark}: one run per row: {ys:?}"
            );
        }
        // The description and the Name column start at the left edge.
        let first = runs.iter().filter(|r| (r.0 - left).abs() < 0.5).count();
        assert!(
            first >= 5,
            "dark={dark}: description, header, 3 names: {runs:?}"
        );
    }
}
