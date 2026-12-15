//! Layer damage and buffer reuse against the whole-frame compositing oracle.

use super::*;
use acmeui_core::{GlyphDraw, ImageFit, ImageKey, LayerParams, Logical, Point, Rgba8Image};

/// Small deterministic generator (xorshift64*).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    /// A coordinate that is often fractional and sometimes off the frame.
    fn coord(&mut self, extent: f32) -> f32 {
        (self.below(1_000) as f32 / 1_000.0) * (extent * 1.4) - extent * 0.2
    }
    fn color(&mut self) -> Color {
        let c = |r: &mut Self| r.below(256) as f32 / 255.0;
        let alpha = [1.0, 0.5, 0.2, 0.0][self.below(4) as usize];
        Color::rgba(c(self), c(self), c(self), alpha)
    }
}

const WIDTH: u32 = 61;
const HEIGHT: u32 = 43;

fn rect(rng: &mut Rng) -> Rect<Logical> {
    let (x, y) = (rng.coord(WIDTH as f32), rng.coord(HEIGHT as f32));
    let w = rng.below(30) as f32 + rng.below(10) as f32 / 10.0;
    let h = rng.below(30) as f32 + rng.below(10) as f32 / 10.0;
    Rect::new(x, y, w, h)
}

fn paint_command(rng: &mut Rng) -> DrawCommand {
    match rng.below(4) {
        0 => DrawCommand::Quad(QuadPrimitive {
            rect: rect(rng),
            color: rng.color(),
            radius: [0.0, 3.0, 40.0][rng.below(3) as usize],
            border_width: [0.0, 1.5][rng.below(2) as usize],
            border_color: rng.color(),
        }),
        1 => {
            let mut point = || Point::new(rng.coord(WIDTH as f32), rng.coord(HEIGHT as f32));
            let triangles = (0..3).map(|_| [point(), point(), point()]).collect();
            DrawCommand::Mesh {
                triangles,
                color: rng.color(),
            }
        }
        2 => {
            let pixels: Vec<u8> = (0..6)
                .flat_map(|i| [40 * i as u8, 200, 90, 255 - 30 * i as u8])
                .collect();
            let image = Rgba8Image::new(ImageKey::new(7), 1, 3, 2, pixels).expect("image");
            DrawCommand::Image(ImagePrimitive {
                image,
                rect: rect(rng),
                fit: if rng.below(2) == 0 {
                    ImageFit::Contain
                } else {
                    ImageFit::Fill
                },
            })
        }
        _ => {
            let origin = Point::new(rng.coord(WIDTH as f32), rng.coord(HEIGHT as f32));
            let glyphs = (0..3)
                .map(|i| GlyphDraw {
                    x: i as f32 * 4.5,
                    y: -3.0,
                    width: 4.0,
                    height: 5.0,
                    atlas_x: 0,
                    atlas_y: 0,
                    atlas_page: 0,
                    format: GlyphFormat::Alpha8,
                })
                .collect();
            DrawCommand::Text(TextPrimitive {
                origin,
                color: rng.color(),
                glyphs,
                uploads: vec![AtlasUpload {
                    page: 0,
                    origin: [0, 0],
                    size: [4, 5],
                    format: GlyphFormat::Alpha8,
                    pixels: (0..20).map(|i| (i * 13) as u8).collect(),
                }],
            })
        }
    }
}

/// A balanced scene with nested layers and clips around random draws.
fn random_scene(rng: &mut Rng) -> Scene {
    let mut scene = Scene::with_clear(rng.color());
    let mut open: Vec<bool> = Vec::new(); // true = layer, false = clip
    for _ in 0..(4 + rng.below(16)) {
        match rng.below(6) {
            0 if open.iter().filter(|layer| **layer).count() < 4 => {
                let opacity = [1.0, 0.5, 0.3, 0.0][rng.below(4) as usize];
                scene.push(DrawCommand::BeginLayer(LayerParams { opacity }));
                open.push(true);
            }
            1 if open.len() < 6 => {
                scene.push(DrawCommand::PushClip(rect(rng)));
                open.push(false);
            }
            2 => {
                if let Some(layer) = open.pop() {
                    scene.push(if layer {
                        DrawCommand::EndLayer
                    } else {
                        DrawCommand::PopClip
                    });
                }
            }
            _ => scene.push(paint_command(rng)),
        }
    }
    while let Some(layer) = open.pop() {
        scene.push(if layer {
            DrawCommand::EndLayer
        } else {
            DrawCommand::PopClip
        });
    }
    scene
}

fn oracle(scene: &Scene, scale: f32) -> Vec<u32> {
    let mut cpu = CpuRenderer::new(WIDTH, HEIGHT, scale).expect("renderer");
    cpu.full_layer_damage = true;
    cpu.render_scene(scene).expect("oracle renders");
    cpu.pixels().to_vec()
}

#[test]
fn damaged_layers_match_whole_frame_compositing() {
    let mut rng = Rng(0x5eed_1234_abcd_0001);
    for scale in [1.0, 1.25, 2.0] {
        // One renderer for all scenes: pooled buffers must come back clean.
        let mut reused = CpuRenderer::new(WIDTH, HEIGHT, scale).expect("renderer");
        let mut layered = 0;
        for index in 0..400 {
            let scene = random_scene(&mut rng);
            layered += usize::from(
                scene
                    .commands()
                    .iter()
                    .any(|c| matches!(c, DrawCommand::BeginLayer(_))),
            );
            reused.render_scene(&scene).expect("scene renders");
            assert!(
                reused.pixels() == oracle(&scene, scale).as_slice(),
                "scale {scale}, scene {index}: {:?}",
                scene.commands()
            );
        }
        assert!(layered > 100, "only {layered} scenes had layers");
    }
}

#[test]
fn layer_buffers_are_reused_then_released_to_the_frame_depth() {
    let nested = |depth: usize| {
        let mut scene = Scene::new();
        for _ in 0..depth {
            scene.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
        }
        scene.push(DrawCommand::Quad(QuadPrimitive {
            rect: Rect::new(2.0, 2.0, 4.0, 4.0),
            color: Color::rgba(1.0, 0.0, 0.0, 1.0),
            radius: 0.0,
            border_width: 0.0,
            border_color: Color::rgba(0.0, 0.0, 0.0, 0.0),
        }));
        for _ in 0..depth {
            scene.push(DrawCommand::EndLayer);
        }
        scene
    };
    let mut cpu = CpuRenderer::new(16, 16, 1.0).expect("renderer");
    cpu.render_scene(&nested(3)).expect("renders");
    assert_eq!(cpu.layer_pool.free_len(), 3);
    let first = cpu.pixels().to_vec();
    cpu.render_scene(&nested(3)).expect("renders");
    assert_eq!(
        cpu.layer_pool.free_len(),
        3,
        "buffers are reused, not added"
    );
    assert_eq!(cpu.pixels(), first.as_slice());
    cpu.render_scene(&nested(1)).expect("renders");
    assert_eq!(
        cpu.layer_pool.free_len(),
        1,
        "a shallower frame releases the rest"
    );
    cpu.render_scene(&Scene::new()).expect("renders");
    assert_eq!(cpu.layer_pool.free_len(), 0);

    cpu.render_scene(&nested(2)).expect("renders");
    cpu.resize(20, 16, 1.0).expect("resize");
    assert_eq!(
        cpu.layer_pool.free_len(),
        0,
        "resize drops mismatched buffers"
    );
    cpu.render_scene(&nested(2)).expect("renders after resize");
}

#[test]
fn draws_outside_the_frame_leave_no_damage() {
    let mut layer = layer::Layer {
        opacity: 1.0,
        pixels: vec![0; 16],
        damage: None,
    };
    let offscreen = DrawCommand::Quad(QuadPrimitive {
        rect: Rect::new(100.0, 100.0, 4.0, 4.0),
        color: Color::rgba(1.0, 0.0, 0.0, 1.0),
        radius: 0.0,
        border_width: 0.0,
        border_color: Color::rgba(0.0, 0.0, 0.0, 0.0),
    });
    assert!(command_damage(&offscreen, 1.0, None, 4, 4).is_none());
    let mut target = vec![7u32; 16];
    assert!(layer.composite_into(&mut target, 4).is_none());
    assert_eq!(target, vec![7u32; 16]);
}
