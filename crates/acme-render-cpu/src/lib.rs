//! Deterministic software rasterizer for AcmeUI's backend-neutral Scene.
//! Pixels exposed to window presenters use 0x00RRGGBB (softbuffer format).
//! The internal framebuffer uses straight 0xAARRGGBB for correct layer compositing.

use acmeui_core::{
    ATLAS_MAX_PAGES, ATLAS_PAGE_EDGE, AtlasUpload, Color, DrawCommand, GlyphFormat, ImagePrimitive,
    QuadPrimitive, Rect, Scene, SceneError, TextPrimitive,
};

mod coverage;
mod layer;
mod mesh;
use coverage::{clipped_quad_coverage, quad_coverage};
use layer::{Layer, LayerPool, command_damage};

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
    fn contains(self, x: f32, y: f32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

fn channel(v: f32) -> u32 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u32
}
fn pack(c: Color) -> u32 {
    (channel(c.a) << 24) | (channel(c.r) << 16) | (channel(c.g) << 8) | channel(c.b)
}
fn blend(dst: u32, src: u32, opacity: f32) -> u32 {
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

fn for_pixels(
    width: u32,
    height: u32,
    bounds: Bounds,
    clip: Option<Bounds>,
    mut paint: impl FnMut(usize, f32, f32, f32),
) {
    // Minimized surfaces and malformed geometry must not enter the raster loops.
    if width == 0 || height == 0 {
        return;
    }
    if ![bounds.left, bounds.top, bounds.right, bounds.bottom]
        .iter()
        .all(|value| value.is_finite())
    {
        return;
    }
    let visible = clip.map_or(bounds, |region| bounds.intersect(region));
    // Keep candidate pixel ranges for image/glyph masks and exact quad
    // (sharp or rounded) geometry intersections.
    let left = visible.left.floor().max(0.0).min(width as f32) as u32;
    let top = visible.top.floor().max(0.0).min(height as f32) as u32;
    let right = visible.right.ceil().max(0.0).min(width as f32) as u32;
    let bottom = visible.bottom.ceil().max(0.0).min(height as f32) as u32;
    if left >= right || top >= bottom {
        return;
    }
    for y in top..bottom {
        for x in left..right {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            // Nested clips are already intersected. Image/glyph draws multiply
            // this mask; sharp and rounded quads use exact geometry intersections.
            let clip_coverage = clip.map_or(1.0, |c| quad_coverage(c, 0.0, px, py));
            if clip_coverage <= 0.0 {
                continue;
            }
            paint(
                y as usize * width as usize + x as usize,
                px,
                py,
                clip_coverage,
            );
        }
    }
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

fn draw_quad(
    pixels: &mut [u32],
    width: u32,
    height: u32,
    scale: f32,
    clip: Option<Bounds>,
    quad: &QuadPrimitive,
) {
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
    let left = visible.left.floor().max(0.0).min(width as f32) as usize;
    let top = visible.top.floor().max(0.0).min(height as f32) as usize;
    let right = visible.right.ceil().max(0.0).min(width as f32) as usize;
    let bottom = visible.bottom.ceil().max(0.0).min(height as f32) as usize;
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

    for y in top..bottom {
        let py = y as f32 + 0.5;
        let y_lo = y as f32;
        let y_hi = (y + 1) as f32;
        let row_start = y * width_usize;

        let (x0, x1, span_color) = if border > 0.0 {
            if y_hi <= inner.top || y_lo >= inner.bottom {
                // Entire row is outside inner; rect's interior is 100% stroke.
                if let Some((sx0, sx1)) = row_interior_span(rect, rect_r, clip, y, width_usize) {
                    let cx0 = sx0.clamp(left, right);
                    let cx1 = sx1.clamp(cx0, right);
                    (cx0, cx1, stroke)
                } else {
                    (left, left, fill)
                }
            } else if let Some((inner_bounds, inner_r)) = inner_interior {
                if let Some((ix0, ix1)) =
                    row_interior_span(inner_bounds, inner_r, clip, y, width_usize)
                {
                    let cx0 = ix0.clamp(left, right);
                    let cx1 = ix1.clamp(cx0, right);
                    (cx0, cx1, fill)
                } else {
                    (left, left, fill)
                }
            } else {
                (left, left, fill)
            }
        } else if let Some((rx0, rx1)) = row_interior_span(rect, rect_r, clip, y, width_usize) {
            let cx0 = rx0.clamp(left, right);
            let cx1 = rx1.clamp(cx0, right);
            (cx0, cx1, fill)
        } else {
            (left, left, fill)
        };

        // Edge pixels before interior span.
        for x in left..x0 {
            let px = x as f32 + 0.5;
            let coverage = clipped_quad_coverage(rect, radius, clip, px, py);
            if coverage <= 0.0 {
                continue;
            }
            let idx = row_start + x;
            if border > 0.0 {
                let inside = clipped_quad_coverage(inner, inner_radius, clip, px, py);
                pixels[idx] = blend(pixels[idx], fill, inside);
                pixels[idx] = blend(pixels[idx], stroke, (coverage - inside).max(0.0));
            } else {
                pixels[idx] = blend(pixels[idx], fill, coverage);
            }
        }

        // Fast interior span.
        if x0 < x1 {
            let span_alpha = (span_color >> 24) & 255;
            if span_alpha == 255 {
                pixels[row_start + x0..row_start + x1].fill(span_color);
            } else if span_alpha > 0 {
                for x in x0..x1 {
                    let idx = row_start + x;
                    pixels[idx] = blend(pixels[idx], span_color, 1.0);
                }
            }
        }

        // Edge pixels after interior span.
        for x in x1..right {
            let px = x as f32 + 0.5;
            let coverage = clipped_quad_coverage(rect, radius, clip, px, py);
            if coverage <= 0.0 {
                continue;
            }
            let idx = row_start + x;
            if border > 0.0 {
                let inside = clipped_quad_coverage(inner, inner_radius, clip, px, py);
                pixels[idx] = blend(pixels[idx], fill, inside);
                pixels[idx] = blend(pixels[idx], stroke, (coverage - inside).max(0.0));
            } else {
                pixels[idx] = blend(pixels[idx], fill, coverage);
            }
        }
    }
}

fn draw_image(
    pixels: &mut [u32],
    width: u32,
    height: u32,
    scale: f32,
    clip: Option<Bounds>,
    image: &ImagePrimitive,
) {
    let dest = Bounds::from_rect(image.fitted_rect(), scale);
    let dw = dest.right - dest.left;
    let dh = dest.bottom - dest.top;
    if dw <= 0.0 || dh <= 0.0 {
        return;
    }
    let sw = image.image.width() as usize;
    let sh = image.image.height() as usize;
    let source = image.image.pixels();
    for_pixels(width, height, dest, clip, |idx, x, y, clip_coverage| {
        if !dest.contains(x, y) {
            return;
        }
        let sx = (((x - dest.left) / dw * sw as f32) as usize).min(sw - 1);
        let sy = (((y - dest.top) / dh * sh as f32) as usize).min(sh - 1);
        let at = (sy * sw + sx) * 4;
        let src = ((source[at + 3] as u32) << 24)
            | ((source[at] as u32) << 16)
            | ((source[at + 1] as u32) << 8)
            | source[at + 2] as u32;
        pixels[idx] = blend(pixels[idx], src, clip_coverage);
    });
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
    /// Returns the packed texel, or 0 when the coordinate or page is outside the store
    /// or the page has never been uploaded.
    fn sample(&self, format: GlyphFormat, page: u32, x: usize, y: usize) -> u32 {
        if x >= PAGE_EDGE || y >= PAGE_EDGE {
            return 0;
        }
        let slots = match format {
            GlyphFormat::Alpha8 => &self.alpha,
            GlyphFormat::Rgba8 => &self.rgba,
        };
        let Some(atlas) = usize::try_from(page)
            .ok()
            .and_then(|p| slots.get(p))
            .and_then(Option::as_ref)
        else {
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
}

fn draw_text(
    pixels: &mut [u32],
    width: u32,
    height: u32,
    scale: f32,
    clip: Option<Bounds>,
    text: &TextPrimitive,
    atlases: &GlyphAtlases,
) {
    let tint = pack(text.color);
    for glyph in &text.glyphs {
        // Glyph dimensions and glyph.x/y are physical pixels, just as in wgpu.
        let rect = Bounds {
            left: glyph.x + text.origin.x.get() * scale,
            top: glyph.y + text.origin.y.get() * scale,
            right: glyph.x + text.origin.x.get() * scale + glyph.width,
            bottom: glyph.y + text.origin.y.get() * scale + glyph.height,
        };
        for_pixels(width, height, rect, clip, |idx, x, y, clip_coverage| {
            if !rect.contains(x, y) {
                return;
            }
            // Float-to-integer casts saturate. A far-offscreen glyph can therefore
            // yield usize::MAX; adding an atlas origin must not panic or wrap.
            let Some(gx) = (glyph.atlas_x as usize).checked_add((x - rect.left) as usize) else {
                return;
            };
            let Some(gy) = (glyph.atlas_y as usize).checked_add((y - rect.top) as usize) else {
                return;
            };
            let mask = atlases.sample(glyph.format, glyph.atlas_page, gx, gy);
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
            pixels[idx] = blend(pixels[idx], src, clip_coverage);
        });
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
    /// Test oracle: composite and clear whole layers, as before damage tracking.
    #[cfg(test)]
    full_layer_damage: bool,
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
            #[cfg(test)]
            full_layer_damage: false,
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
    pub fn render_scene(&mut self, scene: &Scene) -> Result<(), CpuRenderError> {
        self.validate_scene(scene)?;
        self.framebuffer.fill(pack(scene.clear_color()));
        let mut layers = std::mem::take(&mut self.layer_stack);
        let mut clips: Vec<Bounds> = Vec::new();
        for cmd in scene.commands() {
            let clip = clips.last().copied();
            if let Some(layer) = layers.last_mut()
                && let Some(damage) =
                    command_damage(cmd, self.scale_factor, clip, self.width, self.height)
            {
                layer.mark(damage);
            }
            match cmd {
                DrawCommand::PushClip(r) => {
                    let next = Bounds::from_rect(*r, self.scale_factor);
                    clips.push(clip.map_or(next, |existing| existing.intersect(next)));
                }
                DrawCommand::PopClip => {
                    clips.pop().expect("scene preflight validated clip balance");
                }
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
                        layer.mark(layer::Damage::full(self.width, self.height));
                    }
                    layers.push(layer);
                }
                DrawCommand::EndLayer => {
                    let mut layer = layers
                        .pop()
                        .expect("scene preflight validated layer balance");
                    match layers.last_mut() {
                        Some(parent) => {
                            if let Some(damage) =
                                layer.composite_into(&mut parent.pixels, self.width)
                            {
                                parent.mark(damage);
                            }
                        }
                        None => {
                            layer.composite_into(&mut self.framebuffer, self.width);
                        }
                    }
                    self.layer_pool.give(layer.pixels);
                }
                DrawCommand::Mesh { triangles, color } => {
                    let target = layers
                        .last_mut()
                        .map_or(&mut self.framebuffer, |l| &mut l.pixels);
                    mesh::draw(
                        target,
                        self.width,
                        self.height,
                        self.scale_factor,
                        clip,
                        triangles,
                        *color,
                    );
                }
                DrawCommand::Quad(q) => {
                    let target = layers
                        .last_mut()
                        .map_or(&mut self.framebuffer, |l| &mut l.pixels);
                    draw_quad(target, self.width, self.height, self.scale_factor, clip, q);
                }
                DrawCommand::Image(image) => {
                    let target = layers
                        .last_mut()
                        .map_or(&mut self.framebuffer, |l| &mut l.pixels);
                    draw_image(
                        target,
                        self.width,
                        self.height,
                        self.scale_factor,
                        clip,
                        image,
                    );
                }
                DrawCommand::Text(text) => {
                    for upload in &text.uploads {
                        self.atlases.upload(upload);
                    }
                    let target = layers
                        .last_mut()
                        .map_or(&mut self.framebuffer, |l| &mut l.pixels);
                    draw_text(
                        target,
                        self.width,
                        self.height,
                        self.scale_factor,
                        clip,
                        text,
                        &self.atlases,
                    );
                }
            }
        }
        self.layer_pool.end_frame();
        self.layer_stack = layers;
        // Software display surfaces are opaque; composite any remaining scene alpha over black.
        for (dst, pixel) in self.output.iter_mut().zip(self.framebuffer.iter()) {
            let a = (pixel >> 24) & 255;
            if a == 255 {
                *dst = pixel & 0x00ff_ffff;
            } else if a == 0 {
                *dst = 0;
            } else {
                let r = (pixel >> 16) & 255;
                let g = (pixel >> 8) & 255;
                let b = pixel & 255;
                *dst = ((r * a / 255) << 16) | ((g * a / 255) << 8) | (b * a / 255);
            }
        }
        Ok(())
    }
}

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
