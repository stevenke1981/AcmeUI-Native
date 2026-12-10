// Headless entry point appended to a scratch copy of the real Gallery by check_headless.py.
fn main() {
    use std::io::Write;
    const W: u32 = 960;
    const H: u32 = 660;
    let mut g = Gallery::new();
    g.theme_pack = "default".into();
    g.selected_category = 4;
    for dark in [false, true] {
        g.dark = dark;
        g.modal_visible = true;
        g.modal_dismissible = false;
        g.context_menu_open = false;
        g.scroll = 0.;
        let mut cpu = acme_render_cpu::CpuRenderer::new(W, H, 1.).unwrap();
        let ctx = || FrameContext {
            window: WindowId(1),
            logical_width: W as f32,
            logical_height: H as f32,
            scale_factor: 1.,
        };
        g.atlas.clear();
        cpu.render_scene(&g.frame(ctx())).unwrap();
        let msg = if dark {
            GalleryMessage::ModalClose
        } else {
            GalleryMessage::ContextMenuShow
        };
        let hit = g
            .button_info
            .iter()
            .find(|r| r.message == msg)
            .unwrap()
            .rect;
        g.scroll = (hit[1] - 215.).clamp(0., g.max_scroll);
        cpu.render_scene(&g.frame(ctx())).unwrap();
        if dark {
            g.dispatch_message(GalleryMessage::ModalToggleBackdrop);
        } else {
            let (x, y) = (hit[0] + 60., hit[1] - g.scroll + 20.);
            for pressed in [true, false] {
                g.event(PlatformEvent::PointerButton {
                    window: WindowId(1),
                    button: 1,
                    pressed,
                    x,
                    y,
                    pointer: 0,
                    shift: false,
                    ctrl: false,
                    alt: false,
                });
            }
        }
        cpu.render_scene(&g.frame(ctx())).unwrap();
        let mut times = Vec::new();
        for i in 0..105 {
            let start = std::time::Instant::now();
            std::hint::black_box(g.frame(ctx()));
            if i >= 5 {
                times.push(start.elapsed().as_micros());
            }
        }
        times.sort_unstable();
        println!(
            "{}: 100 frames after 5 warmup, Gallery::frame p50={} us p95={} us",
            if dark {
                "dark modal"
            } else {
                "light context-menu"
            },
            times[49],
            times[94]
        );
        println!(
            "actual WidgetKey={} bytes, Arc<str>={} bytes",
            std::mem::size_of::<acme_core::WidgetKey>(),
            std::mem::size_of::<std::sync::Arc<str>>()
        );
        let path = if dark { "modal" } else { "context-menu" };
        let mut file =
            std::io::BufWriter::new(std::fs::File::create(format!("{path}.ppm")).unwrap());
        write!(file, "P6\n{W} {H}\n255\n").unwrap();
        for p in cpu.pixels() {
            file.write_all(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8])
                .unwrap();
        }
    }
}
