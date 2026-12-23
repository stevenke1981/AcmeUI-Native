//! Incremental redraw against full redraw over long random frame sequences.

use super::frame_diff::{DamageList, MAX_RECTS};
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
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
    fn unit(&mut self) -> f32 {
        self.below(1 << 20) as f32 / (1 << 20) as f32
    }
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
    fn color(&mut self) -> Color {
        let alpha = self.pick(&[1.0, 1.0, 0.5, 0.2, 0.0]);
        Color::rgba(self.unit(), self.unit(), self.unit(), alpha)
    }
    /// Logical geometry around a 96 x 64 frame, often fractional.
    fn rect(&mut self) -> Rect<Logical> {
        let size = self.pick(&[20.0, 20.0, 20.0, 20.0, 20.0, 20.0, 20.0, 90.0]);
        Rect::new(
            self.unit() * 110.0 - 14.0,
            self.unit() * 74.0 - 10.0,
            (self.unit() * size * 4.0).round() / 4.0,
            (self.unit() * size * 4.0).round() / 4.0,
        )
    }
    fn clip_rect(&mut self) -> Rect<Logical> {
        Rect::new(
            (self.unit() * 120.0 - 40.0).round() / 4.0,
            (self.unit() * 80.0 - 30.0).round() / 4.0,
            20.0 + self.unit() * 90.0,
            15.0 + self.unit() * 60.0,
        )
    }
    fn point(&mut self) -> Point<Logical> {
        Point::new(self.unit() * 110.0 - 14.0, self.unit() * 74.0 - 10.0)
    }
    fn nudge(&mut self) -> f32 {
        self.pick(&[-9.0, -1.0, -0.25, 0.25, 1.0, 9.0])
    }
}

/// Atlas columns that glyphs read and uploads rewrite.
const SLOTS: [u32; 3] = [0, 6, 12];
const FORMATS: [GlyphFormat; 2] = [GlyphFormat::Alpha8, GlyphFormat::Rgba8];

fn upload(rng: &mut Rng, format: GlyphFormat, slot: u32) -> AtlasUpload {
    AtlasUpload {
        page: 0,
        origin: [slot, 0],
        size: [5, 6],
        format,
        pixels: (0..30 * bytes_per_pixel(format))
            .map(|_| rng.pick(&[0, 90, 180, 255, 255]))
            .collect(),
    }
}

fn glyph(rng: &mut Rng, index: usize) -> GlyphDraw {
    GlyphDraw {
        x: index as f32 * 5.5,
        y: rng.unit() * 3.0,
        width: 5.0,
        height: 6.0,
        atlas_x: rng.pick(&SLOTS),
        atlas_y: 0,
        atlas_page: 0,
        format: rng.pick(&FORMATS),
    }
}

fn image(rng: &mut Rng, key: u64) -> Rgba8Image {
    let pixels: Vec<u8> = (0..3 * 2 * 4)
        .map(|_| rng.pick(&[0, 90, 200, 255, 255]))
        .collect();
    Rgba8Image::new(ImageKey::new(key), 0, 3, 2, pixels).expect("image")
}

fn leaf(rng: &mut Rng, images: &[Rgba8Image]) -> DrawCommand {
    match rng.below(6) {
        0 | 1 => DrawCommand::Quad(QuadPrimitive {
            rect: rng.rect(),
            color: rng.color(),
            radius: rng.pick(&[0.0, 0.0, 3.0, 40.0]),
            border_width: rng.pick(&[0.0, 0.0, 1.5]),
            border_color: rng.color(),
        }),
        2 => DrawCommand::Mesh {
            triangles: (0..1 + rng.below(3))
                .map(|_| {
                    let a = rng.point();
                    let b = Point::new(a.x.get() + rng.unit() * 25.0, a.y.get() + 4.0);
                    let c = Point::new(a.x.get() - 3.0, a.y.get() + rng.unit() * 25.0);
                    [a, b, c]
                })
                .collect(),
            color: rng.color(),
        },
        3 => DrawCommand::Image(ImagePrimitive {
            image: images[rng.below(images.len())].clone(),
            rect: rng.rect(),
            fit: rng.pick(&[ImageFit::Contain, ImageFit::Fill]),
        }),
        _ => DrawCommand::Text(TextPrimitive {
            origin: rng.point(),
            color: rng.color(),
            glyphs: (0..1 + rng.below(5)).map(|i| glyph(rng, i)).collect(),
            uploads: Vec::new(),
        }),
    }
}

#[derive(Clone)]
enum Node {
    Draw(DrawCommand),
    Clip(Rect<Logical>, Vec<Node>),
    Layer(f32, Vec<Node>),
}

fn opacity(rng: &mut Rng) -> f32 {
    if rng.chance(1) {
        f32::NAN
    } else {
        rng.pick(&[1.0, 0.7, 0.5, 0.25, 0.0])
    }
}

fn node(rng: &mut Rng, images: &[Rgba8Image]) -> Node {
    match rng.below(14) {
        0 => Node::Clip(rng.clip_rect(), vec![node(rng, images), node(rng, images)]),
        1 => Node::Layer(
            opacity(rng),
            vec![Node::Draw(leaf(rng, images)), Node::Draw(leaf(rng, images))],
        ),
        _ => Node::Draw(leaf(rng, images)),
    }
}

fn emit(nodes: &[Node], out: &mut Vec<DrawCommand>) {
    for node in nodes {
        match node {
            Node::Draw(command) => out.push(command.clone()),
            Node::Clip(rect, children) => {
                out.push(DrawCommand::PushClip(*rect));
                emit(children, out);
                out.push(DrawCommand::PopClip);
            }
            Node::Layer(opacity, children) => {
                out.push(DrawCommand::BeginLayer(LayerParams { opacity: *opacity }));
                emit(children, out);
                out.push(DrawCommand::EndLayer);
            }
        }
    }
}

fn containers(nodes: &[Node]) -> usize {
    nodes.iter().fold(1, |count, node| match node {
        Node::Draw(_) => count,
        Node::Clip(_, children) | Node::Layer(_, children) => count + containers(children),
    })
}

fn container<'a>(nodes: &'a mut Vec<Node>, index: &mut usize) -> Option<&'a mut Vec<Node>> {
    if *index == 0 {
        return Some(nodes);
    }
    *index -= 1;
    for node in nodes {
        if let Node::Clip(_, children) | Node::Layer(_, children) = node
            && let Some(found) = container(children, index)
        {
            return Some(found);
        }
    }
    None
}

fn change(rng: &mut Rng, images: &[Rgba8Image], node: &mut Node) {
    match node {
        Node::Clip(rect, _) => *rect = rng.clip_rect(),
        Node::Layer(value, _) => *value = opacity(rng),
        Node::Draw(DrawCommand::Quad(quad)) => match rng.below(4) {
            0 => {
                let (x, y) = (quad.rect.origin.x.get(), quad.rect.origin.y.get());
                let (w, h) = (quad.rect.size.width.get(), quad.rect.size.height.get());
                quad.rect = Rect::new(x + rng.nudge(), y + rng.nudge(), w, h);
            }
            1 => quad.color = rng.color(),
            2 => quad.radius = rng.pick(&[0.0, 2.0, 7.0]),
            _ => quad.border_color = rng.color(),
        },
        Node::Draw(DrawCommand::Mesh { triangles, color }) => {
            if rng.chance(50) {
                *color = rng.color();
            } else {
                triangles[0][0] = rng.point();
            }
        }
        Node::Draw(DrawCommand::Image(primitive)) => match rng.below(3) {
            0 => primitive.rect = rng.rect(),
            // New pixels under the same key and revision.
            1 => primitive.image = image(rng, primitive.image.key().get()),
            _ => primitive.image = images[rng.below(images.len())].clone(),
        },
        Node::Draw(DrawCommand::Text(text)) => match rng.below(4) {
            0 => text.color = rng.color(),
            1 => {
                let (x, y) = (text.origin.x.get(), text.origin.y.get());
                text.origin = Point::new(x + rng.nudge(), y + rng.nudge());
            }
            2 => {
                let at = rng.below(text.glyphs.len().max(1));
                if let Some(glyph) = text.glyphs.get_mut(at) {
                    glyph.atlas_x = rng.pick(&SLOTS);
                }
            }
            _ => text.glyphs.push(glyph(rng, text.glyphs.len())),
        },
        Node::Draw(_) => {}
    }
}

fn mutate(rng: &mut Rng, images: &[Rgba8Image], root: &mut Vec<Node>) {
    let mut index = rng.below(containers(root));
    let layers = {
        let mut commands = Vec::new();
        emit(root, &mut commands);
        commands
            .iter()
            .filter(|c| matches!(c, DrawCommand::BeginLayer(_)))
            .count()
    };
    let nodes = container(root, &mut index).expect("counted container");
    if nodes.len() < 2 || (nodes.len() < 12 && rng.chance(12)) {
        let at = rng.below(nodes.len() + 1);
        let new = node(rng, images);
        if layers < 5 || !matches!(new, Node::Layer(..)) {
            nodes.insert(at, new);
        }
        return;
    }
    let at = rng.below(nodes.len());
    match rng.below(20) {
        0 | 1 => {
            nodes.remove(at);
        }
        2 => {
            let other = rng.below(nodes.len());
            nodes.swap(at, other);
        }
        3 => {
            let inner = vec![nodes.remove(at)];
            let wrapped = if layers < 5 && rng.chance(50) {
                Node::Layer(opacity(rng), inner)
            } else {
                Node::Clip(rng.clip_rect(), inner)
            };
            nodes.insert(at, wrapped);
        }
        4 | 5 => {
            if matches!(nodes[at], Node::Clip(..) | Node::Layer(..))
                && let Node::Clip(_, children) | Node::Layer(_, children) = nodes.remove(at)
            {
                nodes.splice(at..at, children);
            }
        }
        _ => change(rng, images, &mut nodes[at]),
    }
}

/// Put one upload into a text command of its own, or into one already there.
fn inject_upload(rng: &mut Rng, commands: &mut Vec<DrawCommand>) {
    let new = {
        let (format, slot) = (rng.pick(&FORMATS), rng.pick(&SLOTS));
        upload(rng, format, slot)
    };
    let texts: Vec<usize> = (0..commands.len())
        .filter(|&i| matches!(commands[i], DrawCommand::Text(_)))
        .collect();
    if !texts.is_empty() && rng.chance(50) {
        if let DrawCommand::Text(text) = &mut commands[rng.pick(&texts)] {
            text.uploads.push(new);
        }
        return;
    }
    let middle = rng.below(commands.len() + 1);
    let at = rng.pick(&[0, commands.len(), middle]);
    commands.insert(
        at,
        DrawCommand::Text(TextPrimitive {
            origin: Point::new(0.0, 0.0),
            color: Color::rgba(1.0, 1.0, 1.0, 1.0),
            glyphs: Vec::new(),
            uploads: vec![new],
        }),
    );
}

fn scene(clear: Color, commands: &[DrawCommand]) -> Scene {
    let mut scene = Scene::with_clear(clear);
    for command in commands {
        scene.push(command.clone());
    }
    scene
}

/// The renderer under test and a twin that always redraws everything.
struct Twins {
    incremental: CpuRenderer,
    full: CpuRenderer,
}

impl Twins {
    fn new(width: u32, height: u32, scale: f32) -> Self {
        let incremental = CpuRenderer::new(width, height, scale).expect("renderer");
        let mut full = CpuRenderer::new(width, height, scale).expect("renderer");
        full.force_full = true;
        Self { incremental, full }
    }
    fn resize(&mut self, width: u32, height: u32, scale: f32) {
        self.incremental
            .resize(width, height, scale)
            .expect("resize");
        self.full.resize(width, height, scale).expect("resize");
    }
    fn render(&mut self, scene: &Scene) -> bool {
        let result = self.incremental.render_scene(scene);
        assert_eq!(result, self.full.render_scene(scene));
        result.is_ok()
    }
    fn agree(&self) -> bool {
        self.incremental.pixels() == self.full.pixels()
            && self.incremental.framebuffer == self.full.framebuffer
    }
}

#[test]
fn random_frame_sequences_match_full_redraws() {
    let (mut idle, mut partial, mut full, mut partial_layered) = (0, 0, 0, 0);
    for seed in 1..=8u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let images: Vec<Rgba8Image> = (0..3).map(|key| image(&mut rng, key)).collect();
        let mut twins = Twins::new(96, 64, 1.0);
        let mut clear = rng.color();
        let mut root: Vec<Node> = (0..10).map(|_| node(&mut rng, &images)).collect();
        for step in 0..500 {
            let mut inject = step == 0;
            let (width, height) = twins.full.dimensions();
            if rng.chance(if width * height < 100 { 40 } else { 3 }) {
                let (w, h) = rng.pick(&[
                    (96, 64),
                    (96, 64),
                    (96, 64),
                    (70, 90),
                    (130, 40),
                    (1, 1),
                    (0, 0),
                ]);
                twins.resize(w, h, rng.pick(&[1.0, 1.0, 1.0, 1.25, 2.0]));
            }
            if rng.chance(3) {
                clear = rng.color();
            }
            if rng.chance(4) {
                inject = true;
            }
            if rng.chance(2) {
                let mut bad = scene(rng.color(), &[]);
                bad.push(DrawCommand::PopClip);
                assert!(!twins.render(&bad));
                assert!(twins.agree(), "seed {seed} step {step}: rejected scene");
            }
            if rng.chance(90) {
                for _ in 0..rng.pick(&[1, 1, 1, 2, 3]) {
                    mutate(&mut rng, &images, &mut root);
                }
            }
            let mut commands = Vec::new();
            emit(&root, &mut commands);
            if commands.len() > 45 {
                root.truncate(root.len() / 2);
            }
            if step == 0 {
                for format in FORMATS {
                    for slot in SLOTS {
                        commands.insert(
                            0,
                            DrawCommand::Text(TextPrimitive {
                                origin: Point::new(0.0, 0.0),
                                color: Color::TRANSPARENT,
                                glyphs: Vec::new(),
                                uploads: vec![upload(&mut rng, format, slot)],
                            }),
                        );
                    }
                }
            } else if inject {
                inject_upload(&mut rng, &mut commands);
            }
            assert!(twins.render(&scene(clear, &commands)));
            assert!(
                twins.agree(),
                "seed {seed} step {step}: {:?} scale {} {commands:?}",
                twins.full.dimensions(),
                twins.full.scale_factor,
            );
            let (width, height) = twins.incremental.dimensions();
            let redrawn = twins.incremental.redrawn_pixels;
            if redrawn == 0 {
                idle += 1;
            } else if redrawn < (width * height) as usize {
                partial += 1;
                partial_layered += usize::from(
                    commands
                        .iter()
                        .any(|c| matches!(c, DrawCommand::BeginLayer(_))),
                );
            } else {
                full += 1;
            }
        }
    }
    // The sequences must exercise every path often.
    println!("idle {idle}, partial {partial} ({partial_layered} with layers), full {full}");
    assert!(idle > 500, "{idle}");
    assert!(partial > 1000, "{partial}");
    assert!(partial_layered > 500, "{partial_layered}");
    assert!(full > 500, "{full}");
}

const SENTINEL: u32 = 0x5a5a_5a5a;

fn quad(rect: Rect<Logical>, color: Color) -> DrawCommand {
    DrawCommand::Quad(QuadPrimitive {
        rect,
        color,
        radius: 0.0,
        border_width: 0.0,
        border_color: Color::TRANSPARENT,
    })
}

fn red() -> Color {
    Color::rgba(1.0, 0.0, 0.0, 1.0)
}

fn blue() -> Color {
    Color::rgba(0.0, 0.0, 1.0, 1.0)
}

/// Quads, a mesh, an image, text, a clip and a layer around one 8 x 8 quad.
fn busy_page(small: Color, x: f32) -> Scene {
    let mut rng = Rng(77);
    let images = [image(&mut rng, 1)];
    let mut commands = vec![
        quad(
            Rect::new(0.0, 0.0, 200.0, 150.0),
            Color::rgba(0.2, 0.3, 0.4, 1.0),
        ),
        DrawCommand::PushClip(Rect::new(4.5, 4.5, 180.0, 130.0)),
        DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }),
        quad(
            Rect::new(10.0, 10.0, 150.0, 100.0),
            Color::rgba(1.0, 1.0, 1.0, 0.5),
        ),
        quad(Rect::new(x, 40.0, 8.0, 8.0), small),
        DrawCommand::EndLayer,
        DrawCommand::PopClip,
    ];
    commands.extend((0..30).map(|_| leaf(&mut Rng(rng.next() | 1), &images)));
    // On top of the random draws, so that its pixels are visible.
    commands.push(quad(Rect::new(x, 90.0, 8.0, 8.0), small));
    // The images are rebuilt on each call; keep this one stable.
    let stable = stable_image();
    for command in &mut commands {
        if let DrawCommand::Image(primitive) = command {
            primitive.image = stable.clone();
        }
    }
    scene(Color::rgba(0.0, 0.0, 0.0, 1.0), &commands)
}

fn stable_image() -> Rgba8Image {
    thread_local! {
        static IMAGE: Rgba8Image = image(&mut Rng(5), 9);
    }
    IMAGE.with(Rgba8Image::clone)
}

fn poison(cpu: &mut CpuRenderer) {
    cpu.framebuffer.fill(SENTINEL);
    cpu.output.fill(SENTINEL);
}

/// Every pixel inside `areas` equals a fresh render; every other one is untouched.
fn assert_only_redrawn(cpu: &CpuRenderer, scene: &Scene, areas: &[[usize; 4]]) {
    let mut fresh = CpuRenderer::new(cpu.width, cpu.height, cpu.scale_factor).expect("renderer");
    fresh.render_scene(scene).expect("renders");
    let width = cpu.width as usize;
    for (index, (&pixel, &want)) in cpu.output.iter().zip(&fresh.output).enumerate() {
        let (x, y) = (index % width, index / width);
        let inside = areas
            .iter()
            .any(|a| x >= a[0] && x < a[2] && y >= a[1] && y < a[3]);
        let expected = if inside { want } else { SENTINEL };
        assert_eq!(pixel, expected, "pixel ({x}, {y}) inside {inside}");
        let framebuffer = cpu.framebuffer[index];
        assert_eq!(framebuffer == SENTINEL, !inside, "framebuffer ({x}, {y})");
    }
}

#[test]
fn unchanged_frame_does_no_work_and_a_change_touches_only_its_area() {
    let mut cpu = CpuRenderer::new(200, 150, 1.0).expect("renderer");
    cpu.render_scene(&busy_page(red(), 20.0)).expect("renders");
    assert_eq!(cpu.redrawn_pixels, 200 * 150);

    poison(&mut cpu);
    cpu.render_scene(&busy_page(red(), 20.0)).expect("renders");
    assert_eq!(cpu.redrawn_pixels, 0);
    assert!(cpu.output.iter().all(|&p| p == SENTINEL));
    assert!(cpu.framebuffer.iter().all(|&p| p == SENTINEL));

    // Recoloured: the two 8 x 8 quads, one pixel wider on every side.
    let recoloured = busy_page(blue(), 20.0);
    cpu.render_scene(&recoloured).expect("renders");
    assert_eq!(cpu.redrawn_pixels, 2 * 10 * 10);
    assert_only_redrawn(&cpu, &recoloured, &[[19, 39, 29, 49], [19, 89, 29, 99]]);

    // Moved: the old and the new places.
    poison(&mut cpu);
    let moved = busy_page(blue(), 120.0);
    cpu.render_scene(&moved).expect("renders");
    assert_eq!(cpu.redrawn_pixels, 4 * 10 * 10);
    assert_only_redrawn(
        &cpu,
        &moved,
        &[
            [19, 39, 29, 49],
            [19, 89, 29, 99],
            [119, 39, 129, 49],
            [119, 89, 129, 99],
        ],
    );
}

#[test]
fn resize_and_rejected_scenes_force_a_full_redraw() {
    let page = busy_page(red(), 20.0);
    let mut cpu = CpuRenderer::new(200, 150, 1.0).expect("renderer");
    cpu.render_scene(&page).expect("renders");
    let first = cpu.pixels().to_vec();

    cpu.resize(200, 150, 1.0).expect("resize");
    cpu.render_scene(&page).expect("renders");
    assert_eq!(cpu.redrawn_pixels, 200 * 150);

    let mut bad = Scene::with_clear(blue());
    bad.push(DrawCommand::PopClip);
    assert!(cpu.render_scene(&bad).is_err());
    assert_eq!(cpu.pixels(), first.as_slice());
    cpu.render_scene(&page).expect("renders");
    assert_eq!(cpu.redrawn_pixels, 200 * 150);
    assert_eq!(cpu.pixels(), first.as_slice());
}

#[test]
fn equal_pixels_in_new_buffers_redraw_nothing() {
    // Side by side, under one key and revision, each built anew for every scene.
    let scene = |levels: &[u8]| {
        let mut scene = Scene::new();
        for (at, &level) in levels.iter().enumerate() {
            let pixels = [level, 0, 0, 255].repeat(16);
            scene.push(DrawCommand::Image(ImagePrimitive {
                image: Rgba8Image::new(ImageKey::new(1), 0, 4, 4, pixels).expect("image"),
                rect: Rect::new(at as f32 * 8.0, 0.0, 4.0, 4.0),
                fit: ImageFit::Fill,
            }));
        }
        scene
    };
    let mut cpu = CpuRenderer::new(64, 8, 1.0).expect("renderer");
    let draw = |cpu: &mut CpuRenderer, levels: &[u8]| {
        cpu.render_scene(&scene(levels)).expect("renders");
        let mut fresh = CpuRenderer::new(64, 8, 1.0).expect("renderer");
        fresh.render_scene(&scene(levels)).expect("renders");
        assert_eq!(cpu.pixels(), fresh.pixels(), "{levels:?}");
        cpu.redrawn_pixels
    };
    assert_eq!(draw(&mut cpu, &[10, 20]), 64 * 8);
    for _ in 0..3 {
        assert_eq!(draw(&mut cpu, &[10, 20]), 0);
    }
    // Both pixel sets are known, but not at these places.
    assert!(draw(&mut cpu, &[20, 10]) > 0);
    // One image changes: only its place, one pixel wider on every side.
    assert_eq!(draw(&mut cpu, &[20, 30]), 6 * 5);
    // One leaves and returns, so images are no longer found by their position.
    assert!(draw(&mut cpu, &[30]) > 0);
    assert!(draw(&mut cpu, &[20, 30]) > 0);
    assert_eq!(draw(&mut cpu, &[20, 30]), 0);
}

#[test]
fn new_pixels_under_the_same_key_and_revision_are_drawn() {
    let mut cpu = CpuRenderer::new(8, 8, 1.0).expect("renderer");
    // Each scene is dropped before the next image is allocated, so without the
    // renderer's own reference the allocator could reuse the address.
    for level in 0..=255u8 {
        let pixels = [level, 0, 0, 255].repeat(16);
        let image = Rgba8Image::new(ImageKey::new(1), 0, 4, 4, pixels).expect("image");
        let mut scene = Scene::new();
        scene.push(DrawCommand::Image(ImagePrimitive {
            image,
            rect: Rect::new(0.0, 0.0, 8.0, 8.0),
            fit: ImageFit::Fill,
        }));
        cpu.render_scene(&scene).expect("renders");
        assert_eq!(cpu.pixels()[0], u32::from(level) << 16, "level {level}");
    }
}

fn one_texel_text(x: f32, uploads: Vec<AtlasUpload>) -> DrawCommand {
    DrawCommand::Text(TextPrimitive {
        origin: Point::new(x, 0.0),
        color: Color::rgba(1.0, 1.0, 1.0, 1.0),
        glyphs: vec![GlyphDraw {
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0,
            atlas_x: 0,
            atlas_y: 0,
            atlas_page: 0,
            format: GlyphFormat::Alpha8,
        }],
        uploads,
    })
}

fn texel(level: u8) -> AtlasUpload {
    AtlasUpload {
        page: 0,
        origin: [0, 0],
        size: [1, 1],
        format: GlyphFormat::Alpha8,
        pixels: vec![level],
    }
}

#[test]
fn texels_rewritten_after_they_were_drawn_show_in_the_next_frame() {
    let black = Color::rgba(0.0, 0.0, 0.0, 1.0);
    let mut cpu = CpuRenderer::new(2, 1, 1.0).expect("renderer");
    let rewriting = [
        one_texel_text(0.0, vec![texel(255)]),
        one_texel_text(1.0, vec![texel(128)]),
    ];
    cpu.render_scene(&scene(black, &rewriting))
        .expect("renders");
    assert_eq!(cpu.pixels(), &[0x00ff_ffff, 0x0080_8080]);

    let settled = [one_texel_text(0.0, vec![]), one_texel_text(1.0, vec![])];
    cpu.render_scene(&scene(black, &settled)).expect("renders");
    assert_eq!(cpu.pixels(), &[0x0080_8080, 0x0080_8080]);
    cpu.render_scene(&scene(black, &settled)).expect("renders");
    assert_eq!(cpu.redrawn_pixels, 0);
}

#[test]
fn uploads_ahead_of_their_draws_leave_the_next_frame_free() {
    let black = Color::rgba(0.0, 0.0, 0.0, 1.0);
    let mut cpu = CpuRenderer::new(2, 1, 1.0).expect("renderer");
    cpu.render_scene(&scene(black, &[one_texel_text(0.0, vec![texel(255)])]))
        .expect("renders");
    assert_eq!(cpu.redrawn_pixels, 2);
    cpu.render_scene(&scene(black, &[one_texel_text(0.0, vec![])]))
        .expect("renders");
    assert_eq!(cpu.redrawn_pixels, 0);
}

#[test]
fn nan_layer_opacity_matches_a_full_redraw() {
    let layered = |second: bool| {
        let mut commands = vec![
            DrawCommand::BeginLayer(LayerParams { opacity: f32::NAN }),
            quad(Rect::new(0.0, 0.0, 2.0, 2.0), red()),
        ];
        if second {
            commands.push(quad(Rect::new(20.0, 20.0, 2.0, 2.0), red()));
        }
        commands.push(DrawCommand::EndLayer);
        scene(blue(), &commands)
    };
    let mut twins = Twins::new(32, 32, 1.0);
    for second in [true, false, true] {
        assert!(twins.render(&layered(second)));
        assert!(twins.agree());
    }
}

#[test]
fn damage_rectangles_stay_disjoint_bounded_and_cover_every_addition() {
    let mut rng = Rng(0xfeed);
    for _ in 0..400 {
        let mut list = DamageList::default();
        let mut wanted = vec![false; 64 * 64];
        for _ in 0..rng.below(40) {
            let (left, top) = (rng.below(60), rng.below(60));
            let rect = Damage {
                left,
                top,
                right: left + 1 + rng.below(4),
                bottom: top + 1 + rng.below(4),
            };
            list.add(Some(rect));
            for row in rect.rows(64) {
                wanted[row].fill(true);
            }
        }
        let rects = list.as_slice();
        assert!(rects.len() <= MAX_RECTS);
        for (i, a) in rects.iter().enumerate() {
            assert!(rects[i + 1..].iter().all(|b| a.intersect(*b).is_none()));
        }
        let mut covered = vec![false; 64 * 64];
        for rect in rects {
            for row in rect.rows(64) {
                covered[row].fill(true);
            }
        }
        assert!(wanted.iter().zip(&covered).all(|(&w, &c)| c || !w));
    }
}
