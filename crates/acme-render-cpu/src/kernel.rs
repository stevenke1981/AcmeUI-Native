//! Pixel loops that give exactly the bytes [`blend`] gives, without paying for it
//! on every pixel (ROADMAP 235, W2).

use super::{Bounds, blend, layer::Damage};

/// Smallest quad area, in pixels, that repays building an [`OpaqueTable`].
pub(super) const TABLE_MIN_PIXELS: usize = 1024;

/// `blend(dst, src, 1.0)` for every opaque `dst`. With the source fixed, each
/// output channel depends only on the same destination channel, and the output
/// alpha is the same for all of them.
pub(super) struct OpaqueTable {
    /// Output alpha and red.
    alpha_red: [u32; 256],
    green: [u32; 256],
    blue: [u32; 256],
}

impl OpaqueTable {
    pub(super) fn new(src: u32) -> Self {
        let mut table = Self {
            alpha_red: [0; 256],
            green: [0; 256],
            blue: [0; 256],
        };
        for value in 0..256 {
            let out = blend(0xff00_0000 | (value as u32 * 0x0001_0101), src, 1.0);
            table.alpha_red[value] = out & 0xffff_0000;
            table.green[value] = out & 0x0000_ff00;
            table.blue[value] = out & 0x0000_00ff;
        }
        table
    }

    /// `dst` must be opaque.
    pub(super) fn apply(&self, dst: u32) -> u32 {
        self.alpha_red[(dst >> 16 & 255) as usize]
            | self.green[(dst >> 8 & 255) as usize]
            | self.blue[(dst & 255) as usize]
    }
}

/// One colour drawn along horizontal spans.
pub(super) struct SpanFill {
    src: u32,
    tabled: bool,
    table: Option<OpaqueTable>,
    /// The last destination blended without the table, and its result. Flat
    /// regions repeat it.
    last: Option<(u32, u32)>,
}

impl SpanFill {
    /// `area` is the pixel area of the shape the spans belong to.
    pub(super) fn new(src: u32, area: usize) -> Self {
        Self {
            src,
            tabled: area >= TABLE_MIN_PIXELS,
            table: None,
            last: None,
        }
    }

    pub(super) fn paint(&mut self, pixels: &mut [u32]) {
        let src = self.src;
        match src >> 24 {
            255 => pixels.fill(src),
            0 => {}
            _ => {
                let last = &mut self.last;
                let mut blended = |dst: u32| match *last {
                    Some((from, to)) if from == dst => to,
                    _ => {
                        let to = blend(dst, src, 1.0);
                        *last = Some((dst, to));
                        to
                    }
                };
                if self.tabled {
                    let table = self.table.get_or_insert_with(|| OpaqueTable::new(src));
                    for pixel in pixels {
                        *pixel = if *pixel >= 0xff00_0000 {
                            table.apply(*pixel)
                        } else {
                            blended(*pixel)
                        };
                    }
                } else {
                    for pixel in pixels {
                        *pixel = blended(*pixel);
                    }
                }
            }
        }
    }
}

/// Source-over of layer rows at one opacity.
pub(super) struct Compositor {
    opacity: f32,
    /// A transparent source leaves the destination alone, except under a NaN
    /// opacity, which [`blend`] turns into 0.
    skip_clear: bool,
    /// The last `(dst, src, result)`; flat regions repeat it.
    last: (u32, u32, u32),
}

impl Compositor {
    pub(super) fn new(opacity: f32) -> Self {
        Self {
            opacity,
            skip_clear: !opacity.is_nan(),
            last: (0, 0, blend(0, 0, opacity)),
        }
    }

    pub(super) fn row(&mut self, target: &mut [u32], source: &[u32]) {
        for (dst, &src) in target.iter_mut().zip(source) {
            if src >> 24 == 0 && self.skip_clear {
                continue;
            }
            if (*dst, src) != (self.last.0, self.last.1) {
                self.last = (*dst, src, blend(*dst, src, self.opacity));
            }
            *dst = self.last.2;
        }
    }
}

/// Turn a row of the straight-alpha framebuffer into opaque 0x00RRGGBB output,
/// compositing any remaining alpha over black.
pub(super) fn present(output: &mut [u32], frame: &[u32]) {
    if frame.iter().fold(u32::MAX, |all, pixel| all & pixel) >> 24 == 255 {
        for (dst, pixel) in output.iter_mut().zip(frame) {
            *dst = pixel & 0x00ff_ffff;
        }
        return;
    }
    for (dst, pixel) in output.iter_mut().zip(frame) {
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
}

/// The frame pixels a glyph or image mask at `rect` visits: inside the clip's
/// pixel range, with their centres inside `rect`.
pub(super) fn mask_pixels(
    width: u32,
    height: u32,
    rect: Bounds,
    clip: Option<Bounds>,
) -> Option<Damage> {
    // Minimized surfaces and malformed geometry must not enter the raster loops.
    if width == 0
        || height == 0
        || ![rect.left, rect.top, rect.right, rect.bottom]
            .iter()
            .all(|value| value.is_finite())
    {
        return None;
    }
    let visible = clip.map_or(rect, |region| rect.intersect(region));
    // Clamped as integers: `limit as f32` rounds up past 2^24.
    let low = |value: f32, limit: u32| (value.floor().max(0.0) as usize).min(limit as usize);
    let high = |value: f32, limit: u32| (value.ceil().max(0.0) as usize).min(limit as usize);
    let mut span = Damage {
        left: low(visible.left, width),
        top: low(visible.top, height),
        right: high(visible.right, width),
        bottom: high(visible.bottom, height),
    };
    // `Bounds::contains` on pixel centres; this drops at most one pixel per side.
    while span.left < span.right && (span.left as f32 + 0.5) < rect.left {
        span.left += 1;
    }
    while span.left < span.right && ((span.right - 1) as f32 + 0.5) >= rect.right {
        span.right -= 1;
    }
    while span.top < span.bottom && (span.top as f32 + 0.5) < rect.top {
        span.top += 1;
    }
    while span.top < span.bottom && ((span.bottom - 1) as f32 + 0.5) >= rect.bottom {
        span.bottom -= 1;
    }
    (span.left < span.right && span.top < span.bottom).then_some(span)
}

/// The clip whose coverage must still be computed per pixel of `span`, or `None`
/// when every one of those pixels lies wholly inside it (coverage exactly 1).
pub(super) fn crossing_clip(clip: Option<Bounds>, span: Damage) -> Option<Bounds> {
    // Above 2^23 a pixel edge is no longer exact in `f32`.
    const EXACT: usize = 1 << 23;
    clip.filter(|c| {
        !(span.right <= EXACT
            && span.bottom <= EXACT
            && c.left <= span.left as f32
            && c.top <= span.top as f32
            && c.right >= span.right as f32
            && c.bottom >= span.bottom as f32)
    })
}
