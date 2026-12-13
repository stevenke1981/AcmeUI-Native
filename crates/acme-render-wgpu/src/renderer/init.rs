//! Renderer construction, surface resize and read-only accessors.

use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32};

use crate::atlas_pages::AtlasPages;
use crate::instances::normalize_scale;
use crate::pipelines::{build_render_resources, resize_layer_targets};
use crate::surface::{create_instance, init_device_and_surface};
use crate::{RenderError, RenderStats, SurfaceStatus};

use super::{Renderer, create_instance_buffers, initial_buffer_capacities};

impl Renderer {
    /// Creates a renderer from an owned window/display handle without exposing a
    /// concrete platform window type.
    pub async fn new(
        window: Arc<dyn Any + Send + Sync>,
        width: u32,
        height: u32,
        scale_factor: f32,
    ) -> Result<Self, RenderError> {
        let window = window
            .downcast::<winit::window::Window>()
            .map_err(|_| RenderError::WindowTarget)?;
        let instance = create_instance();
        let surface = instance
            .create_surface(window)
            .map_err(|error| RenderError::Surface(error.to_string()))?;
        let device_lost_flag = Arc::new(AtomicBool::new(false));
        let validation_error_streak = Arc::new(AtomicU32::new(0));
        let (device, queue, config) = init_device_and_surface(
            &instance,
            &surface,
            width,
            height,
            &device_lost_flag,
            &validation_error_streak,
        )
        .await?;
        let resources = build_render_resources(&device, config.format);
        let (quad_cap, glyph_cap) = initial_buffer_capacities();
        let (quad_buffers, glyph_buffers) = create_instance_buffers(&device, quad_cap, glyph_cap);
        Ok(Self {
            _instance: instance,
            surface,
            device,
            queue,
            config,
            surface_pipelines: resources.surface_pipelines,
            offscreen_pipelines: resources.offscreen_pipelines,
            atlas_pages: AtlasPages::default(),
            texture_layout: resources.texture_layout,
            image_sampler: resources.image_sampler,
            live_images: HashMap::new(),
            images: HashMap::new(),
            mesh_resources: None,
            layer_targets: Vec::new(),
            size: (width, height),
            status: if width == 0 || height == 0 {
                SurfaceStatus::Suspended
            } else {
                SurfaceStatus::Ready
            },
            scale_factor: normalize_scale(scale_factor),
            device_lost_flag,
            validation_error_streak,
            gpu_epoch: 0,
            quad_buffers,
            glyph_buffers,
            quad_capacities: [quad_cap, quad_cap],
            glyph_capacities: [glyph_cap, glyph_cap],
            current_frame: 0,
            stats: RenderStats::default(),
        })
    }

    pub fn stats(&self) -> &RenderStats {
        &self.stats
    }

    pub fn status(&self) -> SurfaceStatus {
        self.status
    }

    /// Monotonically increases after each successful GPU device recovery.
    pub fn gpu_epoch(&self) -> u64 {
        self.gpu_epoch
    }

    pub fn resize(&mut self, width: u32, height: u32, scale_factor: f32) {
        self.size = (width, height);
        self.scale_factor = normalize_scale(scale_factor);
        if width == 0 || height == 0 {
            self.mesh_resources = None;
            self.status = SurfaceStatus::Suspended;
            resize_layer_targets(
                &self.device,
                &self.texture_layout,
                &self.image_sampler,
                &mut self.layer_targets,
                0,
                0,
            );
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        resize_layer_targets(
            &self.device,
            &self.texture_layout,
            &self.image_sampler,
            &mut self.layer_targets,
            width,
            height,
        );
        self.status = SurfaceStatus::Ready;
    }
}
