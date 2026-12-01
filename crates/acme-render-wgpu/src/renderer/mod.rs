//! The wgpu-backed [`Renderer`] and its construction, frame, atlas and recovery steps.

mod atlas;
mod buffers;
mod frame;
mod init;
mod recovery;
mod scene_images;
mod state;

#[cfg(test)]
pub(crate) use frame::{extract_frame_draws, linearized_clear_color, record_scene_passes};
pub use state::Renderer;

/// Initial per-buffer instance capacity (1024 instances approx 64 KiB each).
const INITIAL_QUAD_CAPACITY: u64 = 1024;
const INITIAL_GLYPH_CAPACITY: u64 = 1024;

pub(crate) fn initial_buffer_capacities() -> (u64, u64) {
    (
        INITIAL_QUAD_CAPACITY * std::mem::size_of::<crate::instances::Instance>() as u64,
        INITIAL_GLYPH_CAPACITY * std::mem::size_of::<crate::instances::GlyphInstance>() as u64,
    )
}

pub(crate) fn create_instance_buffers(
    device: &wgpu::Device,
    quad_cap: u64,
    glyph_cap: u64,
) -> ([wgpu::Buffer; 2], [wgpu::Buffer; 2]) {
    let mk_buf = |size: u64, label: &str| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::VERTEX,
            mapped_at_creation: false,
        })
    };
    (
        [
            mk_buf(quad_cap, "acme quad buffer"),
            mk_buf(quad_cap, "acme quad buffer"),
        ],
        [
            mk_buf(glyph_cap, "acme glyph buffer"),
            mk_buf(glyph_cap, "acme glyph buffer"),
        ],
    )
}
