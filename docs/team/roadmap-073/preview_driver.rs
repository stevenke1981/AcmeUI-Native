fn main() {
    const W: u32 = 960;
    const H: u32 = 620;
    let frame = || FrameContext {
        window: WindowId(1),
        logical_width: W as f32,
        logical_height: H as f32,
        scale_factor: 1.,
    };
    let pts: Vec<_> = (0..=200)
        .map(|i| acme_core::Point::new(i as f32, (i % 2) as f32 * 3.))
        .collect();
    let mut p = Painter::new();
    p.polyline(&pts, 2., acme_core::Color::TRANSPARENT);
    eprintln!("polyline200 {} commands", p.finish().commands().len());
    for dark in [false, true] {
        let mut g = Gallery::new();
        g.selected_category = 6;
        g.theme_pack = "windows11".into();
        g.dark = dark;
        let mut cpu = acme_render_cpu::CpuRenderer::new(W, H, 1.).unwrap();
        cpu.render_scene(&g.frame(frame())).unwrap();
        let theme = g.current_theme();
        let context = WidgetLayoutContext {
            body_font_size: theme.typography.body,
            body_line_height: theme.typography.body * theme.typography.line_height,
            label_font_size: theme.typography.label,
            control_height: 36.,
            scale_factor: 1.,
        };
        let description = g.description();
        let mut layout = retained_layout_root(&description, &mut g.retained, &context);
        apply_gallery_styles(&mut layout, W as f32, H as f32);
        let snapshot = g
            .layout
            .compute_with_text(&layout, (W as f32, H as f32), &mut g.fonts, 1.)
            .unwrap();
        for (name, key, plot_key) in [
            ("area", "demo_area_chart", "demo_area_chart"),
            ("pie", "demo_pie_chart", "demo_pie_plot"),
            ("donut", "demo_donut_chart", "demo_donut_plot"),
            ("line", "demo_line_chart", "demo_line_chart"),
        ] {
            let (_, node) = overlay_preview::find_preview_node(&description, &layout, key).unwrap();
            let bounds = snapshot.get(node.id).unwrap();
            g.scroll = (bounds.y - 160.).clamp(0., g.max_scroll);
            cpu.render_scene(&g.frame(frame())).unwrap();

            // Each crop includes its original section heading and full legend.
            let x = bounds.x as u32 - 8;
            let y = (bounds.y - g.scroll) as u32 - 44;
            let w = 340;
            let h = bounds.height as u32 + 52;
            assert!(x + w <= W && y + h <= H);
            let mut rgb = Vec::with_capacity((w * h * 3) as usize);
            for row in y..y + h {
                for &pixel in &cpu.pixels()[(row * W + x) as usize..(row * W + x + w) as usize] {
                    rgb.extend_from_slice(&[(pixel >> 16) as u8, (pixel >> 8) as u8, pixel as u8]);
                }
            }
            let mode = if dark { "dark" } else { "light" };
            let sample = format!("{name}-{mode}");
            std::fs::write(format!("{sample}.rgb"), rgb).unwrap();
            println!("{sample} {w} {h}");

            let (WidgetNode::Canvas(chart), node) =
                overlay_preview::find_preview_node(&description, &layout, plot_key).unwrap()
            else {
                panic!("missing canvas")
            };
            let bounds = snapshot.get(node.id).unwrap();
            let rect = Rect::new(0., 0., bounds.width, bounds.height);
            let mut micros = Vec::new();
            let mut commands = 0;
            for _ in 0..32 {
                let start = std::time::Instant::now();
                let mut p = Painter::new();
                chart.paint_into(&mut p, rect, &theme);
                commands = std::hint::black_box(p.finish()).commands().len();
                micros.push(start.elapsed().as_micros());
            }
            micros.sort_unstable();
            eprintln!(
                "{sample} {commands} scene commands, n=32 p50={}us p95={}us (debug paint only)",
                micros[15], micros[30]
            );
        }
    }
}
