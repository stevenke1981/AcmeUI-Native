//! Cost of a full redraw, and of the unchanged and one-change frames next to it.
//! `resize` with the same size forces the full redraw. Ignored by default; run with
//! `cargo test --release --locked -p acmeui-render-cpu --test full_redraw_timing -- --ignored --nocapture`.
use acmeui_core::{
    AtlasUpload, Color, DrawCommand, GlyphDraw, GlyphFormat, ImageFit, ImageKey, ImagePrimitive,
    LayerParams, Point, QuadPrimitive, Rect, Rgba8Image, Scene, TextPrimitive,
};
use acmeui_render_cpu::CpuRenderer;
use std::time::Instant;

const SAMPLES: usize = 31;

fn quad(x: f32, y: f32, w: f32, h: f32, color: Color) -> DrawCommand {
    DrawCommand::Quad(QuadPrimitive {
        rect: Rect::new(x, y, w, h),
        color,
        radius: 0.0,
        border_width: 0.0,
        border_color: Color::TRANSPARENT,
    })
}

fn page() -> Scene {
    let mut scene = Scene::with_clear(Color::rgba(0.95, 0.95, 0.97, 1.0));
    for i in 0..24 {
        let (x, y) = ((i % 6) as f32 * 180.0 + 12.0, (i / 6) as f32 * 170.0 + 12.0);
        scene.push(quad(x, y, 168.0, 158.0, Color::rgba(0.3, 0.5, 0.8, 1.0)));
    }
    scene
}

/// A page under a full-screen 50% black scrim.
fn scrim() -> Scene {
    let mut scene = page();
    scene.push(quad(
        0.0,
        0.0,
        1100.0,
        700.0,
        Color::rgba(0.0, 0.0, 0.0, 0.5),
    ));
    scene
}

/// The same scrim as a half-opaque layer, composited at `EndLayer`.
fn layer() -> Scene {
    let mut scene = page();
    scene.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
    scene.push(quad(
        0.0,
        0.0,
        1100.0,
        700.0,
        Color::rgba(0.0, 0.0, 0.0, 1.0),
    ));
    scene.push(DrawCommand::EndLayer);
    scene
}

/// The `render_cpu/2000_quads` scene of `acme-benchmark`.
fn quads_2000(width: f32, height: f32) -> Scene {
    let channel = |seed: usize| (seed % 256) as f32 / 255.0;
    let mut scene = Scene::with_clear(Color::rgba(0.08, 0.09, 0.12, 1.0));
    for i in 0..2000usize {
        let n = i as f32;
        let size = 12.0 + (i % 5) as f32 * 6.0;
        let rounded = i % 3 == 0;
        scene.push(DrawCommand::Quad(QuadPrimitive {
            rect: Rect::new(
                (n * 37.0) % (width - size),
                (n * 23.0) % (height - size),
                size,
                size,
            ),
            color: Color::rgba(channel(i * 7), channel(i * 13), channel(i * 29), 1.0),
            radius: if rounded { 4.0 } else { 0.0 },
            border_width: if rounded { 1.0 } else { 0.0 },
            border_color: Color::rgba(0.9, 0.9, 0.9, 1.0),
        }));
    }
    scene
}

/// 4,000 antialiased glyphs. The atlas is uploaded by `seed`, not by this scene.
fn text(uploads: Vec<AtlasUpload>) -> Scene {
    let mut scene = Scene::with_clear(Color::rgba(0.08, 0.09, 0.12, 1.0));
    for line in 0..40 {
        let glyphs = (0..100)
            .map(|i| GlyphDraw {
                x: i as f32 * 10.0,
                y: 0.0,
                width: 9.0,
                height: 14.0,
                atlas_x: 0,
                atlas_y: 0,
                atlas_page: 0,
                format: GlyphFormat::Alpha8,
            })
            .collect();
        scene.push(DrawCommand::Text(TextPrimitive {
            origin: Point::new(20.0, line as f32 * 16.0 + 20.0),
            color: Color::rgba(0.9, 0.9, 0.9, 1.0),
            glyphs,
            uploads: if line == 0 { uploads.clone() } else { vec![] },
        }));
    }
    scene
}

/// A glyph-like mask: mostly empty, some solid, some antialiased texels.
fn seed() -> Vec<AtlasUpload> {
    vec![AtlasUpload {
        page: 0,
        origin: [0, 0],
        size: [9, 14],
        format: GlyphFormat::Alpha8,
        pixels: (0..126)
            .map(|i| [0, 0, 0, 0, 96, 255, 255, 180, 0][i % 9])
            .collect(),
    }]
}

fn image() -> Scene {
    let pixels: Vec<u8> = (0..64 * 64)
        .flat_map(|i| [(i % 251) as u8, 120, 40, if i % 3 == 0 { 0 } else { 255 }])
        .collect();
    let mut scene = Scene::with_clear(Color::rgba(0.2, 0.2, 0.2, 1.0));
    scene.push(DrawCommand::Image(ImagePrimitive {
        image: Rgba8Image::new(ImageKey::new(1), 0, 64, 64, pixels).expect("image"),
        rect: Rect::new(0.0, 0.0, 1100.0, 700.0),
        fit: ImageFit::Fill,
    }));
    scene
}

fn median_ms(mut frame: impl FnMut()) -> f64 {
    let mut samples: Vec<f64> = (0..SAMPLES)
        .map(|_| {
            let start = Instant::now();
            frame();
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    samples.sort_unstable_by(f64::total_cmp);
    samples[SAMPLES / 2]
}

fn checksum(pixels: &[u32]) -> u64 {
    pixels.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &p| {
        (hash ^ u64::from(p)).wrapping_mul(0x100_0000_01b3)
    })
}

#[test]
#[ignore = "timing probe"]
fn full_redraw_cost() {
    let cases: [(&str, u32, u32, f32, Scene); 7] = [
        ("scrim 1100x700", 1100, 700, 1.0, scrim()),
        ("layer 1100x700", 1100, 700, 1.0, layer()),
        (
            "2000 quads 1100x700",
            1100,
            700,
            1.0,
            quads_2000(1100.0, 700.0),
        ),
        (
            "2000 quads 1100x760",
            1100,
            760,
            1.0,
            quads_2000(1100.0, 760.0),
        ),
        (
            "2000 quads 1100x760 @2",
            1100,
            760,
            2.0,
            quads_2000(550.0, 380.0),
        ),
        ("text 4000 glyphs", 1100, 700, 1.0, text(vec![])),
        ("image 1100x700", 1100, 700, 1.0, image()),
    ];
    for (name, width, height, scale, scene) in cases {
        let mut cpu = CpuRenderer::new(width, height, scale).expect("renderer");
        cpu.render_scene(&text(seed())).expect("seed atlas");
        cpu.render_scene(&scene).expect("scene");
        let full = median_ms(|| {
            cpu.resize(width, height, scale).expect("resize");
            cpu.render_scene(&scene).expect("scene");
        });
        let hash = checksum(cpu.pixels());
        let unchanged = median_ms(|| cpu.render_scene(&scene).expect("scene"));
        // One small quad on top that changes colour every frame.
        let mut step = 0u32;
        let mut changing = scene.clone();
        changing.push(quad(8.0, 8.0, 16.0, 16.0, Color::TRANSPARENT));
        cpu.render_scene(&changing).expect("scene");
        let mut variants = [scene.clone(), scene.clone()];
        for (i, variant) in variants.iter_mut().enumerate() {
            variant.push(quad(
                8.0,
                8.0,
                16.0,
                16.0,
                Color::rgba(i as f32, 0.5, 0.0, 1.0),
            ));
        }
        let one = median_ms(|| {
            step += 1;
            cpu.render_scene(&variants[step as usize % 2])
                .expect("scene");
        });
        println!(
            "{name:<24} full {full:>7.3} ms | unchanged {unchanged:>7.3} ms | one 16px quad {one:>7.3} ms | {hash:016x}"
        );
    }
}
