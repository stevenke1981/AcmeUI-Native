//! CPU rasterizer cases: `CpuRenderer::render_scene` on a fixed 1100x760
//! framebuffer with 2000 deterministic quads, at scale 1.0 and 2.0.
//!
//! The logical extent of the scene is framebuffer / scale, so each scale covers
//! the same physical pixels. A FNV-1a checksum of the output is recorded so a
//! run that silently draws nothing is visible in the JSON.
//!
//! `render_cpu/layer_*` (checklist B4) draw one translucent group at scale 1.0:
//! a 40x40 quad in one layer, a full-frame quad in one layer, and the 40x40
//! quad inside three nested layers. Their allocation bytes show what each
//! `BeginLayer` costs next to the area the layer actually covers.
//!
//! These cases reset the renderer before every sample, so they measure a full
//! redraw. `2000_quads_unchanged` and `2000_quads_one_quad_changed` do not:
//! they measure the redraw of only what changed (ROADMAP 235).

use acmeui_core::{Color, DrawCommand, LayerParams, QuadPrimitive, Rect, Scene};
use acmeui_render_cpu::CpuRenderer;
use anyhow::Result;

use crate::harness::{CaseResult, MetaValue, RunConfig, measure};

const FRAMEBUFFER: (u32, u32) = (1100, 760);
const QUAD_COUNT: usize = 2000;
const SCALES: [f32; 2] = [1.0, 2.0];
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

const SMALL_LAYER: f32 = 40.0;

pub fn run(config: RunConfig) -> Result<Vec<CaseResult>> {
    let mut cases = SCALES
        .iter()
        .map(|&scale| render_case(config, scale))
        .collect::<Result<Vec<_>>>()?;
    for (name, layers, full) in [
        ("layer_small_40x40", 1, false),
        ("layer_full_frame", 1, true),
        ("layer_nested_3_small_40x40", 3, false),
    ] {
        cases.push(layer_case(config, name, layers, full)?);
    }
    cases.push(repeat_case(config, "unchanged", false)?);
    cases.push(repeat_case(config, "one_quad_changed", true)?);
    Ok(cases)
}

/// The 2000-quad scene again, as is or with its last quad alternating between
/// two colours: what a frame costs when little or nothing changed (ROADMAP 235).
fn repeat_case(config: RunConfig, name: &str, change: bool) -> Result<CaseResult> {
    let (width, height) = FRAMEBUFFER;
    let first = build_scene(1.0);
    let mut second = Scene::with_clear(first.clear_color());
    for (index, command) in first.commands().iter().enumerate() {
        let mut command = command.clone();
        if let DrawCommand::Quad(quad) = &mut command
            && change
            && index + 1 == QUAD_COUNT
        {
            quad.color = Color::rgba(1.0, 1.0, 1.0, 1.0);
        }
        second.push(command);
    }
    let mut renderer = CpuRenderer::new(width, height, 1.0)?;
    renderer.render_scene(&first)?;
    renderer.render_scene(&second)?;
    let checksum = fnv1a64(renderer.pixels());
    let mut frame = 0usize;
    let samples = measure(config, || {
        frame += 1;
        renderer.render_scene(if frame % 2 == 0 { &second } else { &first })?;
        Ok(())
    })?;
    CaseResult::from_samples(
        format!("render_cpu/{QUAD_COUNT}_quads_{name}"),
        &samples,
        vec![
            ("quads", MetaValue::Count(QUAD_COUNT as u64)),
            ("framebuffer", MetaValue::Text(format!("{width}x{height}"))),
            (
                "checksum_fnv1a64",
                MetaValue::Text(format!("{checksum:016x}")),
            ),
        ],
    )
}

/// A clear colour and one quad wrapped in `layers` nested half-opaque layers.
fn layer_scene(layers: usize, full: bool) -> Scene {
    let (width, height) = FRAMEBUFFER;
    let rect = if full {
        Rect::new(0.0, 0.0, width as f32, height as f32)
    } else {
        Rect::new(100.0, 100.0, SMALL_LAYER, SMALL_LAYER)
    };
    let mut scene = Scene::with_clear(Color::rgba(0.08, 0.09, 0.12, 1.0));
    for _ in 0..layers {
        scene.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
    }
    scene.push(DrawCommand::Quad(QuadPrimitive {
        rect,
        color: Color::rgba(0.9, 0.4, 0.1, 1.0),
        radius: 0.0,
        border_width: 0.0,
        border_color: Color::rgba(0.0, 0.0, 0.0, 0.0),
    }));
    for _ in 0..layers {
        scene.push(DrawCommand::EndLayer);
    }
    scene
}

fn layer_case(config: RunConfig, name: &str, layers: usize, full: bool) -> Result<CaseResult> {
    let (width, height) = FRAMEBUFFER;
    let scene = layer_scene(layers, full);
    let mut renderer = CpuRenderer::new(width, height, 1.0)?;
    renderer.render_scene(&scene)?;
    let checksum = fnv1a64(renderer.pixels());
    let samples = measure(config, || {
        // Forget the shown frame: an unchanged scene is not drawn again.
        renderer.resize(width, height, 1.0)?;
        renderer.render_scene(&scene)?;
        Ok(())
    })?;
    let covered = if full {
        u64::from(width) * u64::from(height)
    } else {
        (SMALL_LAYER * SMALL_LAYER) as u64
    };
    CaseResult::from_samples(
        format!("render_cpu/{name}"),
        &samples,
        vec![
            ("layers", MetaValue::Count(layers as u64)),
            ("covered_pixels", MetaValue::Count(covered)),
            ("framebuffer", MetaValue::Text(format!("{width}x{height}"))),
            (
                "checksum_fnv1a64",
                MetaValue::Text(format!("{checksum:016x}")),
            ),
        ],
    )
}

fn render_case(config: RunConfig, scale: f32) -> Result<CaseResult> {
    let (width, height) = FRAMEBUFFER;
    let scene = build_scene(scale);
    let mut renderer = CpuRenderer::new(width, height, scale)?;
    renderer.render_scene(&scene)?;
    let checksum = fnv1a64(renderer.pixels());
    let samples = measure(config, || {
        // Forget the shown frame: an unchanged scene is not drawn again.
        renderer.resize(width, height, scale)?;
        renderer.render_scene(&scene)?;
        Ok(())
    })?;
    CaseResult::from_samples(
        format!("render_cpu/{QUAD_COUNT}_quads_scale_{scale:.1}"),
        &samples,
        vec![
            ("quads", MetaValue::Count(QUAD_COUNT as u64)),
            ("framebuffer", MetaValue::Text(format!("{width}x{height}"))),
            (
                "checksum_fnv1a64",
                MetaValue::Text(format!("{checksum:016x}")),
            ),
        ],
    )
}

/// Deterministic scene: a dark clear colour and `QUAD_COUNT` quads, a third of
/// them rounded with a border, spread over the logical extent.
fn build_scene(scale: f32) -> Scene {
    let (width, height) = FRAMEBUFFER;
    let logical_width = width as f32 / scale;
    let logical_height = height as f32 / scale;
    let mut scene = Scene::with_clear(Color::rgba(0.08, 0.09, 0.12, 1.0));
    for i in 0..QUAD_COUNT {
        let n = i as f32;
        let size = 12.0 + (i % 5) as f32 * 6.0;
        let x = (n * 37.0) % (logical_width - size);
        let y = (n * 23.0) % (logical_height - size);
        let rounded = i % 3 == 0;
        scene.push(DrawCommand::Quad(QuadPrimitive {
            rect: Rect::new(x, y, size, size),
            color: Color::rgba(channel(i * 7), channel(i * 13), channel(i * 29), 1.0),
            radius: if rounded { 4.0 } else { 0.0 },
            border_width: if rounded { 1.0 } else { 0.0 },
            border_color: Color::rgba(0.9, 0.9, 0.9, 1.0),
        }));
    }
    scene
}

fn channel(seed: usize) -> f32 {
    (seed % 256) as f32 / 255.0
}

fn fnv1a64(pixels: &[u32]) -> u64 {
    pixels
        .iter()
        .flat_map(|pixel| pixel.to_le_bytes())
        .fold(FNV_OFFSET, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_has_the_documented_quad_count() {
        let scene = build_scene(1.0);
        assert_eq!(scene.commands().len(), QUAD_COUNT);
        assert!(scene.validate().is_ok());
    }

    #[test]
    fn layer_scenes_are_valid_and_balanced() {
        for (layers, full) in [(1, false), (1, true), (3, false)] {
            let scene = layer_scene(layers, full);
            assert!(scene.validate().is_ok());
            assert_eq!(scene.commands().len(), layers * 2 + 1);
        }
    }

    #[test]
    fn checksum_is_empty_offset_for_no_pixels_and_sensitive_to_content() {
        assert_eq!(fnv1a64(&[]), FNV_OFFSET);
        assert_ne!(fnv1a64(&[0x0011_2233]), fnv1a64(&[0x0011_2234]));
        assert_eq!(fnv1a64(&[7, 8, 9]), fnv1a64(&[7, 8, 9]));
    }
}
