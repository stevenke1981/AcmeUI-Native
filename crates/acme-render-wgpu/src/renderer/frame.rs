//! Per-frame rendering: scene compilation, instance extraction, atlas uploads and submission.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering;

use acmeui_core::{DrawCommand, GlyphFormat as SceneGlyphFormat, Scene};

use crate::atlas_pages::{AtlasPages, UploadKey};
use crate::batch::{self, RenderOp};
use crate::draws::{
    DrawBatchDesc, ImageBatchDesc, LayerCompositeDesc, QuadBatchDesc, push_text_batch, scissor,
};
use crate::images::{ImageResource, ImageResourceKey, image_resource_key};
use crate::instances::{
    GlyphInstance, Instance, collect_text_glyphs, image_primitive_to_instance, normalize_color,
    quad_primitive_to_instance,
};
use crate::pipelines::{LayerTarget, PipelineSet, ensure_layer_targets};
use crate::surface::{
    AcquireOutcome, finish_healthy_frame, is_device_lost, resolve_surface_action,
};
use crate::{Frame, Quad, SurfaceAction, SurfaceStatus};

use super::Renderer;

pub(crate) struct ExtractedFrame {
    pub(crate) meshes: crate::mesh::MeshFrame,
    pub(crate) quads: Vec<Instance>,
    pub(crate) glyphs: Vec<GlyphInstance>,
    pub(crate) draw_batches: Vec<DrawBatchDesc>,
    pub(crate) max_layer_depth: usize,
    pub(crate) image_count: u64,
    pub(crate) layer_blit_count: u64,
}

fn srgb_channel_to_linear(channel: f32) -> f64 {
    let c = if channel.is_finite() {
        channel.clamp(0.0, 1.0)
    } else {
        0.0
    } as f64;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub(crate) fn linearized_clear_color(
    clear: acmeui_core::Color,
    target_is_srgb: bool,
) -> wgpu::Color {
    let clean = |v: f32| {
        if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    if target_is_srgb {
        wgpu::Color {
            r: srgb_channel_to_linear(clear.r),
            g: srgb_channel_to_linear(clear.g),
            b: srgb_channel_to_linear(clear.b),
            a: clean(clear.a) as f64,
        }
    } else {
        wgpu::Color {
            r: clean(clear.r) as f64,
            g: clean(clear.g) as f64,
            b: clean(clear.b) as f64,
            a: clean(clear.a) as f64,
        }
    }
}

pub(crate) fn extract_frame_draws(
    scene: &Scene,
    ops: &[RenderOp],
    scale: f32,
    width: u32,
    height: u32,
) -> ExtractedFrame {
    let mut meshes = crate::mesh::MeshFrame::default();
    let mut all_quads: Vec<Instance> = Vec::new();
    let mut all_glyphs: Vec<GlyphInstance> = Vec::new();
    let mut draw_batches: Vec<DrawBatchDesc> = Vec::new();
    let mut layer_stack: Vec<(usize, f32)> = Vec::new();
    let mut max_layer_depth = 0usize;
    let mut image_count = 0u64;
    let mut layer_blit_count = 0u64;
    let vw = width as f32;
    let vh = height as f32;

    for op in ops {
        match op {
            RenderOp::BeginLayer { opacity } => {
                let layer_index = layer_stack.len();
                layer_stack.push((layer_index, *opacity));
                max_layer_depth = max_layer_depth.max(layer_stack.len());
                draw_batches.push(DrawBatchDesc::BeginLayer);
            }
            RenderOp::EndLayer => {
                let (layer_index, opacity) = layer_stack
                    .pop()
                    .expect("compiled ops guarantee balanced layers");
                let start = all_glyphs.len() as u32;
                all_glyphs.push(GlyphInstance {
                    rect: [0.0, 0.0, vw, vh],
                    uv: [0.0, 0.0, 1.0, 1.0],
                    color: [opacity; 4],
                    viewport_mode: [vw, vh, 2.0, 0.0],
                    clip: [0.0, 0.0, vw, vh],
                });
                draw_batches.push(DrawBatchDesc::EndLayer(LayerCompositeDesc {
                    layer_index,
                    opacity,
                    start,
                }));
                layer_blit_count += 1;
            }
            RenderOp::Draw(batch) => {
                let cmd_range = batch.command_start..batch.command_end;
                match batch.pipeline {
                    batch::BatchPipeline::Mesh => {
                        if let DrawCommand::Mesh { triangles, color } =
                            &scene.commands()[batch.command_start]
                            && let Some(draw) = meshes.extract(
                                triangles,
                                *color,
                                batch.clip,
                                scale,
                                width,
                                height,
                                &mut all_glyphs,
                            )
                        {
                            draw_batches.push(DrawBatchDesc::Mesh(draw));
                        }
                    }
                    batch::BatchPipeline::Quad => {
                        let start = all_quads.len() as u32;
                        for cmd_idx in cmd_range {
                            if let DrawCommand::Quad(prim) = &scene.commands()[cmd_idx] {
                                all_quads.push(quad_primitive_to_instance(
                                    prim, batch.clip, scale, width, height,
                                ));
                            }
                        }
                        let count = all_quads.len() as u32 - start;
                        if count > 0 {
                            draw_batches.push(DrawBatchDesc::Quad(QuadBatchDesc {
                                clip: batch.clip,
                                start,
                                count,
                            }));
                        }
                    }
                    batch::BatchPipeline::TextAlpha => {
                        let format = SceneGlyphFormat::Alpha8;
                        let glyphs = collect_text_glyphs(
                            scene, cmd_range, format, batch.clip, scale, width, height,
                        );
                        push_text_batch(
                            glyphs,
                            format,
                            batch.clip,
                            &mut all_glyphs,
                            &mut draw_batches,
                        );
                    }
                    batch::BatchPipeline::TextRgba => {
                        let format = SceneGlyphFormat::Rgba8;
                        let glyphs = collect_text_glyphs(
                            scene, cmd_range, format, batch.clip, scale, width, height,
                        );
                        push_text_batch(
                            glyphs,
                            format,
                            batch.clip,
                            &mut all_glyphs,
                            &mut draw_batches,
                        );
                    }
                    batch::BatchPipeline::Image => {
                        for cmd_idx in cmd_range {
                            if let DrawCommand::Image(primitive) = &scene.commands()[cmd_idx] {
                                let start = all_glyphs.len() as u32;
                                all_glyphs.push(image_primitive_to_instance(
                                    primitive, batch.clip, scale, width, height,
                                ));
                                draw_batches.push(DrawBatchDesc::Image(ImageBatchDesc {
                                    key: image_resource_key(&primitive.image),
                                    clip: batch.clip,
                                    start,
                                    count: 1,
                                }));
                                image_count += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    ExtractedFrame {
        meshes,
        quads: all_quads,
        glyphs: all_glyphs,
        draw_batches,
        max_layer_depth,
        image_count,
        layer_blit_count,
    }
}

fn apply_scissor(
    pass: &mut wgpu::RenderPass<'_>,
    clip: Option<[f32; 4]>,
    scale: f32,
    width: u32,
    height: u32,
) -> bool {
    let scissor_rect = match clip {
        Some(c) => {
            let Some(scissor_rect) = scissor(c, scale, width, height) else {
                return false;
            };
            scissor_rect
        }
        None => [0, 0, width, height],
    };
    pass.set_scissor_rect(
        scissor_rect[0],
        scissor_rect[1],
        scissor_rect[2],
        scissor_rect[3],
    );
    true
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn record_scene_passes(
    encoder: &mut wgpu::CommandEncoder,
    main_view: &wgpu::TextureView,
    clear_color: wgpu::Color,
    surface_pipelines: &PipelineSet,
    offscreen_pipelines: &PipelineSet,
    layer_targets: &[LayerTarget],
    atlas_pages: &AtlasPages,
    images: &HashMap<ImageResourceKey, ImageResource>,
    quad_buffer: &wgpu::Buffer,
    glyph_buffer: &wgpu::Buffer,
    mesh_resources: Option<&crate::mesh::MeshResources>,
    draw_batches: &[DrawBatchDesc],
    width: u32,
    height: u32,
    scale: f32,
) -> u64 {
    struct ActiveLayerState {
        index: usize,
        cleared: bool,
    }

    let mut draw_count = 0u64;
    let mut main_cleared = false;
    let mut layer_stack: Vec<ActiveLayerState> = Vec::new();
    let mut idx = 0usize;

    while idx < draw_batches.len() {
        let (pending_mesh, pending_composite) = match &draw_batches[idx] {
            DrawBatchDesc::Mesh(draw) => {
                let mask = mesh_resources.expect("mesh resources prepared before recording");
                mask.record(encoder, draw);
                draw_count += 1;
                idx += 1;
                (Some((draw, mask)), None)
            }
            DrawBatchDesc::BeginLayer => {
                let index = layer_stack.len();
                layer_stack.push(ActiveLayerState {
                    index,
                    cleared: false,
                });
                idx += 1;
                continue;
            }
            DrawBatchDesc::EndLayer(composite) => {
                let child = layer_stack
                    .pop()
                    .expect("compiled draw batches guarantee balanced layers");
                idx += 1;
                if !child.cleared || composite.opacity <= 0. {
                    continue;
                }
                (None, Some(composite))
            }
            _ => (None, None),
        };
        let (view, load, pipelines, pass_label) = match layer_stack.last_mut() {
            Some(active) => {
                let load = if active.cleared {
                    wgpu::LoadOp::Load
                } else {
                    active.cleared = true;
                    wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)
                };
                (
                    &layer_targets[active.index].view,
                    load,
                    offscreen_pipelines,
                    "acme layer pass",
                )
            }
            None => {
                let load = if main_cleared {
                    wgpu::LoadOp::Load
                } else {
                    main_cleared = true;
                    wgpu::LoadOp::Clear(clear_color)
                };
                (main_view, load, surface_pipelines, "acme main pass")
            }
        };

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(pass_label),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            if let Some((draw, mask)) = pending_mesh
                && apply_scissor(&mut pass, draw.clip, scale, width, height)
            {
                pass.set_pipeline(&pipelines.text);
                pass.set_bind_group(0, &mask.resolved.bind_group, &[]);
                pass.set_vertex_buffer(0, glyph_buffer.slice(..));
                pass.draw(0..6, draw.composite..draw.composite + 1);
                draw_count += 1;
            }
            if let Some(composite) = pending_composite {
                pass.set_scissor_rect(0, 0, width, height);
                pass.set_pipeline(&pipelines.layer);
                pass.set_bind_group(0, &layer_targets[composite.layer_index].bind_group, &[]);
                pass.set_vertex_buffer(0, glyph_buffer.slice(..));
                pass.draw(0..6, composite.start..composite.start + 1);
                draw_count += 1;
            }

            while idx < draw_batches.len() {
                match &draw_batches[idx] {
                    DrawBatchDesc::Mesh(_)
                    | DrawBatchDesc::BeginLayer
                    | DrawBatchDesc::EndLayer(_) => break,
                    DrawBatchDesc::Quad(batch) => {
                        if apply_scissor(&mut pass, batch.clip, scale, width, height) {
                            pass.set_pipeline(&pipelines.quad);
                            pass.set_vertex_buffer(0, quad_buffer.slice(..));
                            pass.draw(0..6, batch.start..batch.start + batch.count);
                            draw_count += 1;
                        }
                    }
                    DrawBatchDesc::Glyph(batch) => {
                        if apply_scissor(&mut pass, batch.clip, scale, width, height)
                            && let Some(page) = atlas_pages.get(batch.format, batch.page)
                        {
                            pass.set_pipeline(&pipelines.text);
                            pass.set_bind_group(0, &page.bind_group, &[]);
                            pass.set_vertex_buffer(0, glyph_buffer.slice(..));
                            pass.draw(0..6, batch.start..batch.start + batch.count);
                            draw_count += 1;
                        }
                    }
                    DrawBatchDesc::Image(batch) => {
                        if apply_scissor(&mut pass, batch.clip, scale, width, height)
                            && let Some(resource) = images.get(&batch.key)
                        {
                            pass.set_pipeline(&pipelines.text);
                            pass.set_bind_group(0, &resource.bind_group, &[]);
                            pass.set_vertex_buffer(0, glyph_buffer.slice(..));
                            pass.draw(0..6, batch.start..batch.start + batch.count);
                            draw_count += 1;
                        }
                    }
                }
                idx += 1;
            }
        }
    }

    if !main_cleared {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("acme clear pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: main_view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear_color),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }

    draw_count
}

impl Renderer {
    /// Render a [`Scene`] directly, bypassing the legacy [`Frame`] format.
    ///
    /// This is the primary render entry point.  The legacy [`render`](Self::render)
    /// method bridges to this via [`batch::scene_from_frame`].
    pub fn render_scene(&mut self, scene: &Scene) -> SurfaceAction {
        self.render_scene_with_acquire(scene, |surface| surface.get_current_texture())
    }

    // The acquisition boundary is injectable so recovery tests exercise the same
    // upload and submission path as real frames, with deterministic failures.
    fn render_scene_with_acquire(
        &mut self,
        scene: &Scene,
        acquire: impl FnOnce(&wgpu::Surface<'_>) -> wgpu::CurrentSurfaceTexture,
    ) -> SurfaceAction {
        // Reject malformed command structure before mutating CPU or GPU resources.
        let ops = match batch::try_compile_ops(scene) {
            Ok(ops) => ops,
            Err(error) => {
                tracing::error!(?error, "invalid scene");
                return SurfaceAction::Exit;
            }
        };

        // Keep backend-neutral CPU image state current even when acquisition
        // immediately reports device loss. Recovery rebuilds only this live set.
        self.update_live_scene_images(scene);

        // ---- surface acquire preamble ----
        let suspended = self.status == SurfaceStatus::Suspended;
        let lost = is_device_lost(&self.device_lost_flag);
        let pre_acquire_action = resolve_surface_action(suspended, lost, AcquireOutcome::Success);
        // Device recovery invalidates the application's atlas. A suspended
        // surface with a healthy device must still consume one-shot uploads.
        if lost {
            return pre_acquire_action;
        }
        let streak_before = self.validation_error_streak.load(Ordering::Acquire);
        let mut reconfigure_after_present = false;
        // ---- atlas upload from scene ----
        let mut uploaded_regions: HashSet<UploadKey> = HashSet::new();
        let mut atlas_total = 0u64;
        let mut atlas_skipped = 0u64;
        let mut atlas_bytes = 0u64;
        {
            let (total, skipped, bytes) = self.upload_scene_atlas(scene, &mut uploaded_regions);
            atlas_total += total;
            atlas_skipped += skipped;
            atlas_bytes += bytes;
        }
        self.stats.bytes_uploaded += atlas_bytes;
        self.stats.atlas_hit_rate = if atlas_total > 0 {
            (atlas_skipped as f64 / atlas_total as f64) * 100.0
        } else {
            100.0
        };

        if pre_acquire_action != SurfaceAction::Rendered {
            if atlas_bytes > 0 {
                self.queue.submit([]);
            }
            return pre_acquire_action;
        }

        // Glyph uploads are one-shot: the application atlas will hit next time.
        // Deliver them before a transient acquire failure can discard this Scene.
        let acquired = acquire(&self.surface);
        let lost = is_device_lost(&self.device_lost_flag);
        let outcome = match &acquired {
            wgpu::CurrentSurfaceTexture::Success(_) => AcquireOutcome::Success,
            wgpu::CurrentSurfaceTexture::Suboptimal(_) => AcquireOutcome::Suboptimal,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                AcquireOutcome::OutdatedOrLost
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                AcquireOutcome::TimeoutOrOccluded
            }
            wgpu::CurrentSurfaceTexture::Validation => AcquireOutcome::Validation,
        };
        let action = resolve_surface_action(suspended, lost, outcome);
        if action != SurfaceAction::Rendered {
            // write_texture stages data until submit. Flush on a skipped frame
            // so repeated occlusion cannot accumulate staging allocations.
            if atlas_bytes > 0 {
                self.queue.submit([]);
            }
            if outcome == AcquireOutcome::OutdatedOrLost {
                self.status = SurfaceStatus::Recovering;
                self.surface.configure(&self.device, &self.config);
                self.status = SurfaceStatus::Ready;
            } else if outcome == AcquireOutcome::Validation {
                tracing::warn!("surface acquisition validation failure");
            }
            return action;
        }
        let output = match acquired {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
                reconfigure_after_present = true;
                frame
            }
            _ => return SurfaceAction::Skip,
        };

        self.stats.bytes_uploaded += self.sync_scene_images();

        // ---- extract instances and layer composites ----
        let scale = self.scale_factor;
        let config_w = self.config.width;
        let config_h = self.config.height;
        let mut extracted = extract_frame_draws(scene, &ops, scale, config_w, config_h);

        // Mesh composite UVs depend on the prepared mask size, so the mask is
        // prepared before the glyph instances are uploaded.
        if let Some(mask) = crate::mesh::MeshResources::prepare(
            &mut self.mesh_resources,
            &self.device,
            &self.queue,
            &self.texture_layout,
            &self.image_sampler,
            &extracted.meshes,
        ) {
            crate::mesh::normalize_uvs(&mut extracted.glyphs, &extracted.draw_batches, mask);
        }
        self.stats.bytes_uploaded +=
            std::mem::size_of_val(extracted.meshes.vertices.as_slice()) as u64;

        // ---- write double-buffered vertex buffers ----
        let buf_idx = self.current_frame;
        let instance_size = std::mem::size_of::<Instance>() as u64;
        let quad_instances_needed = extracted.quads.len() as u64;
        let needed_quad_bytes = quad_instances_needed * instance_size;
        self.ensure_quad_capacity(needed_quad_bytes, buf_idx);
        if !extracted.quads.is_empty() {
            self.queue.write_buffer(
                &self.quad_buffers[buf_idx],
                0,
                bytemuck::cast_slice(&extracted.quads),
            );
            self.stats.bytes_uploaded += needed_quad_bytes;
        }

        let glyph_size = std::mem::size_of::<GlyphInstance>() as u64;
        let needed_glyph_bytes = extracted.glyphs.len() as u64 * glyph_size;
        self.ensure_glyph_capacity(needed_glyph_bytes, buf_idx);
        if !extracted.glyphs.is_empty() {
            self.queue.write_buffer(
                &self.glyph_buffers[buf_idx],
                0,
                bytemuck::cast_slice(&extracted.glyphs),
            );
            self.stats.bytes_uploaded += needed_glyph_bytes;
        }

        // Every atlas page and offscreen layer target must exist before passes begin.
        self.ensure_glyph_pages(&extracted.draw_batches);
        ensure_layer_targets(
            &self.device,
            &self.texture_layout,
            &self.image_sampler,
            &mut self.layer_targets,
            extracted.max_layer_depth,
            config_w,
            config_h,
        );

        // ---- render passes ----
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("acme frame"),
            });
        let clear_color = linearized_clear_color(scene.clear, self.config.format.is_srgb());
        let draw_count = record_scene_passes(
            &mut encoder,
            &view,
            clear_color,
            &self.surface_pipelines,
            &self.offscreen_pipelines,
            &self.layer_targets,
            &self.atlas_pages,
            &self.images,
            &self.quad_buffers[buf_idx],
            &self.glyph_buffers[buf_idx],
            self.mesh_resources.as_ref(),
            &extracted.draw_batches,
            config_w,
            config_h,
            scale,
        );

        self.queue.submit(Some(encoder.finish()));
        output.present();
        finish_healthy_frame(
            &self.device_lost_flag,
            &self.validation_error_streak,
            streak_before,
        );

        // ---- update stats ----
        self.stats.draw_calls = draw_count;
        self.stats.quad_count = quad_instances_needed;
        self.stats.glyph_count = extracted.glyphs.len() as u64
            - extracted.image_count
            - extracted.layer_blit_count
            - extracted.meshes.count;
        self.stats.image_count = extracted.image_count;
        // ---- flip frame ring ----
        self.current_frame ^= 1;
        if reconfigure_after_present {
            self.surface.configure(&self.device, &self.config);
            SurfaceAction::Reconfigure
        } else {
            SurfaceAction::Rendered
        }
    }

    /// Legacy bridge: converts a [`Frame`] to a [`Scene`] via
    /// [`batch::scene_from_frame`] and delegates to [`render_scene`](Self::render_scene).
    pub fn render(&mut self, frame: &Frame) -> SurfaceAction {
        let scene = batch::scene_from_frame(frame);
        self.render_scene(&scene)
    }

    #[allow(dead_code)]
    fn quad_instance(&self, quad: &Quad) -> Instance {
        let clean = |value: f32| if value.is_finite() { value } else { 0.0 };
        Instance {
            rect: [
                clean(quad.rect[0]) * self.scale_factor,
                clean(quad.rect[1]) * self.scale_factor,
                clean(quad.rect[2]).max(0.0) * self.scale_factor,
                clean(quad.rect[3]).max(0.0) * self.scale_factor,
            ],
            color: normalize_color(quad.color),
            border_color: normalize_color(quad.border_color),
            extras: [
                clean(quad.radius).max(0.0) * self.scale_factor,
                clean(quad.border_width).max(0.0) * self.scale_factor,
                self.config.width as f32,
                self.config.height as f32,
            ],
            clip: [
                0.0,
                0.0,
                self.config.width as f32,
                self.config.height as f32,
            ],
        }
    }
}

#[cfg(all(test, target_os = "windows"))]
mod recovery_tests {
    use super::*;
    use acmeui_core::{AtlasUpload, Color, GlyphDraw, GlyphFormat, Point, TextPrimitive};
    use std::sync::Arc;
    use winit::event_loop::EventLoop;
    use winit::platform::windows::EventLoopBuilderExtWindows;
    use winit::window::Window;

    #[test]
    #[ignore = "requires a Windows window and real GPU; run explicitly"]
    #[allow(deprecated)]
    fn skipped_acquisition_preserves_one_shot_glyph_uploads() {
        let _gpu_guard = crate::surface::GPU_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let event_loop = EventLoop::builder().with_any_thread(true).build().unwrap();
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_visible(false)
                        .with_inner_size(winit::dpi::PhysicalSize::new(64, 64)),
                )
                .unwrap(),
        );
        let mut renderer = pollster::block_on(Renderer::new(window, 64, 64, 1.0)).unwrap();
        let mut invalid = Scene::new();
        invalid.push(DrawCommand::EndLayer);
        assert_eq!(
            renderer.render_scene_with_acquire(&invalid, |_| {
                panic!("invalid scene must be rejected before surface acquisition")
            }),
            SurfaceAction::Exit
        );
        assert_eq!(renderer.stats.bytes_uploaded, 0);
        assert!(renderer.live_images.is_empty());
        for (page, outcome) in [
            wgpu::CurrentSurfaceTexture::Timeout,
            wgpu::CurrentSurfaceTexture::Occluded,
            wgpu::CurrentSurfaceTexture::Outdated,
            wgpu::CurrentSurfaceTexture::Occluded, // zero-sized / suspended surface
        ]
        .into_iter()
        .enumerate()
        {
            let mut text = TextPrimitive {
                origin: Point::new(0.0, 0.0),
                color: Color::rgba(1.0, 1.0, 1.0, 1.0),
                glyphs: vec![GlyphDraw {
                    x: 0.0,
                    y: 0.0,
                    width: 2.0,
                    height: 2.0,
                    atlas_x: 0,
                    atlas_y: 0,
                    atlas_page: page as u32,
                    format: GlyphFormat::Alpha8,
                }],
                uploads: vec![AtlasUpload {
                    page: page as u32,
                    origin: [0, 0],
                    size: [2, 2],
                    format: GlyphFormat::Alpha8,
                    pixels: vec![255; 4],
                }],
            };
            let mut first = Scene::new();
            first.push(DrawCommand::Text(text.clone()));
            let before = renderer.stats.bytes_uploaded;
            let suspended = page == 3;
            if suspended {
                renderer.resize(0, 0, 1.0);
            }
            assert!(matches!(
                renderer.render_scene_with_acquire(&first, |_| {
                    assert!(!suspended, "suspended renderer must not acquire a surface");
                    outcome
                }),
                SurfaceAction::Skip | SurfaceAction::Reconfigure
            ));
            assert_eq!(
                renderer.stats.bytes_uploaded - before,
                4,
                "one-shot upload must reach GPU even when acquisition skips"
            );
            assert!(
                renderer
                    .atlas_pages
                    .get(GlyphFormat::Alpha8, page as u32)
                    .is_some()
            );
            text.uploads.clear(); // The application atlas hits on the next frame.
            let mut second = Scene::new();
            second.push(DrawCommand::Text(text));
            if suspended {
                renderer.resize(64, 64, 1.0);
            }
            let action = renderer.render_scene(&second);
            assert!(
                matches!(action, SurfaceAction::Rendered | SurfaceAction::Reconfigure),
                "real surface did not recover: {action:?}"
            );
            assert_eq!(renderer.stats.atlas_hit_rate, 100.0);
            assert_eq!(renderer.stats.glyph_count, 1);
            // Read real GPU atlas texels after recovery, not just upload counters.
            let readback = renderer.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("glyph recovery readback"),
                size: 512,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let texture = &renderer
                .atlas_pages
                .get(GlyphFormat::Alpha8, page as u32)
                .unwrap()
                .texture;
            let mut encoder = renderer.device.create_command_encoder(&Default::default());
            encoder.copy_texture_to_buffer(
                texture.as_image_copy(),
                wgpu::TexelCopyBufferInfo {
                    buffer: &readback,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(256),
                        rows_per_image: Some(2),
                    },
                },
                wgpu::Extent3d {
                    width: 2,
                    height: 2,
                    depth_or_array_layers: 1,
                },
            );
            renderer.queue.submit([encoder.finish()]);
            let (tx, rx) = std::sync::mpsc::channel();
            readback
                .slice(..)
                .map_async(wgpu::MapMode::Read, move |result| {
                    tx.send(result).unwrap();
                });
            renderer
                .device
                .poll(wgpu::PollType::wait_indefinitely())
                .unwrap();
            rx.recv().unwrap().unwrap();
            let bytes = readback.slice(..).get_mapped_range();
            assert_eq!(&bytes[0..2], &[255, 255]);
            assert_eq!(&bytes[256..258], &[255, 255]);
        }
    }
}
