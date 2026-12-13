//! GPU device-loss recovery and the test-only device-loss simulation hook.

#[cfg(test)]
use std::sync::atomic::Ordering;

use crate::atlas_pages::AtlasPages;
use crate::images::{create_image_resource, validate_image_upload};
use crate::pipelines::build_render_resources;
use crate::surface::{complete_recovery_state, init_device_and_surface};
use crate::{RenderError, RenderStats, SurfaceStatus};

use super::{Renderer, create_instance_buffers, initial_buffer_capacities};

impl Renderer {
    /// Recreates the GPU device, surface configuration, and all pipelines/atlases
    /// after device loss. Call this when `render()` returns `SurfaceAction::DeviceLost`.
    pub fn on_device_lost(&mut self) -> Result<(), RenderError> {
        tracing::info!("attempting GPU device recovery");

        let (device, queue, config) = pollster::block_on(init_device_and_surface(
            &self._instance,
            &self.surface,
            self.size.0,
            self.size.1,
            &self.device_lost_flag,
            &self.validation_error_streak,
        ))?;

        let resources = build_render_resources(&device, config.format);
        self.device = device;
        self.queue = queue;
        self.config = config;
        self.surface_pipelines = resources.surface_pipelines;
        self.offscreen_pipelines = resources.offscreen_pipelines;
        // Pages are recreated lazily on next use; the app restores their
        // content by calling `GlyphAtlas::clear()` after recovery.
        self.atlas_pages = AtlasPages::default();
        self.layer_targets.clear();
        self.mesh_resources = None;
        self.texture_layout = resources.texture_layout;
        self.image_sampler = resources.image_sampler;

        self.images.clear();
        let max_dimension = self.device.limits().max_texture_dimension_2d;
        for (key, image) in &self.live_images {
            let Ok(layout) = validate_image_upload(image.width(), image.height(), max_dimension)
            else {
                continue;
            };
            self.images.insert(
                *key,
                create_image_resource(
                    &self.device,
                    &self.queue,
                    &self.texture_layout,
                    &self.image_sampler,
                    image.clone(),
                    layout,
                ),
            );
        }

        // Recreate persistent buffers for the new device.
        let (quad_cap, glyph_cap) = initial_buffer_capacities();
        let (quad_buffers, glyph_buffers) =
            create_instance_buffers(&self.device, quad_cap, glyph_cap);
        self.quad_buffers = quad_buffers;
        self.glyph_buffers = glyph_buffers;
        self.quad_capacities = [quad_cap, quad_cap];
        self.glyph_capacities = [glyph_cap, glyph_cap];
        self.current_frame = 0;
        self.stats = RenderStats::default();

        complete_recovery_state(
            &self.device_lost_flag,
            &self.validation_error_streak,
            &mut self.status,
            &mut self.gpu_epoch,
        );
        if self.size.0 == 0 || self.size.1 == 0 {
            self.status = SurfaceStatus::Suspended;
        }
        tracing::info!("GPU device recovery successful");
        Ok(())
    }

    /// Simulates device loss for testing. Only available in test builds.
    #[cfg(test)]
    pub fn simulate_device_loss(&mut self) {
        self.device_lost_flag.store(true, Ordering::Release);
        self.status = SurfaceStatus::Recovering;
    }
}
