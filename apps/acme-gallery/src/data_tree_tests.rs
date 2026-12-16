//! ROADMAP 205: the Data page's tree paints one indented row per visible
//! node, read back from the painted Scene's text runs.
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
fn the_tree_example_paints_an_indented_row_per_visible_node() {
    let mut g = Gallery::new();
    for dark in [false, true] {
        g.dark = dark;
        let theme = g.current_theme();
        let widget = g.data_tree_example();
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
        // The leftmost run of each line, top to bottom.
        let mut lines: Vec<(f32, f32)> = Vec::new();
        for command in painter.finish().commands() {
            let DrawCommand::Text(t) = command else {
                continue;
            };
            if t.glyphs.is_empty() {
                continue;
            }
            let (x, y) = (t.origin.x.get(), t.origin.y.get());
            match lines.iter_mut().find(|l| (l.1 - y).abs() < 4.0) {
                Some(line) => line.0 = line.0.min(x),
                None => lines.push((x, y)),
            }
        }
        lines.sort_by(|a, b| a.1.total_cmp(&b.1));
        // The description, then src, main.rs, widgets, docs and Cargo.toml.
        assert_eq!(lines.len(), 6, "dark={dark}: {lines:?}");
        let top = lines[1].0;
        let indents: Vec<f32> = lines[1..].iter().map(|l| l.0 - top).collect();
        assert_eq!(indents, [0.0, 20.0, 20.0, 0.0, 0.0], "dark={dark}");
        assert!(lines.windows(2).all(|w| w[1].1 - w[0].1 >= 20.0));
    }
}
