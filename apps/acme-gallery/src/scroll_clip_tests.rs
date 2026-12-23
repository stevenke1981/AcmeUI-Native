//! ROADMAP 201: the Gallery content painter clips a scroll view's children to
//! its viewport, read back from the painted Scene's clip stack.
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

/// Each glyph-bearing text run's origin, and whether it lies inside every
/// clip active when it was drawn.
fn text_visibility(scene: &acmeui_core::Scene) -> Vec<(f32, bool)> {
    let mut stack: Vec<acmeui_core::Rect<acmeui_core::Logical>> = Vec::new();
    let mut out = Vec::new();
    for command in scene.commands() {
        match command {
            DrawCommand::PushClip(rect) => stack.push(*rect),
            DrawCommand::PopClip => {
                stack.pop();
            }
            DrawCommand::Text(t) if !t.glyphs.is_empty() => {
                let (x, y) = (t.origin.x.get(), t.origin.y.get());
                let inside = stack.iter().all(|r| {
                    let (rx, ry) = (r.origin.x.get(), r.origin.y.get());
                    x >= rx
                        && x < rx + r.size.width.get()
                        && y > ry
                        && y <= ry + r.size.height.get()
                });
                out.push((y, inside));
            }
            _ => {}
        }
    }
    out
}

#[test]
fn scroll_view_children_are_clipped_to_the_viewport() {
    let mut g = Gallery::new();
    for dark in [false, true] {
        g.dark = dark;
        let theme = g.current_theme();
        let widget: WidgetNode<GalleryMessage> = column()
            .child(
                (1..=6)
                    .fold(
                        acmeui_widgets::scroll_view("clip").viewport_height(40.0),
                        |view, line| view.child(label(format!("Line {line}"))),
                    )
                    .build(),
            )
            .child(label("After"))
            .build();
        let layout = widget.to_layout_with_context(NodeId::new(1), &context(&theme));
        let snapshot = g
            .layout
            .compute_with_text(&layout, (600.0, 800.0), &mut g.fonts, 1.0)
            .unwrap();
        let viewport = *snapshot.get(layout.children[0].id).unwrap();
        let mut paint = || {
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
                [0.0, 0.0, 600.0, 800.0],
                &mut index,
                None,
                None,
                &mut g.fonts,
                &mut g.atlas,
            );
            text_visibility(&painter.finish())
        };
        // ROADMAP 235: lines wholly outside the viewport are no longer painted;
        // paint them here to read back the clip they would be drawn under.
        let runs = crate::content_painter::without_culling(&mut paint);
        assert_eq!(runs.len(), 7, "dark={dark}: six lines and the label after");
        let bottom = viewport.y + viewport.height;
        for (y, inside) in &runs[..6] {
            assert_eq!(
                *inside,
                *y <= bottom,
                "dark={dark}: line at {y}, viewport ends {bottom}"
            );
        }
        assert!(
            runs[..6].iter().any(|(_, inside)| !inside),
            "dark={dark}: some lines clipped"
        );
        assert!(runs[6].1, "dark={dark}: the label after stays visible");

        // Culled, the lines that can be seen are painted as before.
        let culled = paint();
        let inside = |runs: &[(f32, bool)]| -> Vec<f32> {
            runs.iter()
                .filter(|(_, inside)| *inside)
                .map(|(y, _)| *y)
                .collect()
        };
        assert_eq!(inside(&culled), inside(&runs), "dark={dark}");
        assert!(culled.len() < runs.len(), "dark={dark}: lines culled");
    }
}
