// Headless entry point for a scratch copy of the real Gallery (headless.py).
fn main() {
    use acme_platform::PlatformKey::*;
    if std::env::args().nth(1).as_deref() == Some("chart-pixels") {
        compare_chart_frame();
        return;
    }
    const W: u32 = 920;
    const H: u32 = 540;
    for (name, dark, keys) in [
        ("context-light", false, vec![Function(6), End]),
        (
            "context-child-dark",
            true,
            vec![Function(6), End, ArrowRight],
        ),
        (
            "dropdown-child-light",
            false,
            vec![Function(7), End, ArrowRight],
        ),
    ] {
        let mut g = Gallery::new();
        g.selected_category = 4;
        g.theme_pack = "default".into();
        g.dark = dark;
        let mut cpu = acme_render_cpu::CpuRenderer::new(W, H, 1.).unwrap();
        let frame = || FrameContext {
            window: WindowId(1),
            logical_width: W as f32,
            logical_height: H as f32,
            scale_factor: 1.,
        };
        cpu.render_scene(&g.frame(frame())).unwrap();
        for key in keys {
            assert!(g.event(PlatformEvent::Key {
                window: WindowId(1),
                key,
                pressed: true,
                ctrl: false,
                alt: false,
                meta: false,
                shift: false,
                repeat: false,
                text: None,
                character: None,
            }));
            cpu.render_scene(&g.frame(frame())).unwrap();
        }
        let action = if g.dropdown_open {
            GalleryMessage::DropdownSelect(3)
        } else if g.menu_focus.submenu.is_some() {
            GalleryMessage::ContextMenuCopyPath
        } else {
            GalleryMessage::ContextMenuMore
        };
        let target = g
            .button_info
            .iter()
            .find(|hit| hit.message == action)
            .unwrap()
            .rect;
        println!(
            "{name} focus rect={target:?} scroll={} max_scroll={}",
            g.scroll, g.max_scroll
        );
        write_pixels(name, W, H, cpu.pixels());

        let mut times = Vec::new();
        for i in 0..45 {
            let start = std::time::Instant::now();
            std::hint::black_box(g.frame(frame()));
            if i >= 5 {
                times.push(start.elapsed().as_micros());
            }
        }
        times.sort_unstable();
        println!(
            "{name} 920x540 @ 1x, frame build (5 warmup, 40 timed), p50={} us p95={} us",
            times[19], times[37]
        );
    }
}

fn write_pixels(name: &str, width: u32, height: u32, pixels: &[u32]) {
    use std::io::Write;
    let mut file = std::io::BufWriter::new(std::fs::File::create(format!("{name}.ppm")).unwrap());
    write!(file, "P6\n{width} {height}\n255\n").unwrap();
    for pixel in pixels {
        file.write_all(&[(pixel >> 16) as u8, (pixel >> 8) as u8, *pixel as u8])
            .unwrap();
    }
}

// Repeat the archived ROADMAP 068 Charts camera and scroll anchor.
fn compare_chart_frame() {
    let (w, h) = (960, 660);
    let mut g = Gallery::new();
    g.selected_category = 6;
    g.theme_pack = "default".into();
    g.dark = false;
    let frame = || FrameContext {
        window: WindowId(1),
        logical_width: w as f32,
        logical_height: h as f32,
        scale_factor: 1.,
    };
    let mut cpu = acme_render_cpu::CpuRenderer::new(w, h, 1.).unwrap();
    g.atlas.clear();
    cpu.render_scene(&g.frame(frame())).unwrap();
    let theme = g.current_theme();
    let context = WidgetLayoutContext {
        body_font_size: theme.typography.body,
        body_line_height: theme.typography.body * theme.typography.line_height,
        label_font_size: theme.typography.label,
        control_height: 36.,
        scale_factor: 1.,
    };
    let desc = g.description();
    let mut layout = retained_layout_root(&desc, &mut g.retained, &context);
    apply_gallery_styles(&mut layout, w as f32, h as f32);
    let snapshot = g
        .layout
        .compute_with_text(&layout, (w as f32, h as f32), &mut g.fonts, 1.)
        .unwrap();
    let (_, pie) = overlay_preview::find_preview_node(&desc, &layout, "demo_pie_chart").unwrap();
    g.scroll = (snapshot.get(pie.id).unwrap().y - 160.).clamp(0., g.max_scroll);
    cpu.render_scene(&g.frame(frame())).unwrap();
    write_pixels("chart-pie", w, h, cpu.pixels());
}
