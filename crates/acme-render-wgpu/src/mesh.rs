//! A reusable 4x MSAA coverage mask. Each mesh overwrites covered samples
//! with white, resolves once and paints its color through the text mask shader.
//! Existing surface and layer attachments remain single-sampled. The mask only
//! grows, so meshes whose extent changes between frames do not reallocate it.
use crate::clip::physical_clip_bounds;
use crate::draws::DrawBatchDesc;
use crate::instances::{GlyphInstance, normalize_color};
use crate::pipelines::{LAYER_TEXTURE_FORMAT, LayerTarget};
use acmeui_core::{Color, Logical, Point};

pub(crate) struct MeshDraw {
    vertices: std::ops::Range<u32>,
    viewport: [f32; 4],
    pub(crate) composite: u32,
    pub(crate) clip: Option<[f32; 4]>,
}

#[derive(Default)]
pub(crate) struct MeshFrame {
    pub(crate) vertices: Vec<[f32; 2]>,
    size: [u32; 2],
    pub(crate) count: u64,
}

/// Clip before viewport mapping. Hardware guard bands can rasterize beyond the
/// fractional viewport, and an integer scissor cannot represent that edge.
fn append_triangle(
    out: &mut Vec<[f32; 2]>,
    tri: [[f64; 2]; 3],
    lo: [f64; 2],
    hi: [f64; 2],
    origin: [f64; 2],
    size: [u32; 2],
) {
    let ndc = |p: [f64; 2]| {
        [
            ((p[0] - origin[0]) / f64::from(size[0]) * 2. - 1.) as f32,
            (1. - (p[1] - origin[1]) / f64::from(size[1]) * 2.) as f32,
        ]
    };
    if tri
        .iter()
        .all(|p| p[0] >= lo[0] && p[0] <= hi[0] && p[1] >= lo[1] && p[1] <= hi[1])
    {
        out.extend(tri.map(ndc));
        return;
    }
    // Clipping a triangle by four half-planes produces at most seven vertices.
    let mut polygon = [[0.; 2]; 8];
    polygon[..3].copy_from_slice(&tri);
    let mut count = 3;
    for (axis, edge, lower) in [
        (0, lo[0], true),
        (0, hi[0], false),
        (1, lo[1], true),
        (1, hi[1], false),
    ] {
        if count == 0 {
            return;
        }
        let input = polygon;
        let mut prev = input[count - 1];
        let mut n = 0;
        for &next in &input[..count] {
            let inside = |p: [f64; 2]| {
                if lower {
                    p[axis] >= edge
                } else {
                    p[axis] <= edge
                }
            };
            if inside(prev) != inside(next) {
                let t = (edge - prev[axis]) / (next[axis] - prev[axis]);
                let mut intersection = prev;
                intersection[axis] = edge;
                intersection[1 - axis] += t * (next[1 - axis] - prev[1 - axis]);
                polygon[n] = intersection;
                n += 1;
            }
            if inside(next) {
                polygon[n] = next;
                n += 1;
            }
            prev = next;
        }
        count = n;
    }
    for i in 2..count {
        out.extend([polygon[0], polygon[i - 1], polygon[i]].map(ndc));
    }
}

impl MeshFrame {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn extract(
        &mut self,
        triangles: &[[Point<Logical>; 3]],
        color: Color,
        clip: Option<[f32; 4]>,
        scale: f32,
        width: u32,
        height: u32,
        glyphs: &mut Vec<GlyphInstance>,
    ) -> Option<MeshDraw> {
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        let physical = |p: &Point<Logical>| {
            [
                f64::from(p.x.get()) * f64::from(scale),
                f64::from(p.y.get()) * f64::from(scale),
            ]
        };
        for p in triangles.iter().flatten() {
            let xy = physical(p);
            for i in 0..2 {
                lo[i] = lo[i].min(xy[i]);
                hi[i] = hi[i].max(xy[i]);
            }
        }
        let bounds = physical_clip_bounds(clip, scale, width, height);
        for i in 0..2 {
            lo[i] = lo[i].max(f64::from(bounds[i]));
            hi[i] = hi[i].min(f64::from(bounds[i + 2]));
        }
        if lo[0] >= hi[0] || lo[1] >= hi[1] {
            return None;
        }
        let origin = lo.map(f64::floor);
        let size = [
            (hi[0].ceil() - origin[0]) as u32,
            (hi[1].ceil() - origin[1]) as u32,
        ];
        let start = self.vertices.len() as u32;
        for tri in triangles {
            append_triangle(
                &mut self.vertices,
                tri.map(|p| physical(&p)),
                lo,
                hi,
                origin,
                size,
            );
        }
        if self.vertices.len() as u32 == start {
            return None;
        }
        let composite = glyphs.len() as u32;
        glyphs.push(GlyphInstance {
            rect: [
                origin[0] as f32,
                origin[1] as f32,
                size[0] as f32,
                size[1] as f32,
            ],
            uv: [0., 0., size[0] as f32, size[1] as f32],
            color: normalize_color([color.r, color.g, color.b, color.a]),
            viewport_mode: [width as f32, height as f32, 0., 0.],
            clip: [0., 0., width as f32, height as f32],
        });
        self.size = [self.size[0].max(size[0]), self.size[1].max(size[1])];
        self.count += 1;
        Some(MeshDraw {
            vertices: start..self.vertices.len() as u32,
            viewport: [0., 0., size[0] as f32, size[1] as f32],
            composite,
            clip,
        })
    }
}

/// Grow-only mask size: the current mask is kept while it covers `needed`.
pub(crate) fn mask_size(current: Option<(u32, u32)>, needed: [u32; 2]) -> (u32, u32) {
    current.map_or((needed[0], needed[1]), |(w, h)| {
        (w.max(needed[0]), h.max(needed[1]))
    })
}

/// Map the pixel-unit composite UVs of every mesh into the prepared mask.
pub(crate) fn normalize_uvs(
    glyphs: &mut [GlyphInstance],
    draws: &[DrawBatchDesc],
    mask: (u32, u32),
) {
    for draw in draws {
        if let DrawBatchDesc::Mesh(m) = draw {
            let uv = &mut glyphs[m.composite as usize].uv;
            uv[2] /= mask.0 as f32;
            uv[3] /= mask.1 as f32;
        }
    }
}

pub(crate) struct MeshResources {
    pipeline: wgpu::RenderPipeline,
    attachment: wgpu::TextureView,
    pub(crate) resolved: LayerTarget,
    buffer: wgpu::Buffer,
}

impl MeshResources {
    /// Upload this frame's vertices and return the mask size, or `None` when
    /// the frame has no visible mesh.
    pub(crate) fn prepare(
        slot: &mut Option<Self>,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        frame: &MeshFrame,
    ) -> Option<(u32, u32)> {
        if frame.vertices.is_empty() {
            return None;
        }
        let needed = std::mem::size_of_val(frame.vertices.as_slice()) as u64;
        let buffer = || {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("mesh vertices"),
                size: needed,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let targets = |(width, height): (u32, u32)| {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("mesh multisample mask"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 4,
                dimension: wgpu::TextureDimension::D2,
                format: LAYER_TEXTURE_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            (
                texture.create_view(&Default::default()),
                LayerTarget::new(device, layout, sampler, width, height, 0),
            )
        };
        let resources = slot.get_or_insert_with(|| {
            let shader = device.create_shader_module(wgpu::include_wgsl!("mesh.wgsl"));
            let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("triangle mesh sample coverage"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: 8,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0=>Float32x2],
                    }],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: LAYER_TEXTURE_FORMAT,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState {
                    count: 4,
                    ..Default::default()
                },
                multiview_mask: None,
                cache: None,
            });
            let (attachment, resolved) = targets(mask_size(None, frame.size));
            Self {
                pipeline,
                attachment,
                resolved,
                buffer: buffer(),
            }
        });
        let size = mask_size(Some(resources.resolved.size), frame.size);
        if resources.resolved.size != size {
            (resources.attachment, resources.resolved) = targets(size);
        }
        if resources.buffer.size() < needed {
            resources.buffer = buffer();
        }
        queue.write_buffer(&resources.buffer, 0, bytemuck::cast_slice(&frame.vertices));
        Some(size)
    }

    pub(crate) fn record(&self, encoder: &mut wgpu::CommandEncoder, draw: &MeshDraw) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("mesh coverage"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.attachment,
                resolve_target: Some(&self.resolved.view),
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let [x, y, w, h] = draw.viewport;
        pass.set_viewport(x, y, w, h, 0., 1.);
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.buffer.slice(..));
        pass.draw(draw.vertices.clone(), 0..1);
    }
}
