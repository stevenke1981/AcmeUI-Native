//! Render pipelines, offscreen layer targets, the glyph atlas bind group layout,
//! and the image/layer sampler.

use crate::instances::{GlyphInstance, Instance};

/// Texture format used by offscreen pooled [`LayerTarget`] attachments.
pub(crate) const LAYER_TEXTURE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Set of pipelines compiled for a single target texture format.
pub(crate) struct PipelineSet {
    pub(crate) quad: wgpu::RenderPipeline,
    pub(crate) text: wgpu::RenderPipeline,
    pub(crate) layer: wgpu::RenderPipeline,
}

/// Shared GPU pipelines, texture bind group layout, and sampler for a render target format.
pub(crate) struct RenderResources {
    pub(crate) surface_pipelines: PipelineSet,
    pub(crate) offscreen_pipelines: PipelineSet,
    pub(crate) texture_layout: wgpu::BindGroupLayout,
    pub(crate) image_sampler: wgpu::Sampler,
}

/// Pooled offscreen RGBA8Unorm render target used for `BeginLayer`/`EndLayer` group opacity.
pub(crate) struct LayerTarget {
    pub(crate) size: (u32, u32),
    pub(crate) _texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
    pub(crate) bind_group: wgpu::BindGroup,
}

impl LayerTarget {
    pub(crate) fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        width: u32,
        height: u32,
        index: usize,
    ) -> Self {
        let safe_w = width.max(1);
        let safe_h = height.max(1);
        let label = format!("acme layer target {index}");
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(&label),
            size: wgpu::Extent3d {
                width: safe_w,
                height: safe_h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: LAYER_TEXTURE_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(&label),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        Self {
            size: (safe_w, safe_h),
            _texture: texture,
            view,
            bind_group,
        }
    }
}

/// Ensures `pool` has at least `needed_depth` layer targets matching `(width, height)`.
pub(crate) fn ensure_layer_targets(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    pool: &mut Vec<LayerTarget>,
    needed_depth: usize,
    width: u32,
    height: u32,
) {
    let safe_w = width.max(1);
    let safe_h = height.max(1);
    for idx in 0..needed_depth {
        let needs_rebuild = pool
            .get(idx)
            .is_none_or(|target| target.size != (safe_w, safe_h));
        if needs_rebuild {
            let target = LayerTarget::new(device, layout, sampler, safe_w, safe_h, idx);
            if idx < pool.len() {
                pool[idx] = target;
            } else {
                pool.push(target);
            }
        }
    }
}

/// Resizes existing pooled layer targets on viewport resize, or clears them when suspended.
pub(crate) fn resize_layer_targets(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    pool: &mut Vec<LayerTarget>,
    width: u32,
    height: u32,
) {
    if width == 0 || height == 0 {
        pool.clear();
        return;
    }
    for (idx, slot) in pool.iter_mut().enumerate() {
        if slot.size != (width, height) {
            *slot = LayerTarget::new(device, layout, sampler, width, height, idx);
        }
    }
}

fn build_textured_pipeline(
    device: &wgpu::Device,
    label: &str,
    pipeline_layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    target_format: wgpu::TextureFormat,
    blend: wgpu::BlendState,
    fragment_compilation_options: wgpu::PipelineCompilationOptions<'_>,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(pipeline_layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<GlyphInstance>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4],
            }],
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            compilation_options: fragment_compilation_options,
            targets: &[Some(wgpu::ColorTargetState {
                format: target_format,
                blend: Some(blend),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

fn build_pipeline_set(
    device: &wgpu::Device,
    quad_shader: &wgpu::ShaderModule,
    text_shader: &wgpu::ShaderModule,
    text_pipeline_layout: &wgpu::PipelineLayout,
    target_format: wgpu::TextureFormat,
) -> PipelineSet {
    let srgb_value = if target_format.is_srgb() { 1.0 } else { 0.0 };
    let constants = [("surface_is_srgb", srgb_value)];
    let fragment_compilation_options = wgpu::PipelineCompilationOptions {
        constants: &constants,
        ..Default::default()
    };

    let quad = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("acme quad pipeline"),
        layout: None,
        vertex: wgpu::VertexState {
            module: quad_shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Instance>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4],
            }],
        },
        fragment: Some(wgpu::FragmentState {
            module: quad_shader,
            entry_point: Some("fs_main"),
            compilation_options: fragment_compilation_options.clone(),
            targets: &[Some(wgpu::ColorTargetState {
                format: target_format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    });

    let text = build_textured_pipeline(
        device,
        "acme text pipeline",
        text_pipeline_layout,
        text_shader,
        target_format,
        wgpu::BlendState::ALPHA_BLENDING,
        fragment_compilation_options.clone(),
    );

    let layer = build_textured_pipeline(
        device,
        "acme layer composite pipeline",
        text_pipeline_layout,
        text_shader,
        target_format,
        wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
        fragment_compilation_options,
    );

    PipelineSet { quad, text, layer }
}

/// Shared helper: creates surface + offscreen pipelines, the glyph/layer bind group
/// layout, and the sampler from a device + swapchain format.
/// Used by `Renderer::new()`, `Renderer::on_device_lost()`, and offscreen GPU tests.
pub(crate) fn build_render_resources(
    device: &wgpu::Device,
    surface_format: wgpu::TextureFormat,
) -> RenderResources {
    let quad_shader = device.create_shader_module(wgpu::include_wgsl!("quad.wgsl"));
    let text_shader = device.create_shader_module(wgpu::include_wgsl!("text.wgsl"));
    let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("acme glyph atlas layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    });
    let text_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("acme text pipeline layout"),
        bind_group_layouts: &[Some(&texture_layout)],
        immediate_size: 0,
    });
    let surface_pipelines = build_pipeline_set(
        device,
        &quad_shader,
        &text_shader,
        &text_pipeline_layout,
        surface_format,
    );
    let offscreen_pipelines = build_pipeline_set(
        device,
        &quad_shader,
        &text_shader,
        &text_pipeline_layout,
        LAYER_TEXTURE_FORMAT,
    );
    let image_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("acme linear image sampler"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    RenderResources {
        surface_pipelines,
        offscreen_pipelines,
        texture_layout,
        image_sampler,
    }
}
