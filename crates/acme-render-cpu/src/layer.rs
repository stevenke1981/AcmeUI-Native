//! Offscreen layer buffers: reuse across frames and bounded damage regions.
//!
//! A layer buffer starts fully transparent. Drawing records a conservative
//! pixel rectangle (`Damage`) that holds every pixel the draw can touch. At
//! `EndLayer` only that rectangle is composited into the parent and then
//! cleared, so the buffer goes back to the pool fully transparent again.
//! Transparent layer pixels leave the parent unchanged when blended, so this
//! gives the same pixels as compositing the whole frame.

use acmeui_core::{DrawCommand, Logical, Point};

use super::{Bounds, kernel::Compositor};

/// A pixel rectangle `[left, right) x [top, bottom)` inside the framebuffer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Damage {
    pub(super) left: usize,
    pub(super) top: usize,
    pub(super) right: usize,
    pub(super) bottom: usize,
}

impl Damage {
    pub(super) fn full(width: u32, height: u32) -> Self {
        Self {
            left: 0,
            top: 0,
            right: width as usize,
            bottom: height as usize,
        }
    }

    /// Pixels a draw with these physical `bounds` and `clip` can touch, widened
    /// by one pixel. Non-finite geometry falls back to the whole frame.
    fn of(bounds: Bounds, clip: Option<Bounds>, width: u32, height: u32) -> Option<Self> {
        let visible = clip.map_or(bounds, |c| bounds.intersect(c));
        let edges = [visible.left, visible.top, visible.right, visible.bottom];
        if !edges.iter().all(|edge| edge.is_finite()) {
            return Some(Self::full(width, height));
        }
        // Clamped as integers: `limit as f32` rounds up past 2^24.
        let clamp = |value: f32, limit: u32| (value.max(0.0) as usize).min(limit as usize);
        let damage = Self {
            left: clamp(visible.left.floor() - 1.0, width),
            top: clamp(visible.top.floor() - 1.0, height),
            right: clamp(visible.right.ceil() + 1.0, width),
            bottom: clamp(visible.bottom.ceil() + 1.0, height),
        };
        (damage.left < damage.right && damage.top < damage.bottom).then_some(damage)
    }

    /// The shared pixels, or `None` when there are none.
    pub(super) fn intersect(self, other: Self) -> Option<Self> {
        let shared = Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        };
        (shared.left < shared.right && shared.top < shared.bottom).then_some(shared)
    }

    pub(super) fn area(self) -> usize {
        (self.right - self.left) * (self.bottom - self.top)
    }

    pub(super) fn union(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    /// Row-major index ranges covered by this rectangle. A rectangle without
    /// columns has no rows: a minimized frame can be billions of rows high.
    pub(super) fn rows(self, width: u32) -> impl Iterator<Item = std::ops::Range<usize>> {
        let width = width as usize;
        let bottom = if self.left < self.right {
            self.bottom
        } else {
            self.top
        };
        (self.top..bottom).map(move |y| y * width + self.left..y * width + self.right)
    }
}

/// Conservative physical bounds of a draw command, or `None` for commands that
/// do not paint (clips and layer markers).
pub(super) fn command_damage(
    command: &DrawCommand,
    scale: f32,
    clip: Option<Bounds>,
    width: u32,
    height: u32,
) -> Option<Damage> {
    let bounds = match command {
        DrawCommand::Quad(quad) => Bounds::from_rect(quad.rect, scale),
        DrawCommand::Image(image) => Bounds::from_rect(image.fitted_rect(), scale),
        DrawCommand::Mesh { triangles, .. } => points_bounds(triangles.iter().flatten(), scale)?,
        DrawCommand::Text(text) => {
            let x = text.origin.x.get() * scale;
            let y = text.origin.y.get() * scale;
            text.glyphs
                .iter()
                .map(|g| Bounds {
                    left: g.x + x,
                    top: g.y + y,
                    right: g.x + x + g.width,
                    bottom: g.y + y + g.height,
                })
                .reduce(|a, b| Bounds {
                    left: a.left.min(b.left),
                    top: a.top.min(b.top),
                    right: a.right.max(b.right),
                    bottom: a.bottom.max(b.bottom),
                })?
        }
        DrawCommand::PushClip(_)
        | DrawCommand::PopClip
        | DrawCommand::BeginLayer(_)
        | DrawCommand::EndLayer => return None,
    };
    Damage::of(bounds, clip, width, height)
}

fn points_bounds<'a>(
    points: impl Iterator<Item = &'a Point<Logical>>,
    scale: f32,
) -> Option<Bounds> {
    points.map(|p| (p.x.get() * scale, p.y.get() * scale)).fold(
        None,
        |acc: Option<Bounds>, (x, y)| {
            Some(match acc {
                None => Bounds {
                    left: x,
                    top: y,
                    right: x,
                    bottom: y,
                },
                Some(b) => Bounds {
                    left: b.left.min(x),
                    top: b.top.min(y),
                    right: b.right.max(x),
                    bottom: b.bottom.max(y),
                },
            })
        },
    )
}

/// One open layer: a pooled, initially transparent buffer and what was drawn.
pub(super) struct Layer {
    pub(super) opacity: f32,
    pub(super) pixels: Vec<u32>,
    pub(super) damage: Option<Damage>,
}

impl Layer {
    pub(super) fn mark(&mut self, damage: Damage) {
        self.damage = Some(self.damage.map_or(damage, |d| d.union(damage)));
    }

    /// Blend the damaged rectangle into `target`, then clear it so the buffer
    /// is fully transparent again. Returns that rectangle.
    pub(super) fn composite_into(&mut self, target: &mut [u32], width: u32) -> Option<Damage> {
        let damage = self.damage.take()?;
        let mut compositor = Compositor::new(self.opacity);
        for row in damage.rows(width) {
            let source = &mut self.pixels[row.clone()];
            compositor.row(&mut target[row], source);
            source.fill(0);
        }
        Some(damage)
    }
}

/// Transparent layer buffers kept between frames.
#[derive(Default)]
pub(super) struct LayerPool {
    free: Vec<Vec<u32>>,
    /// Deepest nesting seen in the current frame.
    peak: usize,
}

impl LayerPool {
    /// A transparent buffer of `len` pixels, reused when one is free.
    pub(super) fn take(&mut self, len: usize, depth: usize) -> Vec<u32> {
        self.peak = self.peak.max(depth);
        self.free.pop().unwrap_or_else(|| vec![0; len])
    }

    /// Return a buffer; the caller has already cleared its damage.
    pub(super) fn give(&mut self, pixels: Vec<u32>) {
        self.free.push(pixels);
    }

    /// Keep only as many buffers as this frame nested, so one deep frame does
    /// not hold its memory forever.
    pub(super) fn end_frame(&mut self) {
        self.free.truncate(self.peak);
        self.peak = 0;
    }

    /// Drop every buffer; their size no longer matches the framebuffer.
    pub(super) fn clear(&mut self) {
        self.free.clear();
        self.peak = 0;
    }

    #[cfg(test)]
    pub(super) fn free_len(&self) -> usize {
        self.free.len()
    }
}
