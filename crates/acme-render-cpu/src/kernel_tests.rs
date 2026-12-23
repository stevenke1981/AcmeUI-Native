//! The fast pixel loops against [`blend`] and against per-pixel reference loops.

use super::kernel::{Compositor, OpaqueTable, SpanFill, TABLE_MIN_PIXELS};
use super::*;
use acmeui_core::{GlyphDraw, ImageFit, ImageKey, Point, Rgba8Image};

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
    fn unit(&mut self) -> f32 {
        self.below(1 << 20) as f32 / (1 << 20) as f32
    }
    /// Often fractional, sometimes on a pixel edge or centre, sometimes outside.
    fn coord(&mut self, extent: f32) -> f32 {
        let value = self.unit() * extent * 1.4 - extent * 0.2;
        match self.below(4) {
            0 => value.floor(),
            1 => value.floor() + 0.5,
            _ => value,
        }
    }
    fn pixel(&mut self) -> u32 {
        let value = self.next() as u32;
        match self.below(4) {
            0 => value | 0xff00_0000,
            1 => value & 0x00ff_ffff,
            _ => value,
        }
    }
    /// A row made of short runs, so that repeated pairs occur.
    fn row(&mut self, len: usize) -> Vec<u32> {
        let mut row = Vec::with_capacity(len);
        while row.len() < len {
            let pixel = match self.below(5) {
                0 => 0,
                1 => 0xff20_4060,
                _ => self.pixel(),
            };
            for _ in 0..=self.below(6) {
                row.push(pixel);
            }
        }
        row.truncate(len);
        row
    }
}

/// `blend` as first written, with `f32::round`. The kernels and the faster
/// rounding must give these bytes.
fn reference_blend(dst: u32, src: u32, opacity: f32) -> u32 {
    let opacity = opacity.clamp(0.0, 1.0);
    if opacity <= 0.0 {
        return dst;
    }
    if opacity == 1.0 && (src >> 24) == 255 {
        return src;
    }
    let sa = ((src >> 24) & 255) as f32 * opacity;
    if sa <= 0.0 {
        return dst;
    }
    let da = ((dst >> 24) & 255) as f32;
    let out_a = sa + da * (1.0 - sa / 255.0);
    if out_a <= 0.0 {
        return 0;
    }
    let c = |shift: u32| {
        let s = ((src >> shift) & 255u32) as f32;
        let d = ((dst >> shift) & 255u32) as f32;
        ((s * sa + d * da * (1.0 - sa / 255.0)) / out_a).round() as u32
    };
    ((out_a.round() as u32) << 24) | (c(16) << 16) | (c(8) << 8) | c(0)
}

#[test]
fn round_u32_equals_round() {
    let check = |bits: u32| {
        let value = f32::from_bits(bits);
        assert_eq!(round_u32(value), value.round() as u32, "{value:?}");
    };
    // Every neighbour of every integer and every half `blend` can produce.
    for half in 0..=512u32 {
        let bits = (half as f32 * 0.5).to_bits();
        for offset in 0..=4 {
            check(bits.wrapping_add(offset));
            check(bits.wrapping_sub(offset));
        }
    }
    // A sparse walk over every sign and exponent, NaN and infinity included.
    (0..=u32::MAX).step_by(1009).for_each(check);
}

#[test]
fn blend_on_opaque_pixels_equals_the_reference_for_every_input() {
    // Each channel goes through every alpha, source and destination value.
    for a in 0..=255_u32 {
        for s in 0..=255_u32 {
            for d in 0..=255_u32 {
                let src = a << 24 | s << 16 | (s ^ 0x55) << 8 | (255 - s);
                let dst = 0xff00_0000 | d << 16 | (255 - d) << 8 | (d ^ 0xaa);
                assert_eq!(
                    blend(dst, src, 1.0),
                    reference_blend(dst, src, 1.0),
                    "{src:08x} on {dst:08x}"
                );
            }
        }
    }
}

#[test]
fn blend_equals_the_reference_on_random_input() {
    let mut rng = Rng(0x1234_2222_3333_4441);
    let fixed = [1.0, 0.0, 0.5, 1.0 / 255.0, 0.999_999, 2.0, -1.0, f32::NAN];
    for round in 0..400_000 {
        let opacity = fixed.get(round % 16).copied().unwrap_or_else(|| rng.unit());
        let (dst, src) = (rng.pixel(), rng.pixel());
        assert_eq!(
            blend(dst, src, opacity),
            reference_blend(dst, src, opacity),
            "{dst:08x} {src:08x} {opacity}"
        );
    }
}

/// Opaque destinations that walk every value of every channel independently.
fn every_opaque_value() -> impl Iterator<Item = u32> {
    (0..256u32).map(|v| 0xff00_0000 | v << 16 | (255 - v) << 8 | (v * 7 % 256))
}

#[test]
fn opaque_table_equals_blend_for_every_channel_value() {
    let mut rng = Rng(0x1111_2222_3333_4441);
    for alpha in 0..=255u32 {
        for colour in [0, 0x00ff_ffff, 0x0080_7f01, rng.next() as u32 & 0x00ff_ffff] {
            let src = alpha << 24 | colour;
            let table = OpaqueTable::new(src);
            for dst in every_opaque_value() {
                assert_eq!(
                    table.apply(dst),
                    blend(dst, src, 1.0),
                    "src {src:08x} dst {dst:08x}"
                );
            }
        }
    }
}

#[test]
fn span_fill_equals_blend_with_and_without_the_table() {
    let mut rng = Rng(0x5151_2222_3333_4441);
    for round in 0..3_000 {
        let alpha = [0, 1, 2, 127, 128, 254, 255, rng.below(256) as u32][rng.below(8) as usize];
        let src = alpha << 24 | (rng.next() as u32 & 0x00ff_ffff);
        let area = [0, TABLE_MIN_PIXELS - 1, TABLE_MIN_PIXELS, 1 << 20][round % 4];
        let mut fill = SpanFill::new(src, area);
        // Several spans of one shape share the memo and the table.
        for _ in 0..4 {
            let len = 1 + rng.below(80) as usize;
            let mut pixels = rng.row(len);
            let want: Vec<u32> = pixels.iter().map(|&dst| blend(dst, src, 1.0)).collect();
            fill.paint(&mut pixels);
            assert_eq!(pixels, want, "src {src:08x} area {area}");
        }
    }
}

#[test]
fn compositor_equals_blend_at_every_opacity() {
    let mut rng = Rng(0x7777_2222_3333_4441);
    let fixed = [
        0.0,
        -0.0,
        -1.0,
        0.000_1,
        1.0 / 255.0,
        0.3,
        0.5,
        0.999_999,
        1.0,
        7.0,
        f32::INFINITY,
        f32::NAN,
    ];
    for round in 0..600 {
        let opacity = fixed.get(round % 24).copied().unwrap_or_else(|| rng.unit());
        let mut compositor = Compositor::new(opacity);
        for _ in 0..4 {
            let len = 256 + rng.below(64) as usize;
            let source = rng.row(len);
            let mut target = rng.row(len);
            for (dst, value) in target.iter_mut().zip(every_opaque_value()) {
                if rng.below(2) == 0 {
                    *dst = value;
                }
            }
            let want: Vec<u32> = target
                .iter()
                .zip(&source)
                .map(|(&dst, &src)| blend(dst, src, opacity))
                .collect();
            compositor.row(&mut target, &source);
            assert_eq!(target, want, "opacity {opacity}");
        }
    }
}

fn reference_present(pixel: u32) -> u32 {
    let a = (pixel >> 24) & 255;
    let scaled = |shift: u32| ((pixel >> shift) & 255) * a / 255;
    match a {
        255 => pixel & 0x00ff_ffff,
        0 => 0,
        _ => scaled(16) << 16 | scaled(8) << 8 | scaled(0),
    }
}

#[test]
fn present_composites_over_black_on_both_paths() {
    let mut rng = Rng(0x9999_2222_3333_4441);
    for round in 0..2_000 {
        let len = rng.below(70) as usize;
        let mut frame = rng.row(len);
        if round % 2 == 0 {
            frame.iter_mut().for_each(|p| *p |= 0xff00_0000);
        }
        let mut output = vec![0x1234_5678; frame.len()];
        kernel::present(&mut output, &frame);
        let want: Vec<u32> = frame.iter().map(|&p| reference_present(p)).collect();
        assert_eq!(output, want);
    }
}

// ----- Reference mask loops: one `blend` and one clip coverage per pixel. -----

const WIDTH: u32 = 53;
const HEIGHT: u32 = 37;

fn whole_frame(scale: f32) -> Pass {
    Pass {
        width: WIDTH,
        height: HEIGHT,
        scale,
        scissor: Damage::full(WIDTH, HEIGHT),
    }
}

fn contains(rect: Bounds, x: f32, y: f32) -> bool {
    x >= rect.left && x < rect.right && y >= rect.top && y < rect.bottom
}

fn for_pixels(bounds: Bounds, clip: Option<Bounds>, mut paint: impl FnMut(usize, f32, f32, f32)) {
    let (width, height) = (WIDTH, HEIGHT);
    if ![bounds.left, bounds.top, bounds.right, bounds.bottom]
        .iter()
        .all(|value| value.is_finite())
    {
        return;
    }
    let visible = clip.map_or(bounds, |region| bounds.intersect(region));
    let left = visible.left.floor().max(0.0).min(width as f32) as u32;
    let top = visible.top.floor().max(0.0).min(height as f32) as u32;
    let right = visible.right.ceil().max(0.0).min(width as f32) as u32;
    let bottom = visible.bottom.ceil().max(0.0).min(height as f32) as u32;
    for y in top..bottom {
        for x in left..right {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let coverage = clip.map_or(1.0, |c| quad_coverage(c, 0.0, px, py));
            if coverage <= 0.0 {
                continue;
            }
            paint(y as usize * width as usize + x as usize, px, py, coverage);
        }
    }
}

fn reference_sample(
    atlases: &GlyphAtlases,
    format: GlyphFormat,
    page: u32,
    x: usize,
    y: usize,
) -> u32 {
    if x >= PAGE_EDGE || y >= PAGE_EDGE {
        return 0;
    }
    let Some(atlas) = atlases.page(format, page) else {
        return 0;
    };
    let offset = y * PAGE_EDGE + x;
    match format {
        GlyphFormat::Alpha8 => (u32::from(atlas[offset]) << 24) | 0x00ff_ffff,
        GlyphFormat::Rgba8 => {
            let i = offset * 4;
            (u32::from(atlas[i + 3]) << 24)
                | (u32::from(atlas[i]) << 16)
                | (u32::from(atlas[i + 1]) << 8)
                | u32::from(atlas[i + 2])
        }
    }
}

fn reference_text(
    pixels: &mut [u32],
    scale: f32,
    clip: Option<Bounds>,
    text: &TextPrimitive,
    atlases: &GlyphAtlases,
) {
    let tint = pack(text.color);
    for glyph in &text.glyphs {
        let rect = Bounds {
            left: glyph.x + text.origin.x.get() * scale,
            top: glyph.y + text.origin.y.get() * scale,
            right: glyph.x + text.origin.x.get() * scale + glyph.width,
            bottom: glyph.y + text.origin.y.get() * scale + glyph.height,
        };
        for_pixels(rect, clip, |idx, x, y, coverage| {
            if !contains(rect, x, y) {
                return;
            }
            let Some(gx) = (glyph.atlas_x as usize).checked_add((x - rect.left) as usize) else {
                return;
            };
            let Some(gy) = (glyph.atlas_y as usize).checked_add((y - rect.top) as usize) else {
                return;
            };
            let mask = reference_sample(atlases, glyph.format, glyph.atlas_page, gx, gy);
            let src = match glyph.format {
                GlyphFormat::Alpha8 => {
                    ((mask >> 24) * (tint >> 24 & 255) / 255) << 24 | (tint & 0x00ff_ffff)
                }
                GlyphFormat::Rgba8 => {
                    let alpha = ((mask >> 24) * (tint >> 24 & 255) / 255) << 24;
                    let r = ((mask >> 16 & 255) * (tint >> 16 & 255) / 255) << 16;
                    let g = ((mask >> 8 & 255) * (tint >> 8 & 255) / 255) << 8;
                    let b = (mask & 255) * (tint & 255) / 255;
                    alpha | r | g | b
                }
            };
            pixels[idx] = blend(pixels[idx], src, coverage);
        });
    }
}

fn reference_image(pixels: &mut [u32], scale: f32, clip: Option<Bounds>, image: &ImagePrimitive) {
    let dest = Bounds::from_rect(image.fitted_rect(), scale);
    let dw = dest.right - dest.left;
    let dh = dest.bottom - dest.top;
    if dw <= 0.0 || dh <= 0.0 {
        return;
    }
    let sw = image.image.width() as usize;
    let sh = image.image.height() as usize;
    let source = image.image.pixels();
    for_pixels(dest, clip, |idx, x, y, coverage| {
        if !contains(dest, x, y) {
            return;
        }
        let sx = (((x - dest.left) / dw * sw as f32) as usize).min(sw - 1);
        let sy = (((y - dest.top) / dh * sh as f32) as usize).min(sh - 1);
        let at = (sy * sw + sx) * 4;
        let src = ((source[at + 3] as u32) << 24)
            | ((source[at] as u32) << 16)
            | ((source[at + 1] as u32) << 8)
            | source[at + 2] as u32;
        pixels[idx] = blend(pixels[idx], src, coverage);
    });
}

fn random_clip(rng: &mut Rng) -> Option<Bounds> {
    if rng.below(3) == 0 {
        return None;
    }
    let (x, y) = (rng.coord(WIDTH as f32), rng.coord(HEIGHT as f32));
    Some(Bounds {
        left: x,
        top: y,
        right: x + rng.unit() * 60.0,
        bottom: y + rng.unit() * 45.0,
    })
}

fn random_atlases(rng: &mut Rng) -> GlyphAtlases {
    let mut atlases = GlyphAtlases::new();
    for format in [GlyphFormat::Alpha8, GlyphFormat::Rgba8] {
        for (page, origin) in [(0, [0, 0]), (1, [2024, 2024])] {
            let len = 24 * 24 * bytes_per_pixel(format);
            atlases.upload(&AtlasUpload {
                page,
                origin,
                size: [24, 24],
                format,
                pixels: (0..len)
                    .map(|_| [0, 0, 1, 128, 254, 255][rng.below(6) as usize])
                    .collect(),
            });
        }
    }
    atlases
}

fn random_glyph(rng: &mut Rng) -> GlyphDraw {
    let page = rng.below(3) as u32;
    let corner = if page == 1 { 2030 } else { 0 };
    let mut glyph = GlyphDraw {
        x: rng.coord(20.0),
        y: rng.coord(14.0),
        width: rng.unit() * 16.0,
        height: rng.unit() * 16.0,
        atlas_x: corner + rng.below(20) as u32,
        atlas_y: corner + rng.below(20) as u32,
        atlas_page: page,
        format: if rng.below(2) == 0 {
            GlyphFormat::Alpha8
        } else {
            GlyphFormat::Rgba8
        },
    };
    match rng.below(24) {
        0 => glyph.atlas_y = u32::MAX,
        1 => glyph.atlas_page = u32::MAX,
        2 => (glyph.x, glyph.width) = (-1.0e30, 1.0e31),
        3 => (glyph.y, glyph.height) = (-1.0e30, 1.0e31),
        4 => glyph.width = -0.25,
        5 => glyph.width = f32::NAN,
        6 => glyph.x = 1.0e30,
        _ => {}
    }
    glyph
}

fn translucent(rng: &mut Rng) -> Color {
    let alpha = [1.0, 0.5, 0.004, 0.0, 0.996][rng.below(5) as usize];
    Color::rgba(rng.unit(), rng.unit(), rng.unit(), alpha)
}

#[test]
fn text_rows_equal_the_per_pixel_loop() {
    let mut rng = Rng(0x3333_2222_3333_4441);
    let atlases = random_atlases(&mut rng);
    for round in 0..4_000 {
        let scale = [1.0, 1.25, 2.0][round % 3];
        let text = TextPrimitive {
            origin: Point::new(rng.coord(WIDTH as f32), rng.coord(HEIGHT as f32)),
            color: translucent(&mut rng),
            glyphs: (0..6).map(|_| random_glyph(&mut rng)).collect(),
            uploads: Vec::new(),
        };
        let clip = random_clip(&mut rng);
        let mut got = rng.row((WIDTH * HEIGHT) as usize);
        let mut want = got.clone();
        draw_text(&mut got, whole_frame(scale), clip, &text, &atlases);
        reference_text(&mut want, scale, clip, &text, &atlases);
        assert!(got == want, "round {round}: {text:?}");
    }
}

#[test]
fn image_rows_equal_the_per_pixel_loop() {
    let mut rng = Rng(0x4444_2222_3333_4441);
    for round in 0..3_000 {
        let scale = [1.0, 1.25, 2.0][round % 3];
        let (w, h) = (1 + rng.below(8) as u32, 1 + rng.below(8) as u32);
        let pixels: Vec<u8> = (0..w * h * 4)
            .map(|_| [0, 1, 90, 255, 255][rng.below(5) as usize])
            .collect();
        let image = ImagePrimitive {
            image: Rgba8Image::new(ImageKey::new(1), 0, w, h, pixels).expect("image"),
            rect: Rect::new(
                rng.coord(WIDTH as f32),
                rng.coord(HEIGHT as f32),
                rng.unit() * 70.0,
                rng.unit() * 50.0,
            ),
            fit: if rng.below(2) == 0 {
                ImageFit::Contain
            } else {
                ImageFit::Fill
            },
        };
        let clip = random_clip(&mut rng);
        let mut got = rng.row((WIDTH * HEIGHT) as usize);
        let mut want = got.clone();
        draw_image(&mut got, whole_frame(scale), clip, &image);
        reference_image(&mut want, scale, clip, &image);
        assert!(
            got == want,
            "round {round}: {:?} {:?}",
            image.rect,
            image.fit
        );
    }
}

// ----- Quads against a loop that computes the coverage of every pixel. -----

fn reference_quad(pixels: &mut [u32], scale: f32, clip: Option<Bounds>, quad: &QuadPrimitive) {
    let rect = Bounds::from_rect(quad.rect, scale);
    let radius = quad.radius.max(0.0) * scale;
    let border = quad.border_width.max(0.0) * scale;
    let inner = Bounds {
        left: rect.left + border,
        top: rect.top + border,
        right: rect.right - border,
        bottom: rect.bottom - border,
    };
    let (fill, stroke) = (pack(quad.color), pack(quad.border_color));
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let coverage = clipped_quad_coverage(rect, radius, clip, px, py);
            if coverage <= 0.0 {
                continue;
            }
            let pixel = &mut pixels[(y * WIDTH + x) as usize];
            if border > 0.0 {
                let inside = clipped_quad_coverage(inner, (radius - border).max(0.0), clip, px, py);
                *pixel = blend(*pixel, fill, inside);
                *pixel = blend(*pixel, stroke, (coverage - inside).max(0.0));
            } else {
                *pixel = blend(*pixel, fill, coverage);
            }
        }
    }
}

/// Mostly geometry that UI code produces (whole, half and quarter pixels, so
/// that arcs pass through pixel corners), sometimes anything.
fn length(rng: &mut Rng, extent: f32) -> f32 {
    let value = rng.unit() * extent;
    match rng.below(5) {
        0 => value.floor(),
        1 => value.floor() + 0.5,
        2 => (value * 4.0).floor() / 4.0,
        _ => value,
    }
}

fn random_quad(rng: &mut Rng) -> QuadPrimitive {
    let size = [6.0, 24.0, 60.0][rng.below(3) as usize];
    let left = length(rng, 60.0) - 12.0;
    let top = length(rng, 44.0) - 12.0;
    let width = length(rng, size);
    // Often a pill or a circle.
    let height = if rng.below(4) == 0 {
        width
    } else {
        length(rng, size)
    };
    let radius = match rng.below(6) {
        0 => 0.0,
        1 => width.min(height) * 0.5,
        2 => 1000.0,
        3 => [5.0, 10.0, 13.0, 25.0][rng.below(4) as usize],
        _ => length(rng, 30.0),
    };
    let border_width = match rng.below(6) {
        0..=2 => 0.0,
        3 => 1.0,
        4 => length(rng, 8.0),
        _ => 100.0,
    };
    let color = |rng: &mut Rng| {
        let alpha = [1.0, 1.0, 0.5, 0.01, 0.0][rng.below(5) as usize];
        Color::rgba(rng.unit(), rng.unit(), rng.unit(), alpha)
    };
    QuadPrimitive {
        rect: Rect::new(left, top, width, height),
        color: color(rng),
        radius,
        border_width,
        border_color: color(rng),
    }
}

/// The same quad on whole pixels, the case served from corner squares.
fn on_whole_pixels(mut quad: QuadPrimitive) -> QuadPrimitive {
    let rect = quad.rect;
    quad.rect = Rect::new(
        rect.origin.x.get().floor(),
        rect.origin.y.get().floor(),
        rect.size.width.get().floor(),
        rect.size.height.get().floor(),
    );
    quad.radius = (quad.radius * 4.0).floor() / 4.0;
    quad.border_width = quad.border_width.floor();
    quad
}

#[test]
fn quad_spans_match_coverage_on_every_pixel() {
    let mut rng = Rng(0xaaaa_2222_3333_4441);
    // Kept across rounds, as a renderer keeps them across quads.
    let mut squares = CornerSquares::default();
    let mut from_squares = 0;
    for round in 0..20_000 {
        let scale = [1.0, 1.0, 1.25, 1.5, 2.0][rng.below(5) as usize];
        let whole = rng.below(2) == 0;
        let mut quad = random_quad(&mut rng);
        if whole {
            quad = on_whole_pixels(quad);
        }
        let mut clip = match rng.below(4) {
            0 => Some(Bounds::from_rect(quad.rect, scale)),
            1 => Some(Bounds {
                left: rng.coord(WIDTH as f32),
                top: rng.coord(HEIGHT as f32),
                right: rng.coord(WIDTH as f32) + 20.0,
                bottom: rng.coord(HEIGHT as f32) + 20.0,
            }),
            _ => None,
        };
        if let Some(c) = &mut clip
            && whole
            && rng.below(4) != 0
        {
            (c.left, c.top) = (c.left.floor(), c.top.floor());
            (c.right, c.bottom) = (c.right.floor(), c.bottom.floor());
        }
        let bounds = Bounds::from_rect(quad.rect, scale);
        let half = (bounds.right - bounds.left).min(bounds.bottom - bounds.top) * 0.5;
        let radius = (quad.radius.max(0.0) * scale).min(half);
        from_squares += usize::from(square_radius(bounds, radius, clip).is_some());
        // Runs of opaque, transparent and translucent pixels.
        let start = rng.row((WIDTH * HEIGHT) as usize);
        let mut want = start.clone();
        reference_quad(&mut want, scale, clip, &quad);
        let mut got = start.clone();
        draw_quad(&mut got, whole_frame(scale), clip, &quad, &mut squares);
        for (index, (&got, &want)) in got.iter().zip(&want).enumerate() {
            // The colour of a fully transparent pixel shows nowhere.
            assert!(
                got == want || (got >> 24 == 0 && want >> 24 == 0),
                "round {round} pixel ({}, {}): {got:08x} != {want:08x}, scale {scale} {quad:?}",
                index as u32 % WIDTH,
                index as u32 / WIDTH,
            );
        }
    }
    assert!(from_squares > 2_000, "{from_squares}");
}

#[test]
fn mask_pixels_stay_inside_a_frame_wider_than_f32_can_count() {
    let width = 16_777_219;
    let everything = Bounds {
        left: 0.0,
        top: 0.0,
        right: 1.0e9,
        bottom: 1.0e9,
    };
    let span = kernel::mask_pixels(width, 1, everything, None).expect("pixels");
    assert_eq!((span.right, span.bottom), (width as usize, 1));
}
