//! End-to-end cost of real Gallery frames (ROADMAP 235).
//!
//! `acme-benchmark` measures subsystems on synthetic trees. This profile runs
//! the whole path an event takes in the Gallery, page by page: widget tree,
//! layout, paint into a `Scene`, then the CPU rasterizer. It prints medians and
//! asserts nothing about time, so it is ignored by default. `repeat` rebuilds
//! the layout; `scroll` and `hover` send real events, so their `frame` reuses it
//! (the `build`, `layout` and `hit` columns still time those phases alone):
//!
//! ```text
//! cargo test --release --locked -p acme-ui-gallery frame_profile -- --ignored --nocapture
//! ```

use super::*;
use acmeui_render_cpu::CpuRenderer;
use std::time::{Duration, Instant};

const WIDTH: u32 = 1100;
const HEIGHT: u32 = 700;
const WARMUP: usize = 5;
const SAMPLES: usize = 41;
const NOTO_SANS: &[u8] = include_bytes!("../tests/fonts/NotoSans-Regular.ttf");

fn context() -> FrameContext {
    FrameContext {
        window: WindowId(1),
        logical_width: WIDTH as f32,
        logical_height: HEIGHT as f32,
        scale_factor: 1.0,
    }
}

fn median(samples: &mut [Duration]) -> f64 {
    samples.sort_unstable();
    samples[samples.len() / 2].as_secs_f64() * 1e6
}

/// Pages with the bundled font only, so host fonts do not change the work.
fn gallery(category: usize) -> Gallery {
    let mut gallery = Gallery::new();
    gallery.fonts = FontSystem::with_fonts([NOTO_SANS.to_vec()]);
    gallery.theme_pack = "default".into();
    gallery.dark = false;
    gallery.selected_category = category;
    gallery
}

#[test]
#[ignore = "timing profile; run in release with --nocapture"]
fn frame_profile() {
    println!(
        "{:<16} {:<7} {:>6} {:>6} {:>7} | {:>8} {:>8} {:>8} {:>8} {:>8} | {:>8} {:>8}",
        "page",
        "event",
        "nodes",
        "cmds",
        "glyphs",
        "build",
        "layout",
        "hit",
        "paint",
        "frame",
        "raster",
        "total"
    );
    for (category, page) in CATEGORIES.iter().enumerate() {
        for event in ["repeat", "scroll", "hover"] {
            let mut gallery = gallery(category);
            let mut cpu = CpuRenderer::new(WIDTH, HEIGHT, 1.0).expect("size");
            cpu.render_scene(&gallery.frame(context())).expect("scene");
            let mut times: [Vec<Duration>; 7] = Default::default();
            let mut counts = (0, 0, 0);
            for step in 0..WARMUP + SAMPLES {
                match event {
                    "scroll" => {
                        let delta_y = gallery.scroll - (step % 8) as f32 * 40.0;
                        gallery.event(PlatformEvent::Scroll {
                            window: WindowId(1),
                            delta_x: 0.0,
                            delta_y,
                            lines: false,
                            x: 600.0,
                            y: 300.0,
                            shift: false,
                            ctrl: false,
                            alt: false,
                            meta: false,
                        });
                    }
                    "hover" => {
                        // The first two sidebar buttons, turn about.
                        let [x, y, w, h] = gallery.button_info[step % 2].rect;
                        gallery.event(PlatformEvent::PointerMoved {
                            window: WindowId(1),
                            x: x + w / 2.0,
                            y: y + h / 2.0,
                        });
                    }
                    _ => {}
                }
                let theme = gallery.current_theme();
                let ctx = context();
                let t0 = Instant::now();
                std::hint::black_box(gallery.description());
                let build = t0.elapsed();
                let t1 = Instant::now();
                let layout = gallery.build_frame_layout(&ctx, &theme);
                let layout_time = t1.elapsed();
                let t2 = Instant::now();
                gallery.collect_frame_hit_regions(&layout);
                gallery.update_frame_scroll(&layout);
                let hit = t2.elapsed();
                let t3 = Instant::now();
                let mut painter = Painter::with_clear(theme_color(theme.colors.background));
                gallery.paint_sidebar(&mut painter, &layout, &theme, 1.0);
                gallery.paint_toolbar(&mut painter, &layout, &theme, 1.0);
                gallery.paint_page_content(&mut painter, &layout, &theme, 1.0);
                std::hint::black_box(painter.finish_checked().expect("scene"));
                let paint = t3.elapsed();
                let t4 = Instant::now();
                let scene = gallery.frame(ctx);
                let frame = t4.elapsed();
                let t5 = Instant::now();
                cpu.render_scene(&scene).expect("scene");
                let raster = t5.elapsed();
                if step >= WARMUP {
                    for (slot, value) in times.iter_mut().zip([
                        build,
                        layout_time,
                        hit,
                        paint,
                        frame,
                        raster,
                        frame + raster,
                    ]) {
                        slot.push(value);
                    }
                }
                let glyphs = scene
                    .commands()
                    .iter()
                    .map(|command| match command {
                        DrawCommand::Text(text) => text.glyphs.len(),
                        _ => 0,
                    })
                    .sum::<usize>();
                let nodes = gallery
                    .last_frame_layout
                    .as_ref()
                    .map_or(0, |(_, snapshot)| snapshot.len());
                counts = (nodes, scene.commands().len(), glyphs);
            }
            let reused = if event == "repeat" {
                0
            } else {
                (WARMUP + SAMPLES) as u32
            };
            assert_eq!(gallery.reuse.reused, reused, "{}: {event}", page.name);
            let m: Vec<f64> = times.iter_mut().map(|t| median(t)).collect();
            println!(
                "{:<16} {:<7} {:>6} {:>6} {:>7} | {:>8.0} {:>8.0} {:>8.0} {:>8.0} {:>8.0} | {:>8.0} {:>8.0}",
                page.name,
                event,
                counts.0,
                counts.1,
                counts.2,
                m[0],
                m[1],
                m[2],
                m[3],
                m[4],
                m[5],
                m[6]
            );
        }
    }
}
