//! Deterministic software rasterizer for AcmeUI's backend-neutral Scene.
//! Pixels exposed to window presenters use 0x00RRGGBB (softbuffer format).
//! The internal framebuffer uses straight 0xAARRGGBB for correct layer compositing.

use acmeui_core::{
    ATLAS_MAX_PAGES, ATLAS_PAGE_EDGE, AtlasUpload, Color, DrawCommand, GlyphFormat, ImagePrimitive,
    QuadPrimitive, Rect, Scene, SceneError, TextPrimitive,
};

mod coverage;
mod frame_diff;
mod kernel;
mod layer;
mod mesh;
use coverage::{
    CornerSquares, clipped_quad_coverage, corner_coverage, quad_coverage, square_radius,
};
use frame_diff::FrameDiff;
use kernel::{SpanFill, crossing_clip, mask_pixels, present};
#[cfg(test)]
use layer::command_damage;
use layer::{Damage, Layer, LayerPool};

const PAGE_EDGE: usize = ATLAS_PAGE_EDGE as usize;
const PAGE_COUNT: usize = ATLAS_MAX_PAGES as usize;
const MAX_PIXELS: usize = 32_000_000;
const MAX_LAYERS: usize = 16;
const MAX_LAYER_PIXELS: usize = 48_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CpuRenderError {
    InvalidDimensions,
    InvalidScale,
    InvalidScene(&'static str),
    InvalidGlyphUpload,
}

impl std::fmt::Display for CpuRenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDimensions => write!(f, "invalid or oversized software framebuffer"),
            Self::InvalidScale => write!(f, "invalid framebuffer scale factor"),
            Self::InvalidScene(reason) => write!(f, "invalid scene: {reason}"),
            Self::InvalidGlyphUpload => write!(
                f,
                "atlas page out of range, region outside page, or payload size mismatch"
            ),
        }
    }
}
impl std::error::Error for CpuRenderError {}

#[derive(Clone, Copy)]
struct Bounds {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}
impl Bounds {
    fn from_rect(rect: Rect<acmeui_core::Logical>, scale: f32) -> Self {
        let x = rect.origin.x.get() * scale;
        let y = rect.origin.y.get() * scale;
        Self {
            left: x,
            top: y,
            right: x + rect.size.width.get() * scale,
            bottom: y + rect.size.height.get() * scale,
        }
    }
    fn intersect(self, other: Self) -> Self {
        Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        }
    }
}

/// The frame being drawn and the part of it this pass may write.
#[derive(Clone, Copy)]
struct Pass {
    width: u32,
    height: u32,
    scale: f32,
    scissor: Damage,
}

fn channel(v: f32) -> u32 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u32
}
fn pack(c: Color) -> u32 {
    (channel(c.a) << 24) | (channel(c.r) << 16) | (channel(c.g) << 8) | channel(c.b)
}
/// `value.round() as u32` for every `f32`, without the `roundf` call that
/// baseline x86-64 makes: it cost most of each `blend`. The addend is the
/// largest `f32` below one half.
fn round_u32(value: f32) -> u32 {
    (value + 0.499_999_97) as u32
}
fn blend(dst: u32, src: u32, opacity: f32) -> u32 {
    let opacity = opacity.clamp(0.0, 1.0);
    if opacity <= 0.0 {
        return dst;
    }
    if opacity == 1.0 && (src >> 24) == 255 {
        return src;
    }
    // Full opacity on an opaque pixel, as most text and image pixels are, gives
    // the same result in integers. `x` over 255 to the nearest is `x + 127` over
    // 255 rounded down, and `(v + 1 + (v >> 8)) >> 8` is that division for every
    // `v` reached here. Red and blue share a word.
    if opacity == 1.0 && dst >= 0xff00_0000 {
        let a = src >> 24;
        let inv = 255 - a;
        let rb = (src & 0x00ff_00ff) * a + (dst & 0x00ff_00ff) * inv + 0x007f_007f;
        let g = ((src >> 8) & 0xff) * a + ((dst >> 8) & 0xff) * inv + 127;
        let rb = ((rb + 0x0001_0001 + ((rb >> 8) & 0x00ff_00ff)) >> 8) & 0x00ff_00ff;
        let g = (g + 1 + (g >> 8)) >> 8;
        return 0xff00_0000 | rb | (g << 8);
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
        round_u32((s * sa + d * da * (1.0 - sa / 255.0)) / out_a)
    };
    (round_u32(out_a) << 24) | (c(16) << 16) | (c(8) << 8) | c(0)
}

fn row_interior_span(
    bounds: Bounds,
    radius: f32,
    clip: Option<Bounds>,
    y: usize,
    width: usize,
) -> Option<(usize, usize)> {
    let y_lo = y as f32;
    let y_hi = (y + 1) as f32;

    if y_lo < bounds.top || y_hi > bounds.bottom {
        return None;
    }

    if let Some(c) = clip {
        if y_lo < c.top || y_hi > c.bottom {
            return None;
        }
    }

    let in_top_band = y_lo < bounds.top + radius;
    let in_bottom_band = y_hi > bounds.bottom - radius;

    let (valid_x_left, valid_x_right) = if in_top_band || in_bottom_band {
        (bounds.left + radius, bounds.right - radius)
    } else {
        (bounds.left, bounds.right)
    };

    if valid_x_left >= valid_x_right {
        return None;
    }

    let (span_left, span_right) = if let Some(c) = clip {
        (valid_x_left.max(c.left), valid_x_right.min(c.right))
    } else {
        (valid_x_left, valid_x_right)
    };

    if span_left >= span_right || !span_left.is_finite() || !span_right.is_finite() {
        return None;
    }

    let x0 = span_left.ceil() as i32;
    let x1 = span_right.floor() as i32;
    if x0 >= x1 {
        return None;
    }

    let x0 = (x0.max(0) as usize).min(width);
    let x1 = (x1.max(0) as usize).min(width);
    if x0 >= x1 {
        return None;
    }

    Some((x0, x1))
}

/// Columns of one pixel row that need no coverage computation: those in `full`
/// have coverage exactly 1, those outside `reach` have none. Both are
/// `[from, to)`.
#[derive(Clone, Copy, Default)]
struct ShapeRow {
    full: (usize, usize),
    reach: (usize, usize),
}

/// How far the arcs of a row stay clear of the pixels taken as fully covered or
/// as empty, in pixels. Far above the rounding error of the coverage integral.
const ARC_MARGIN: f64 = 1.0e-3;
/// Largest coordinate and radius for which [`shape_row`] follows the arcs;
/// larger shapes only get the straight parts.
const ARC_LIMIT: f32 = 1.0e6;

/// Classify row `y` of a rounded rectangle within the columns `[left, right)`.
/// `radius` is already clamped to half the shorter side.
fn shape_row(
    bounds: Bounds,
    radius: f32,
    clip: Option<Bounds>,
    y: usize,
    (left, right): (usize, usize),
) -> ShapeRow {
    let (y_lo, y_hi) = (y as f32, (y + 1) as f32);
    if y_hi <= bounds.top || y_lo >= bounds.bottom {
        return ShapeRow::default();
    }
    let column = |x: f64| (x.max(0.0) as usize).clamp(left, right);
    let mut full = row_interior_span(bounds, radius, clip, y, right)
        .map(|(from, to)| (from.max(left), to.max(left)));
    let mut reach = (left, right);
    let follows_arcs = radius > 0.0
        && [bounds.left, bounds.top, bounds.right, bounds.bottom, radius]
            .iter()
            .all(|value| value.abs() <= ARC_LIMIT);
    if follows_arcs {
        let r = f64::from(radius);
        let (x0, x1) = (f64::from(bounds.left), f64::from(bounds.right));
        let upper = f64::from(bounds.top) + r;
        let lower = f64::from(bounds.bottom) - r;
        // How far the arcs are inset from the sides, `dy` past their centres.
        let inset = |dy: f64| r - (r * r - dy * dy).max(0.0).sqrt();
        let (y_lo_f, y_hi_f) = (f64::from(y_lo), f64::from(y_hi));
        // A row that meets the straight sides reaches them exactly.
        let dy = (upper - y_hi_f).max(y_lo_f - lower).max(0.0);
        let near = if dy > 0.0 {
            (inset(dy) - ARC_MARGIN).max(0.0)
        } else {
            0.0
        };
        reach = (column((x0 + near).floor()), column((x1 - near).ceil()));
        let whole_row = y_lo >= bounds.top
            && y_hi <= bounds.bottom
            && clip.is_none_or(|c| y_lo >= c.top && y_hi <= c.bottom);
        if whole_row {
            let dy = (upper - y_lo_f).max(y_hi_f - lower).max(0.0);
            let far = if dy > 0.0 {
                (inset(dy) + ARC_MARGIN).min(r)
            } else {
                0.0
            };
            let (mut from, mut to) = ((x0 + far).ceil(), (x1 - far).floor());
            if let Some(c) = clip {
                from = from.max(f64::from(c.left).ceil());
                to = to.min(f64::from(c.right).floor());
            }
            let (from, to) = (column(from), column(to));
            if from < to {
                // The straight span is kept whole: it is what coverage 1 means
                // at its ends.
                full = Some(full.map_or((from, to), |(a, b)| (a.min(from), b.max(to))));
            }
        }
    }
    let full = full
        .filter(|(from, to)| from < to)
        .unwrap_or((reach.0, reach.0));
    ShapeRow { full, reach }
}

/// A rounded rectangle and, when [`square_radius`] accepts it, the coverage of
/// its corners.
#[derive(Clone, Copy)]
struct Shape<'a> {
    bounds: Bounds,
    radius: f32,
    square: Option<&'a [f32]>,
}

impl Shape<'_> {
    fn coverage(self, clip: Option<Bounds>, x: usize, y: usize) -> f32 {
        match self.square {
            Some(square) => corner_coverage(self.bounds, self.radius, square, x, y),
            None => {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                clipped_quad_coverage(self.bounds, self.radius, clip, px, py)
            }
        }
    }
}

/// A quad's shapes and colours, for the pixels whose coverage must be computed.
struct QuadEdge<'a> {
    rect: Shape<'a>,
    /// The fill shape inside the border, and whether there is one.
    inner: Shape<'a>,
    bordered: bool,
    clip: Option<Bounds>,
    fill: u32,
    stroke: u32,
}

impl QuadEdge<'_> {
    /// Draw columns `[from, to)` of row `y` into `row`, one pixel at a time.
    fn draw(&self, row: &mut [u32], y: usize, from: usize, to: usize) {
        // Spans can leave nothing between them, even `from > to`.
        for (x, pixel) in (from..to).zip(row.iter_mut().skip(from)) {
            let coverage = self.rect.coverage(self.clip, x, y);
            if coverage <= 0.0 {
                continue;
            }
            if self.bordered {
                let inside = self.inner.coverage(self.clip, x, y);
                *pixel = blend(*pixel, self.fill, inside);
                *pixel = blend(*pixel, self.stroke, (coverage - inside).max(0.0));
            } else {
                *pixel = blend(*pixel, self.fill, coverage);
            }
        }
    }
}

fn draw_quad(
    pixels: &mut [u32],
    pass: Pass,
    clip: Option<Bounds>,
    quad: &QuadPrimitive,
    squares: &mut CornerSquares,
) {
    let Pass {
        width,
        height,
        scale,
        scissor,
    } = pass;
    if width == 0 || height == 0 {
        return;
    }
    let rect = Bounds::from_rect(quad.rect, scale);
    if ![rect.left, rect.top, rect.right, rect.bottom]
        .iter()
        .all(|value| value.is_finite())
    {
        return;
    }
    let half_x = (rect.right - rect.left) * 0.5;
    let half_y = (rect.bottom - rect.top) * 0.5;
    if !(half_x > 0.0 && half_y > 0.0) {
        return;
    }
    if let Some(c) = clip {
        if !(c.right - c.left > 0.0 && c.bottom - c.top > 0.0) {
            return;
        }
    }

    let radius = quad.radius.max(0.0) * scale;
    let border = quad.border_width.max(0.0) * scale;
    let inner = Bounds {
        left: rect.left + border,
        top: rect.top + border,
        right: rect.right - border,
        bottom: rect.bottom - border,
    };
    let inner_radius = (radius - border).max(0.0);
    let fill = pack(quad.color);
    let stroke = pack(quad.border_color);

    let visible = clip.map_or(rect, |region| rect.intersect(region));
    // The scissor only limits which pixels are visited; unlike a clip it takes
    // no part in their coverage.
    let left = (visible.left.floor().max(0.0).min(width as f32) as usize).max(scissor.left);
    let top = (visible.top.floor().max(0.0).min(height as f32) as usize).max(scissor.top);
    let right = (visible.right.ceil().max(0.0).min(width as f32) as usize).min(scissor.right);
    let bottom = (visible.bottom.ceil().max(0.0).min(height as f32) as usize).min(scissor.bottom);
    if left >= right || top >= bottom {
        return;
    }

    let rect_r = radius.min(half_x.min(half_y));
    let inner_interior = if border > 0.0 {
        let inner_half_x = (inner.right - inner.left) * 0.5;
        let inner_half_y = (inner.bottom - inner.top) * 0.5;
        if inner_half_x > 0.0 && inner_half_y > 0.0 {
            let inner_r = inner_radius.min(inner_half_x.min(inner_half_y));
            Some((inner, inner_r))
        } else {
            None
        }
    } else {
        None
    };

    let width_usize = width as usize;
    let area = (right - left) * (bottom - top);
    let mut fill_span = SpanFill::new(fill, area);
    let mut stroke_span = SpanFill::new(stroke, area);
    let [rect_square, inner_square] = squares.get([
        square_radius(rect, rect_r, clip),
        inner_interior.and_then(|(bounds, radius)| square_radius(bounds, radius, clip)),
    ]);
    let edge = QuadEdge {
        rect: Shape {
            bounds: rect,
            radius: rect_r,
            square: rect_square,
        },
        // A degenerate inner shape covers nothing; its own radius is as good.
        inner: Shape {
            bounds: inner,
            radius: inner_interior.map_or(inner_radius, |(_, radius)| radius),
            square: inner_square,
        },
        bordered: border > 0.0,
        clip,
        fill,
        stroke,
    };
    let columns = (left, right);

    // The rows that meet only straight sides, of both shapes and of the clip.
    // They all have the same spans, so those are found once.
    let straight = {
        let (mut from, mut to) = (rect.top + rect_r, rect.bottom - rect_r);
        if let Some((bounds, radius)) = inner_interior {
            from = from.max(bounds.top + radius);
            to = to.min(bounds.bottom - radius);
        }
        if let Some(c) = clip {
            from = from.max(c.top);
            to = to.min(c.bottom);
        }
        from.ceil().max(0.0) as usize..to.floor().max(0.0) as usize
    };
    let mut straight_row = None;

    // What row `y` paints without computing coverage, and how far it reaches.
    let classify = |y: usize| {
        let outer = shape_row(rect, rect_r, clip, y, columns);
        // Spans in column order: border, fill, border. Each is `(from, to)`.
        let mut spans = [(0, 0); 3];
        if border > 0.0 {
            let inside = inner_interior.map_or_else(ShapeRow::default, |(bounds, radius)| {
                shape_row(bounds, radius, clip, y, columns)
            });
            if inside.reach.0 >= inside.reach.1 {
                // No fill in this row: all that is covered is border.
                spans[0] = outer.full;
            } else {
                spans[0] = (outer.full.0, inside.reach.0.min(outer.full.1));
                spans[1] = inside.full;
                spans[2] = (inside.reach.1.max(outer.full.0), outer.full.1);
            }
        } else {
            spans[1] = outer.full;
        }
        (outer.reach, spans)
    };

    for y in top..bottom {
        let (reach, spans) = if straight.contains(&y) {
            *straight_row.get_or_insert_with(|| classify(y))
        } else {
            classify(y)
        };
        let row = &mut pixels[y * width_usize..][..width_usize];
        let mut done = reach.0;
        for (index, (from, to)) in spans.into_iter().enumerate() {
            if from >= to {
                continue;
            }
            edge.draw(row, y, done, from);
            let span = if index == 1 {
                &mut fill_span
            } else {
                &mut stroke_span
            };
            span.paint(&mut row[from..to]);
            done = to;
        }
        edge.draw(row, y, done, reach.1);
    }
}

fn draw_image(pixels: &mut [u32], pass: Pass, clip: Option<Bounds>, image: &ImagePrimitive) {
    let Pass {
        width,
        height,
        scale,
        scissor,
    } = pass;
    let dest = Bounds::from_rect(image.fitted_rect(), scale);
    let dw = dest.right - dest.left;
    let dh = dest.bottom - dest.top;
    if dw <= 0.0 || dh <= 0.0 {
        return;
    }
    let Some(span) =
        mask_pixels(width, height, dest, clip).and_then(|span| span.intersect(scissor))
    else {
        return;
    };
    let edge_clip = crossing_clip(clip, span);
    let sw = image.image.width() as usize;
    let sh = image.image.height() as usize;
    let source = image.image.pixels();
    for y in span.top..span.bottom {
        let py = y as f32 + 0.5;
        let sy = (((py - dest.top) / dh * sh as f32) as usize).min(sh - 1);
        let texels = &source[sy * sw * 4..][..sw * 4];
        let row = y * width as usize;
        let target = &mut pixels[row + span.left..row + span.right];
        for (x, dst) in (span.left..).zip(target) {
            let px = x as f32 + 0.5;
            let sx = (((px - dest.left) / dw * sw as f32) as usize).min(sw - 1);
            let texel = &texels[sx * 4..sx * 4 + 4];
            if texel[3] == 0 {
                continue;
            }
            let coverage = edge_clip.map_or(1.0, |c| quad_coverage(c, 0.0, px, py));
            let src = (u32::from(texel[3]) << 24)
                | (u32::from(texel[0]) << 16)
                | (u32::from(texel[1]) << 8)
                | u32::from(texel[2]);
            *dst = blend(*dst, src, coverage);
        }
    }
}

fn bytes_per_pixel(format: GlyphFormat) -> usize {
    match format {
        GlyphFormat::Alpha8 => 1,
        GlyphFormat::Rgba8 => 4,
    }
}

/// Per-page glyph texels. A page buffer is allocated on its first upload, so unused
/// pages cost nothing; each allocated buffer is `PAGE_EDGE`² texels of one format.
struct GlyphAtlases {
    alpha: Vec<Option<Vec<u8>>>,
    rgba: Vec<Option<Vec<u8>>>,
}
impl GlyphAtlases {
    fn new() -> Self {
        Self {
            alpha: vec![None; PAGE_COUNT],
            rgba: vec![None; PAGE_COUNT],
        }
    }
    fn validate_upload(u: &AtlasUpload) -> Result<(), CpuRenderError> {
        let bpp = bytes_per_pixel(u.format);
        let (x, y, w, h) = (
            u.origin[0] as usize,
            u.origin[1] as usize,
            u.size[0] as usize,
            u.size[1] as usize,
        );
        let len = w.checked_mul(h).and_then(|v| v.checked_mul(bpp));
        if u.page >= ATLAS_MAX_PAGES
            || x.checked_add(w).is_none_or(|v| v > PAGE_EDGE)
            || y.checked_add(h).is_none_or(|v| v > PAGE_EDGE)
            || len != Some(u.pixels.len())
        {
            return Err(CpuRenderError::InvalidGlyphUpload);
        }
        Ok(())
    }
    fn upload(&mut self, u: &AtlasUpload) {
        // The scene preflight checks all uploads before any persistent state changes.
        debug_assert!(Self::validate_upload(u).is_ok());
        let bpp = bytes_per_pixel(u.format);
        let (x, y, w, h) = (
            u.origin[0] as usize,
            u.origin[1] as usize,
            u.size[0] as usize,
            u.size[1] as usize,
        );
        let Ok(page) = usize::try_from(u.page) else {
            return;
        };
        let slots = match u.format {
            GlyphFormat::Alpha8 => &mut self.alpha,
            GlyphFormat::Rgba8 => &mut self.rgba,
        };
        let Some(slot) = slots.get_mut(page) else {
            return;
        };
        let atlas = slot.get_or_insert_with(|| vec![0; PAGE_EDGE * PAGE_EDGE * bpp]);
        for row in 0..h {
            let start = ((y + row) * PAGE_EDGE + x) * bpp;
            let src = row * w * bpp;
            atlas[start..start + w * bpp].copy_from_slice(&u.pixels[src..src + w * bpp]);
        }
    }
    /// The texels of a page, or `None` when the page is out of range or has never
    /// been uploaded.
    fn page(&self, format: GlyphFormat, page: u32) -> Option<&[u8]> {
        let slots = match format {
            GlyphFormat::Alpha8 => &self.alpha,
            GlyphFormat::Rgba8 => &self.rgba,
        };
        usize::try_from(page)
            .ok()
            .and_then(|p| slots.get(p))
            .and_then(Option::as_deref)
    }
}

fn draw_text(
    pixels: &mut [u32],
    pass: Pass,
    clip: Option<Bounds>,
    text: &TextPrimitive,
    atlases: &GlyphAtlases,
) {
    let Pass {
        width,
        height,
        scale,
        scissor,
    } = pass;
    let tint = pack(text.color);
    let tint_alpha = tint >> 24 & 255;
    for glyph in &text.glyphs {
        // Glyph dimensions and glyph.x/y are physical pixels, just as in wgpu.
        let rect = Bounds {
            left: glyph.x + text.origin.x.get() * scale,
            top: glyph.y + text.origin.y.get() * scale,
            right: glyph.x + text.origin.x.get() * scale + glyph.width,
            bottom: glyph.y + text.origin.y.get() * scale + glyph.height,
        };
        let Some(span) =
            mask_pixels(width, height, rect, clip).and_then(|span| span.intersect(scissor))
        else {
            continue;
        };
        // A missing page reads as transparent texels, which draw nothing.
        let Some(atlas) = atlases.page(glyph.format, glyph.atlas_page) else {
            continue;
        };
        let edge_clip = crossing_clip(clip, span);
        let bpp = bytes_per_pixel(glyph.format);
        for y in span.top..span.bottom {
            let py = y as f32 + 0.5;
            // Float-to-integer casts saturate. A far-offscreen glyph can therefore
            // yield usize::MAX; adding an atlas origin must not panic or wrap.
            let Some(gy) = (glyph.atlas_y as usize)
                .checked_add((py - rect.top) as usize)
                .filter(|gy| *gy < PAGE_EDGE)
            else {
                continue;
            };
            let texels = &atlas[gy * PAGE_EDGE * bpp..][..PAGE_EDGE * bpp];
            let row = y * width as usize;
            let target = &mut pixels[row + span.left..row + span.right];
            for (x, dst) in (span.left..).zip(target) {
                let px = x as f32 + 0.5;
                let Some(gx) = (glyph.atlas_x as usize)
                    .checked_add((px - rect.left) as usize)
                    .filter(|gx| *gx < PAGE_EDGE)
                else {
                    continue;
                };
                let src = match glyph.format {
                    GlyphFormat::Alpha8 => {
                        let mask = u32::from(texels[gx]);
                        if mask == 0 {
                            continue;
                        }
                        (mask * tint_alpha / 255) << 24 | (tint & 0x00ff_ffff)
                    }
                    GlyphFormat::Rgba8 => {
                        let texel = &texels[gx * 4..gx * 4 + 4];
                        if texel[3] == 0 {
                            continue;
                        }
                        let alpha = (u32::from(texel[3]) * tint_alpha / 255) << 24;
                        let r = (u32::from(texel[0]) * (tint >> 16 & 255) / 255) << 16;
                        let g = (u32::from(texel[1]) * (tint >> 8 & 255) / 255) << 8;
                        let b = u32::from(texel[2]) * (tint & 255) / 255;
                        alpha | r | g | b
                    }
                };
                let coverage = edge_clip.map_or(1.0, |c| quad_coverage(c, 0.0, px, py));
                *dst = blend(*dst, src, coverage);
            }
        }
    }
}

/// Headless CPU renderer. This crate never allocates GPU resources or a native window.
pub struct CpuRenderer {
    width: u32,
    height: u32,
    scale_factor: f32,
    framebuffer: Vec<u32>,
    output: Vec<u32>,
    atlases: GlyphAtlases,
    /// Transparent offscreen buffers reused by `BeginLayer` across frames.
    layer_pool: LayerPool,
    /// Open layers of the frame being drawn; kept to reuse its capacity.
    layer_stack: Vec<Layer>,
    /// Coverage of rounded corners, by radius.
    corners: CornerSquares,
    /// What the framebuffer shows, to redraw only what changes.
    diff: FrameDiff,
    /// Test oracle: composite and clear whole layers, as before damage tracking.
    #[cfg(test)]
    full_layer_damage: bool,
    /// Test oracle: redraw every frame in full.
    #[cfg(test)]
    force_full: bool,
    /// Pixels the last successful render redrew.
    #[cfg(test)]
    redrawn_pixels: usize,
}
impl CpuRenderer {
    pub fn new(width: u32, height: u32, scale_factor: f32) -> Result<Self, CpuRenderError> {
        let mut renderer = Self {
            width: 0,
            height: 0,
            scale_factor: 1.0,
            framebuffer: Vec::new(),
            output: Vec::new(),
            atlases: GlyphAtlases::new(),
            layer_pool: LayerPool::default(),
            layer_stack: Vec::new(),
            corners: CornerSquares::default(),
            diff: FrameDiff::default(),
            #[cfg(test)]
            full_layer_damage: false,
            #[cfg(test)]
            force_full: false,
            #[cfg(test)]
            redrawn_pixels: 0,
        };
        renderer.resize(width, height, scale_factor)?;
        Ok(renderer)
    }
    pub fn resize(
        &mut self,
        width: u32,
        height: u32,
        scale_factor: f32,
    ) -> Result<(), CpuRenderError> {
        if !scale_factor.is_finite() || scale_factor <= 0.0 {
            return Err(CpuRenderError::InvalidScale);
        }
        let len = (width as usize)
            .checked_mul(height as usize)
            .filter(|len| *len <= MAX_PIXELS)
            .ok_or(CpuRenderError::InvalidDimensions)?;
        if len != self.framebuffer.len() {
            self.layer_pool.clear();
        }
        self.width = width;
        self.height = height;
        self.scale_factor = scale_factor;
        self.framebuffer.resize(len, 0);
        self.output.resize(len, 0);
        self.diff.invalidate();
        Ok(())
    }
    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }
    /// Final opaque 0x00RRGGBB pixels (row-major), ready for softbuffer.
    pub fn pixels(&self) -> &[u32] {
        &self.output
    }
    fn validate_scene(&self, scene: &Scene) -> Result<(), CpuRenderError> {
        let mut layers = 0usize;
        let max_layers = MAX_LAYERS.min(MAX_LAYER_PIXELS / self.framebuffer.len().max(1));
        // Check CPU resource limits without allocating layers or copying atlases.
        // Structural errors are owned by Scene::validate below.
        for cmd in scene.commands() {
            match cmd {
                DrawCommand::BeginLayer(_) => {
                    layers += 1;
                    if layers > max_layers {
                        return Err(CpuRenderError::InvalidScene(
                            "layer allocation budget exceeded",
                        ));
                    }
                }
                DrawCommand::EndLayer => {
                    layers = layers.saturating_sub(1);
                }
                DrawCommand::Text(text) => {
                    for upload in &text.uploads {
                        GlyphAtlases::validate_upload(upload)?;
                    }
                }
                DrawCommand::Mesh { .. }
                | DrawCommand::Quad(_)
                | DrawCommand::Image(_)
                | DrawCommand::PushClip(_)
                | DrawCommand::PopClip => {}
            }
        }
        scene.validate().map_err(|error| {
            CpuRenderError::InvalidScene(match error {
                SceneError::InvalidMesh => "invalid triangle mesh",
                SceneError::ClipUnderflow => "unmatched PopClip",
                SceneError::LayerUnderflow => "unmatched EndLayer",
                SceneError::ClipUnbalanced | SceneError::LayerUnbalanced => {
                    "unclosed clip or layer"
                }
            })
        })
    }
    /// Render a complete scene, preserving the last frame and glyph atlases on rejection.
    ///
    /// Only the parts that differ from the previous frame are redrawn, with the
    /// same pixels a full redraw would give. An unchanged scene costs no pixel
    /// work. The renderer keeps a reference to one pixel buffer for each image
    /// in the shown frame: the scene's, or an equal one from an earlier frame.
    pub fn render_scene(&mut self, scene: &Scene) -> Result<(), CpuRenderError> {
        if let Err(error) = self.validate_scene(scene) {
            self.diff.invalidate();
            return Err(error);
        }
        #[cfg(test)]
        if self.force_full {
            self.diff.invalidate();
        }
        let damage = self
            .diff
            .plan(scene, self.scale_factor, self.width, self.height);
        for &scissor in damage.as_slice() {
            self.redraw(scene, scissor);
        }
        // A frame that drew nothing says nothing about how deep layers nest.
        if !damage.as_slice().is_empty() {
            self.layer_pool.end_frame();
        }
        self.diff.commit();
        #[cfg(test)]
        {
            self.redrawn_pixels = damage.area();
        }
        Ok(())
    }

    /// Reset `scissor` to the clear colour, replay the commands that reach into
    /// it, and refresh the output there.
    fn redraw(&mut self, scene: &Scene, scissor: Damage) {
        let (width, height, scale) = (self.width, self.height, self.scale_factor);
        let clear = pack(scene.clear_color());
        for row in scissor.rows(width) {
            self.framebuffer[row].fill(clear);
        }
        let pass = Pass {
            width,
            height,
            scale,
            scissor,
        };
        let mut layers = std::mem::take(&mut self.layer_stack);
        for (cmd, record) in scene.commands().iter().zip(self.diff.records()) {
            if let Some(layer) = layers.last_mut()
                && let Some(damage) = record.bounds
            {
                layer.mark(damage);
            }
            // A scene with uploads is redrawn in one full pass, so they are
            // applied once each, in painter order.
            if let DrawCommand::Text(text) = cmd {
                for upload in &text.uploads {
                    self.atlases.upload(upload);
                }
            }
            let visible = record
                .bounds
                .is_some_and(|bounds| bounds.intersect(scissor).is_some());
            let clip = record.clip;
            match cmd {
                DrawCommand::PushClip(_) | DrawCommand::PopClip => {}
                DrawCommand::BeginLayer(params) => {
                    let pixels = self
                        .layer_pool
                        .take(self.framebuffer.len(), layers.len() + 1);
                    #[allow(unused_mut)]
                    let mut layer = Layer {
                        opacity: params.opacity.clamp(0.0, 1.0),
                        pixels,
                        damage: None,
                    };
                    #[cfg(test)]
                    if self.full_layer_damage {
                        layer.mark(Damage::full(width, height));
                    }
                    layers.push(layer);
                }
                DrawCommand::EndLayer => {
                    let mut layer = layers
                        .pop()
                        .expect("scene preflight validated layer balance");
                    // Only the scissored part was drawn; the parent still has to
                    // learn the whole extent.
                    let extent = layer.damage;
                    layer.damage = extent.and_then(|damage| damage.intersect(scissor));
                    match layers.last_mut() {
                        Some(parent) => {
                            layer.composite_into(&mut parent.pixels, width);
                            if let Some(extent) = extent {
                                parent.mark(extent);
                            }
                        }
                        None => {
                            layer.composite_into(&mut self.framebuffer, width);
                        }
                    }
                    self.layer_pool.give(layer.pixels);
                }
                DrawCommand::Mesh { triangles, color } if visible => {
                    let target = layers
                        .last_mut()
                        .map_or(&mut self.framebuffer, |l| &mut l.pixels);
                    mesh::draw(target, pass, clip, triangles, *color);
                }
                DrawCommand::Quad(q) if visible => {
                    let target = layers
                        .last_mut()
                        .map_or(&mut self.framebuffer, |l| &mut l.pixels);
                    draw_quad(target, pass, clip, q, &mut self.corners);
                }
                DrawCommand::Image(image) if visible => {
                    let target = layers
                        .last_mut()
                        .map_or(&mut self.framebuffer, |l| &mut l.pixels);
                    draw_image(target, pass, clip, image);
                }
                DrawCommand::Text(text) if visible => {
                    let target = layers
                        .last_mut()
                        .map_or(&mut self.framebuffer, |l| &mut l.pixels);
                    draw_text(target, pass, clip, text, &self.atlases);
                }
                DrawCommand::Mesh { .. }
                | DrawCommand::Quad(_)
                | DrawCommand::Image(_)
                | DrawCommand::Text(_) => {}
            }
        }
        self.layer_stack = layers;
        // Software display surfaces are opaque.
        for row in scissor.rows(width) {
            present(&mut self.output[row.clone()], &self.framebuffer[row]);
        }
    }
}

#[cfg(test)]
mod frame_diff_tests;
#[cfg(test)]
mod kernel_tests;
#[cfg(test)]
mod layer_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::{AtlasUpload, GlyphDraw, ImageFit, ImageKey, LayerParams, Point, Rgba8Image};

    fn quad(rect: Rect<acmeui_core::Logical>, color: Color) -> DrawCommand {
        DrawCommand::Quad(QuadPrimitive {
            rect,
            color,
            radius: 0.0,
            border_width: 0.0,
            border_color: Color::TRANSPARENT,
        })
    }
    fn render(scene: &Scene, w: u32, h: u32) -> CpuRenderer {
        let mut cpu = CpuRenderer::new(w, h, 1.0).unwrap();
        cpu.render_scene(scene).unwrap();
        cpu
    }
    #[test]
    fn clear_and_ordered_painter() {
        let mut s = Scene::with_clear(Color::rgba(0.0, 0.0, 0.0, 1.0));
        s.push(quad(
            Rect::new(0.0, 0.0, 3.0, 3.0),
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        s.push(quad(
            Rect::new(1.0, 1.0, 1.0, 1.0),
            Color::rgba(0.0, 1.0, 0.0, 1.0),
        ));
        let c = render(&s, 3, 3);
        assert_eq!(c.pixels()[0], 0x00ff0000);
        assert_eq!(c.pixels()[4], 0x0000ff00);
    }
    #[test]
    fn alpha_blends_over_clear() {
        let mut s = Scene::with_clear(Color::rgba(1.0, 1.0, 1.0, 1.0));
        s.push(quad(
            Rect::new(0.0, 0.0, 1.0, 1.0),
            Color::rgba(0.0, 0.0, 0.0, 0.5),
        ));
        let pixel = render(&s, 1, 1).pixels()[0] & 255;
        assert!((127..=128).contains(&pixel));
    }
    #[test]
    fn nested_clipping_intersects() {
        let mut s = Scene::new();
        s.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 3.0, 3.0)));
        s.push(DrawCommand::PushClip(Rect::new(2.0, 2.0, 3.0, 3.0)));
        s.push(quad(
            Rect::new(0.0, 0.0, 5.0, 5.0),
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        s.push(DrawCommand::PopClip);
        s.push(DrawCommand::PopClip);
        let c = render(&s, 5, 5);
        assert_eq!(c.pixels()[2 * 5 + 2], 0x00ff0000);
        assert_eq!(c.pixels()[6], 0);
        assert_eq!(c.pixels()[3 * 5 + 3], 0);
    }
    #[test]
    fn round_rect_and_border() {
        let mut s = Scene::new();
        s.push(DrawCommand::Quad(QuadPrimitive {
            rect: Rect::new(0.0, 0.0, 8.0, 8.0),
            color: Color::rgba(0.0, 1.0, 0.0, 1.0),
            radius: 3.0,
            border_width: 1.0,
            border_color: Color::rgba(1.0, 0.0, 0.0, 1.0),
        }));
        let c = render(&s, 8, 8);
        // Corner pixel (0, 0): the r = 3 arc clips a sliver of its far corner. The exact
        // area is 0.029 (red 7), retained by the analytic circle integral.
        // The old signed-distance rule dropped it to 0 because its centre sits more
        // than half a pixel outside the arc.
        let corner_red = (c.pixels()[0] >> 16) & 255;
        assert!(
            (1..=8).contains(&corner_red),
            "corner sliver red {corner_red}"
        );
        assert_eq!(c.pixels()[3 * 8 + 3], 0x0000ff00);
        assert_eq!(c.pixels()[4], 0x00ff0000);
    }
    #[test]
    fn image_contain_keeps_letterbox() {
        let img = Rgba8Image::new(
            ImageKey::new(1),
            1,
            2,
            1,
            vec![255, 0, 0, 255, 0, 0, 255, 255],
        )
        .unwrap();
        let mut s = Scene::new();
        s.push(DrawCommand::Image(ImagePrimitive {
            image: img,
            rect: Rect::new(0.0, 0.0, 4.0, 4.0),
            fit: ImageFit::Contain,
        }));
        let c = render(&s, 4, 4);
        assert_eq!(c.pixels()[0], 0);
        assert_eq!(c.pixels()[4], 0x00ff0000);
        assert_eq!(c.pixels()[7], 0x000000ff);
    }
    #[test]
    fn alpha_glyph_and_persistent_atlas() {
        let mut t = TextPrimitive {
            origin: Point::new(0.0, 0.0),
            color: Color::rgba(1.0, 1.0, 1.0, 1.0),
            glyphs: vec![GlyphDraw {
                x: 0.0,
                y: 0.0,
                width: 1.0,
                height: 1.0,
                atlas_x: 5,
                atlas_y: 6,
                atlas_page: 0,
                format: GlyphFormat::Alpha8,
            }],
            uploads: vec![AtlasUpload {
                page: 0,
                origin: [5, 6],
                size: [1, 1],
                format: GlyphFormat::Alpha8,
                pixels: vec![255],
            }],
        };
        let mut s = Scene::new();
        s.push(DrawCommand::Text(t.clone()));
        let mut c = CpuRenderer::new(1, 1, 1.0).unwrap();
        c.render_scene(&s).unwrap();
        assert_eq!(c.pixels()[0], 0x00ffffff);
        t.uploads.clear();
        let mut s2 = Scene::new();
        s2.push(DrawCommand::Text(t));
        c.render_scene(&s2).unwrap();
        assert_eq!(c.pixels()[0], 0x00ffffff);
    }
    #[test]
    fn layer_opacity_composes_once() {
        let mut s = Scene::new();
        s.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
        s.push(quad(
            Rect::new(0.0, 0.0, 1.0, 1.0),
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        s.push(quad(
            Rect::new(0.0, 0.0, 1.0, 1.0),
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        s.push(DrawCommand::EndLayer);
        let c = render(&s, 1, 1);
        assert_eq!((c.pixels()[0] >> 16) & 255, 128);
    }
    #[test]
    fn rejects_bad_commands_and_data() {
        let mut s = Scene::new();
        s.push(DrawCommand::PopClip);
        let mut cpu = CpuRenderer::new(1, 1, 1.0).unwrap();
        assert!(matches!(
            cpu.render_scene(&s),
            Err(CpuRenderError::InvalidScene(_))
        ));
        assert!(matches!(
            GlyphAtlases::validate_upload(&AtlasUpload {
                page: ATLAS_MAX_PAGES,
                origin: [0, 0],
                size: [1, 1],
                format: GlyphFormat::Alpha8,
                pixels: vec![1]
            }),
            Err(CpuRenderError::InvalidGlyphUpload)
        ));
        assert!(matches!(
            CpuRenderer::new(100_000, 100_000, 1.0),
            Err(CpuRenderError::InvalidDimensions)
        ));
    }
    #[test]
    fn physical_scale_and_resize() {
        let mut s = Scene::new();
        s.push(quad(
            Rect::new(0.0, 0.0, 1.0, 1.0),
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        let mut c = CpuRenderer::new(2, 2, 2.0).unwrap();
        c.render_scene(&s).unwrap();
        assert!(c.pixels().iter().all(|p| *p == 0x00ff0000));
        c.resize(1, 1, 1.0).unwrap();
        c.render_scene(&s).unwrap();
        assert_eq!(c.dimensions(), (1, 1));
    }
}
