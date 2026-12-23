//! Integrate the union of horizontal triangle spans. Eight vertical samples
//! per clipped pixel row retain fractional horizontal coverage; shared edges
//! and overlapping joins are merged before the source color is blended.
use super::{Bounds, Pass, blend, pack};
use acmeui_core::{Color, Logical, Point};

struct Triangle {
    vertices: [(f64, f64); 3],
    top: f64,
    bottom: f64,
}

impl Triangle {
    fn span(&self, y: f64) -> Option<(f64, f64)> {
        let [a, b, c] = self.vertices;
        let mut left = f64::INFINITY;
        let mut right = f64::NEG_INFINITY;
        for ((x0, y0), (x1, y1)) in [(a, b), (b, c), (c, a)] {
            // Half-open edges count a vertex exactly once.
            if (y0 <= y && y < y1) || (y1 <= y && y < y0) {
                // With a far vertex this sum cancels and can leave the edge,
                // and with it the rectangle taken as damaged. Vertices are
                // finite, so the bounds are ordered.
                let x = (x0 + (y - y0) / (y1 - y0) * (x1 - x0)).clamp(x0.min(x1), x0.max(x1));
                left = left.min(x);
                right = right.max(x);
            }
        }
        (left < right).then_some((left, right))
    }
}

pub(super) fn draw(
    target: &mut [u32],
    pass: Pass,
    clip: Option<Bounds>,
    triangles: &[[Point<Logical>; 3]],
    color: Color,
) {
    let Pass {
        width,
        height,
        scale,
        scissor,
    } = pass;
    let viewport = Bounds {
        left: 0.,
        top: 0.,
        right: width as f32,
        bottom: height as f32,
    };
    let bounds = clip.map_or(viewport, |c| viewport.intersect(c));
    if bounds.left >= bounds.right || bounds.top >= bounds.bottom || color.a <= 0. {
        return;
    }
    let mut sorted: Vec<_> = triangles
        .iter()
        .filter_map(|tri| {
            let vertices = tri.map(|p| {
                (
                    f64::from(p.x.get()) * f64::from(scale),
                    f64::from(p.y.get()) * f64::from(scale),
                )
            });
            let [a, b, c] = vertices;
            let top = a.1.min(b.1).min(c.1);
            let bottom = a.1.max(b.1).max(c.1);
            (top < bottom && top < f64::from(bounds.bottom) && bottom > f64::from(bounds.top))
                .then_some(Triangle {
                    vertices,
                    top,
                    bottom,
                })
        })
        .collect();
    sorted.sort_unstable_by(|a, b| a.top.total_cmp(&b.top));
    let Some(first) = sorted.first() else { return };
    // The scissor only limits the rows and columns visited; span ends and
    // coverage are computed as without it.
    let start = ((first.top.max(f64::from(bounds.top))).floor() as usize).max(scissor.top);
    let bottom = sorted
        .iter()
        .map(|t| t.bottom)
        .fold(first.bottom, f64::max)
        .min(f64::from(bounds.bottom))
        .ceil() as usize;
    let bottom = bottom.min(height as usize).min(scissor.bottom);
    let mut waiting = sorted.iter().peekable();
    let mut active: Vec<&Triangle> = Vec::new();
    let mut spans = Vec::new();
    let mut coverage = vec![0f32; width as usize];
    let source = pack(color);
    for row in start..bottom {
        let top = (row as f64).max(f64::from(bounds.top));
        let end = (row as f64 + 1.).min(f64::from(bounds.bottom));
        let step = (end - top) / 8.;
        active.retain(|t| t.bottom > top);
        while waiting.peek().is_some_and(|t| t.top < end) {
            active.push(waiting.next().unwrap());
        }
        let mut touched = width as usize..0;
        for sample in 0..8 {
            let y = top + (f64::from(sample) + 0.5) * step;
            spans.clear();
            spans.extend(
                active
                    .iter()
                    .filter_map(|t| t.span(y))
                    .filter_map(|(a, b)| {
                        let a = a.max(f64::from(bounds.left));
                        let b = b.min(f64::from(bounds.right)).min(f64::from(width));
                        (a < b).then_some((a, b))
                    }),
            );
            spans.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            let mut remaining = spans.as_slice();
            while let Some((&(left, mut right), rest)) = remaining.split_first() {
                remaining = rest;
                while let Some((&(a, b), tail)) = remaining.split_first() {
                    if a > right {
                        break;
                    }
                    right = right.max(b);
                    remaining = tail;
                }
                let range = (left.floor() as usize).max(scissor.left)
                    ..(right.ceil() as usize).min(scissor.right);
                touched.start = touched.start.min(range.start);
                touched.end = touched.end.max(range.end);
                for x in range {
                    coverage[x] += ((right.min(x as f64 + 1.) - left.max(x as f64)) * step) as f32;
                }
            }
        }
        for x in touched {
            let dst = &mut target[row * width as usize + x];
            *dst = blend(*dst, source, coverage[x]);
            coverage[x] = 0.;
        }
    }
}
