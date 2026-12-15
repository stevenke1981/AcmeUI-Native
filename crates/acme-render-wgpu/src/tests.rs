//! Unit tests for the renderer's pure helpers, surface state machine,
//! layer batching, validation escalation, and offscreen GPU/WARP pixel parity.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use acmeui_core::{
    ATLAS_MAX_PAGES, ATLAS_PAGE_EDGE, Color, DrawCommand, GlyphDraw,
    GlyphFormat as SceneGlyphFormat, ImageFit, ImageKey, ImagePrimitive, LayerParams, Point,
    QuadPrimitive, Rect, Rgba8Image, Scene, SceneError, TextPrimitive,
};

use crate::atlas_pages::{AtlasPages, UploadReject};
use crate::batch::{
    BatchPipeline, CompileError, MAX_GPU_LAYERS, RenderOp, compile_scene, try_compile_ops,
};
use crate::draws::{DrawBatchDesc, push_text_batch, scissor};
use crate::golden::max_pixel_diff;
use crate::images::{
    IMAGE_TEXTURE_FORMAT, ImageResource, ImageUploadError, ImageUploadLayout, collect_scene_images,
    create_image_resource, retain_live_image_resources, validate_image_upload,
};
use crate::instances::{
    GlyphInstance, Instance, image_primitive_to_instance, normalize_color, normalize_scale,
    text_primitive_glyphs,
};
use crate::pipelines::{
    LAYER_TEXTURE_FORMAT, LayerTarget, build_render_resources, ensure_layer_targets,
    resize_layer_targets,
};
use crate::renderer::{extract_frame_draws, linearized_clear_color, record_scene_passes};
use crate::surface::{
    ADAPTER_FALLBACK_ORDER, AcquireOutcome, CONSECUTIVE_VALIDATION_ERROR_LIMIT, GPU_TEST_LOCK,
    MAX_IGPU_NON_SAMPLER_BINDINGS, build_surface_configuration, complete_recovery_state,
    create_instance, finish_healthy_frame, handle_uncaptured_error, igpu_safe_limits,
    is_device_lost, register_device_error_handlers, request_adapter_with_fallback,
    request_device_with_igpu_limits, reset_validation_streak, resolve_surface_action,
    select_alpha_mode, select_present_mode, select_surface_format,
};
use crate::uploads::{scene_bytes_per_pixel, validate_scene_upload};
use crate::{Frame, Quad, SurfaceAction, SurfaceStatus};

fn test_image(revision: u64, width: u32, height: u32) -> Rgba8Image {
    Rgba8Image::new(
        ImageKey::new(1),
        revision,
        width,
        height,
        vec![255; width as usize * height as usize * 4],
    )
    .unwrap()
}

#[test]
fn same_key_revisions_are_distinct_resources_within_one_scene() {
    let mut scene = Scene::new();
    for revision in [10, 11] {
        scene.push(DrawCommand::Image(ImagePrimitive::contain(
            test_image(revision, 2, 2),
            acmeui_core::Rect::new(0.0, 0.0, 10.0, 10.0),
        )));
    }

    let images = collect_scene_images(&scene);
    assert_eq!(images.len(), 2);
    assert!(images.contains_key(&(ImageKey::new(1), 10)));
    assert!(images.contains_key(&(ImageKey::new(1), 11)));
}

#[test]
fn image_resource_retention_is_bounded_to_live_scene_keys() {
    let mut resources = HashMap::from([
        ((ImageKey::new(1), 1), "old"),
        ((ImageKey::new(1), 2), "current"),
        ((ImageKey::new(2), 1), "removed"),
    ]);
    let live = HashSet::from([(ImageKey::new(1), 2)]);
    retain_live_image_resources(&mut resources, &live);

    assert_eq!(resources.len(), 1);
    assert_eq!(resources[&(ImageKey::new(1), 2)], "current");
}

#[test]
fn image_upload_layout_rejects_device_limit_and_row_pitch_overflow() {
    assert_eq!(
        validate_image_upload(4097, 10, 4096),
        Err(ImageUploadError::ExceedsMaxDimension {
            width: 4097,
            height: 10,
            max: 4096,
        })
    );
    assert_eq!(
        validate_image_upload(u32::MAX, 1, u32::MAX),
        Err(ImageUploadError::RowPitchOverflow)
    );
    assert_eq!(
        validate_image_upload(1920, 1080, 8192),
        Ok(ImageUploadLayout {
            bytes_per_row: 7680,
        })
    );
}

#[test]
fn image_instance_uses_contained_rect_and_rgba_mode() {
    let primitive = ImagePrimitive::contain(
        test_image(0, 2, 1),
        acmeui_core::Rect::new(0.0, 0.0, 100.0, 100.0),
    );
    let instance = image_primitive_to_instance(&primitive, None, 2.0, 800, 600);
    assert_eq!(instance.rect, [0.0, 50.0, 200.0, 100.0]);
    assert_eq!(instance.uv, [0.0, 0.0, 1.0, 1.0]);
    assert_eq!(instance.viewport_mode, [800.0, 600.0, 1.0, 0.0]);
    assert_eq!(instance.clip, [0.0, 0.0, 800.0, 600.0]);
}

#[test]
fn solid_quad_defaults_are_valid() {
    let q = Quad::solid([1.0, 2.0, 3.0, 4.0], [1.0, 0.0, 0.0, 1.0]);
    assert_eq!(q.border_width, 0.0);
}
#[test]
fn empty_frame_has_opaque_clear() {
    assert_eq!(Frame::default().clear[3], 1.0);
}

#[test]
fn scissor_intersects_the_physical_viewport() {
    assert_eq!(
        scissor([-5.0, 4.0, 20.0, 10.0], 2.0, 100, 100),
        Some([0, 8, 30, 20])
    );
    assert_eq!(
        scissor([0.25, 1.5, 10.75, 20.125], 2.0, 100, 100),
        Some([0, 3, 22, 41])
    );
    assert_eq!(scissor([200.0, 0.0, 10.0, 10.0], 1.0, 100, 100), None);
    assert_eq!(scissor([10.0, 10.0, 0.0, 10.0], 1.0, 100, 100), None);
    assert_eq!(scissor([0.2, 0.2, 0.0, 0.5], 1.0, 100, 100), None);
    assert_eq!(scissor([0.3, 0.3, -0.1, 0.1], 1.0, 100, 100), None);
    assert_eq!(scissor([f32::NAN, 0.0, 10.0, 10.0], 1.0, 100, 100), None);
}

#[test]
fn device_lost_action_is_distinct() {
    assert_ne!(SurfaceAction::DeviceLost, SurfaceAction::Exit);
    assert_ne!(SurfaceAction::DeviceLost, SurfaceAction::Reconfigure);
}

#[test]
fn resolve_surface_action_covers_all_transitions() {
    use AcquireOutcome::*;
    let outcomes = [
        Success,
        Suboptimal,
        OutdatedOrLost,
        TimeoutOrOccluded,
        Validation,
    ];

    // Suspended always wins → Skip, regardless of device_lost or acquire.
    for &acquire in &outcomes {
        for &device_lost in &[false, true] {
            assert_eq!(
                resolve_surface_action(true, device_lost, acquire),
                SurfaceAction::Skip,
                "suspended must Skip (device_lost={device_lost}, acquire={acquire:?})"
            );
        }
    }

    // Not suspended, device_lost → DeviceLost, regardless of acquire.
    for &acquire in &outcomes {
        assert_eq!(
            resolve_surface_action(false, true, acquire),
            SurfaceAction::DeviceLost,
            "device_lost must map to DeviceLost (acquire={acquire:?})"
        );
    }

    // Not suspended, not device_lost → depends on acquire outcome.
    assert_eq!(
        resolve_surface_action(false, false, Success),
        SurfaceAction::Rendered
    );
    assert_eq!(
        resolve_surface_action(false, false, Suboptimal),
        SurfaceAction::Rendered
    );
    assert_eq!(
        resolve_surface_action(false, false, OutdatedOrLost),
        SurfaceAction::Reconfigure
    );
    assert_eq!(
        resolve_surface_action(false, false, TimeoutOrOccluded),
        SurfaceAction::Skip
    );
    assert_eq!(
        resolve_surface_action(false, false, Validation),
        SurfaceAction::Skip
    );
}

#[test]
fn recovery_resets_pure_state_and_bumps_epoch() {
    // Mimic post-device-loss state: device_lost=true, validation_streak=3, status=Recovering.
    let device_lost = AtomicBool::new(true);
    let validation_streak = AtomicU32::new(3);
    let mut status = SurfaceStatus::Recovering;
    let mut gpu_epoch = 7u64;
    complete_recovery_state(
        &device_lost,
        &validation_streak,
        &mut status,
        &mut gpu_epoch,
    );
    assert!(
        !is_device_lost(&device_lost),
        "device_lost must clear after recovery"
    );
    assert_eq!(
        validation_streak.load(Ordering::Acquire),
        0,
        "validation streak must clear after recovery"
    );
    assert_eq!(status, SurfaceStatus::Ready, "status must return to Ready");
    assert_eq!(gpu_epoch, 8, "gpu_epoch must increment by one");
}

#[test]
fn device_lost_flag_maps_to_device_lost_action() {
    let flag = AtomicBool::new(false);
    assert_eq!(
        resolve_surface_action(false, is_device_lost(&flag), AcquireOutcome::Success),
        SurfaceAction::Rendered
    );
    flag.store(true, Ordering::Release);
    assert_eq!(
        resolve_surface_action(false, is_device_lost(&flag), AcquireOutcome::Success),
        SurfaceAction::DeviceLost
    );
}

#[test]
#[ignore = "requires real GPU adapter; run with cargo test -p acmeui-render-wgpu -- --ignored"]
fn device_recovery_smoke_ignored() {
    let _gpu_guard = GPU_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // Adapter + device + handler registration only (no window / surface).
    let instance = create_instance();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
    }));
    let Ok(adapter) = adapter else {
        return;
    };
    let Ok((device, _queue)) = pollster::block_on(request_device_with_igpu_limits(&adapter)) else {
        return;
    };
    let flag = Arc::new(AtomicBool::new(false));
    let streak = Arc::new(AtomicU32::new(0));
    register_device_error_handlers(&device, &flag, &streak);
    assert!(!is_device_lost(&flag));
    assert_eq!(streak.load(Ordering::Acquire), 0);
}

#[test]
fn invalid_scale_and_color_are_normalized() {
    assert_eq!(normalize_scale(f32::NAN), 1.0);
    assert_eq!(
        normalize_color([f32::NAN, -1.0, 2.0, 0.5]),
        [0.0, 0.0, 1.0, 0.5]
    );
}

fn scene_glyph(page: u32, x: f32) -> acmeui_core::GlyphDraw {
    acmeui_core::GlyphDraw {
        x,
        y: 0.0,
        width: 4.0,
        height: 4.0,
        atlas_x: 8,
        atlas_y: 16,
        atlas_page: page,
        format: SceneGlyphFormat::Alpha8,
    }
}

/// Alpha text primitive whose glyph `i` sits on `pages[i]` at x = `i`.
fn text_with_pages(pages: &[u32]) -> acmeui_core::TextPrimitive {
    acmeui_core::TextPrimitive {
        origin: acmeui_core::Point::new(0.0, 0.0),
        color: acmeui_core::Color::rgba(1.0, 1.0, 1.0, 1.0),
        glyphs: pages
            .iter()
            .enumerate()
            .map(|(index, &page)| scene_glyph(page, index as f32))
            .collect(),
        uploads: Vec::new(),
    }
}

fn scene_upload(page: u32, format: SceneGlyphFormat, origin: [u32; 2]) -> acmeui_core::AtlasUpload {
    let bpp = scene_bytes_per_pixel(format);
    acmeui_core::AtlasUpload {
        page,
        origin,
        size: [2, 2],
        format,
        pixels: vec![0; 4 * bpp],
    }
}

#[test]
fn text_glyphs_carry_their_atlas_page() {
    let prim = text_with_pages(&[0, 0, 1, 1, 0]);
    let glyphs = text_primitive_glyphs(&prim, SceneGlyphFormat::Alpha8, None, 1.0, 800, 600);
    let pages: Vec<u32> = glyphs.iter().map(|(page, _)| *page).collect();
    assert_eq!(pages, vec![0, 0, 1, 1, 0]);
}

#[test]
fn text_glyph_uv_is_normalized_by_page_edge() {
    let mut prim = text_with_pages(&[0]);
    prim.glyphs[0].atlas_x = 1024;
    prim.glyphs[0].atlas_y = 512;
    let glyphs = text_primitive_glyphs(&prim, SceneGlyphFormat::Alpha8, None, 1.0, 800, 600);
    let uv = glyphs[0].1.uv;
    let edge = ATLAS_PAGE_EDGE as f32;
    assert_eq!(uv, [1024.0 / edge, 512.0 / edge, 4.0 / edge, 4.0 / edge]);
}

#[test]
fn text_glyph_with_out_of_range_page_is_skipped() {
    let prim = text_with_pages(&[0, ATLAS_MAX_PAGES, 1, u32::MAX]);
    let glyphs = text_primitive_glyphs(&prim, SceneGlyphFormat::Alpha8, None, 1.0, 800, 600);
    let pages: Vec<u32> = glyphs.iter().map(|(page, _)| *page).collect();
    assert_eq!(pages, vec![0, 1]);
    let xs: Vec<f32> = glyphs.iter().map(|(_, glyph)| glyph.rect[0]).collect();
    assert_eq!(xs, vec![0.0, 2.0]);
}

#[test]
fn text_batch_splits_into_per_page_runs_in_painter_order() {
    let prim = text_with_pages(&[0, 0, 1, 1, 0]);
    let glyphs = text_primitive_glyphs(&prim, SceneGlyphFormat::Alpha8, None, 1.0, 800, 600);
    let mut instances = Vec::new();
    let mut draws = Vec::new();
    push_text_batch(
        glyphs,
        SceneGlyphFormat::Alpha8,
        None,
        &mut instances,
        &mut draws,
    );

    let runs: Vec<(u32, u32, u32)> = draws
        .iter()
        .filter_map(|draw| match draw {
            DrawBatchDesc::Glyph(run) => Some((run.page, run.start, run.count)),
            _ => None,
        })
        .collect();
    assert_eq!(runs, vec![(0, 0, 2), (1, 2, 2), (0, 4, 1)]);
    assert_eq!(draws.len(), 3, "one draw per page run");
    let xs: Vec<f32> = instances.iter().map(|glyph| glyph.rect[0]).collect();
    assert_eq!(xs, vec![0.0, 1.0, 2.0, 3.0, 4.0], "painter order kept");
}

#[test]
fn text_batch_with_no_glyphs_emits_no_draws() {
    let mut instances = Vec::new();
    let mut draws = Vec::new();
    push_text_batch(
        Vec::new(),
        SceneGlyphFormat::Rgba8,
        None,
        &mut instances,
        &mut draws,
    );
    assert!(instances.is_empty());
    assert!(draws.is_empty());
}

#[test]
fn scene_upload_key_distinguishes_page_and_format_for_the_same_rect() {
    let uploads = [
        scene_upload(0, SceneGlyphFormat::Alpha8, [2, 3]),
        scene_upload(1, SceneGlyphFormat::Alpha8, [2, 3]),
        scene_upload(0, SceneGlyphFormat::Rgba8, [2, 3]),
    ];
    let keys: HashSet<_> = uploads
        .iter()
        .map(|upload| validate_scene_upload(upload).expect("valid upload"))
        .collect();
    assert_eq!(
        keys.len(),
        3,
        "same x,y,w,h on other page/format is distinct"
    );
}

#[test]
fn scene_upload_validation_rejects_out_of_range_page() {
    let upload = scene_upload(ATLAS_MAX_PAGES, SceneGlyphFormat::Alpha8, [0, 0]);
    assert_eq!(
        validate_scene_upload(&upload),
        Err(UploadReject::PageOutOfRange)
    );
    let last = scene_upload(ATLAS_MAX_PAGES - 1, SceneGlyphFormat::Alpha8, [0, 0]);
    assert!(validate_scene_upload(&last).is_ok());
}

#[test]
fn adapter_fallback_order_prioritizes_discrete_igpu_any_and_software() {
    assert_eq!(
        ADAPTER_FALLBACK_ORDER,
        [
            (wgpu::PowerPreference::HighPerformance, false),
            (wgpu::PowerPreference::LowPower, false),
            (wgpu::PowerPreference::None, false),
            (wgpu::PowerPreference::None, true),
        ]
    );
}

#[test]
fn igpu_safe_limits_caps_non_sampler_bindings_and_inherits_resolution_and_alignment() {
    let adapter_limits = wgpu::Limits {
        max_texture_dimension_2d: 16384,
        min_uniform_buffer_offset_alignment: 32,
        max_non_sampler_bindings: 1_000_000,
        ..Default::default()
    };

    let safe = igpu_safe_limits(&adapter_limits);
    assert_eq!(safe.max_texture_dimension_2d, 16384);
    assert_eq!(safe.min_uniform_buffer_offset_alignment, 32);
    assert_eq!(safe.max_non_sampler_bindings, MAX_IGPU_NON_SAMPLER_BINDINGS);
    assert_eq!(safe.max_non_sampler_bindings, 4096);

    // If an adapter supports fewer than 4096 non-sampler bindings, never exceed it.
    let constrained = wgpu::Limits {
        max_non_sampler_bindings: 512,
        ..adapter_limits
    };
    assert_eq!(igpu_safe_limits(&constrained).max_non_sampler_bindings, 512);
}

#[test]
fn surface_format_selection_prefers_non_srgb_and_falls_back_to_srgb_when_unsupported() {
    assert_eq!(IMAGE_TEXTURE_FORMAT, wgpu::TextureFormat::Rgba8Unorm);
    assert_eq!(LAYER_TEXTURE_FORMAT, wgpu::TextureFormat::Rgba8Unorm);

    // 1. Preferred non-sRGB variant present in caps.
    assert_eq!(
        select_surface_format(&[
            wgpu::TextureFormat::Bgra8UnormSrgb,
            wgpu::TextureFormat::Bgra8Unorm,
            wgpu::TextureFormat::Rgba8Unorm,
        ]),
        Some(wgpu::TextureFormat::Bgra8Unorm)
    );

    // 2. Preferred format has no matching non-sRGB variant, but another non-sRGB exists.
    assert_eq!(
        select_surface_format(&[
            wgpu::TextureFormat::Bgra8UnormSrgb,
            wgpu::TextureFormat::Rgba8Unorm,
        ]),
        Some(wgpu::TextureFormat::Rgba8Unorm)
    );

    // 3. Strict sRGB-only surface falls back to caps.formats[0] instead of forcing invalid unorm.
    assert_eq!(
        select_surface_format(&[
            wgpu::TextureFormat::Bgra8UnormSrgb,
            wgpu::TextureFormat::Rgba8UnormSrgb,
        ]),
        Some(wgpu::TextureFormat::Bgra8UnormSrgb)
    );

    // 4. HDR / float formats do not shadow 8-bit UNORM or 8-bit sRGB surface formats.
    assert_eq!(
        select_surface_format(&[
            wgpu::TextureFormat::Rgba16Float,
            wgpu::TextureFormat::Bgra8Unorm,
            wgpu::TextureFormat::Bgra8UnormSrgb,
        ]),
        Some(wgpu::TextureFormat::Bgra8Unorm)
    );
    assert_eq!(
        select_surface_format(&[
            wgpu::TextureFormat::Rgba16Float,
            wgpu::TextureFormat::Bgra8UnormSrgb,
        ]),
        Some(wgpu::TextureFormat::Bgra8UnormSrgb)
    );

    // 5. Empty capability list returns None.
    assert_eq!(select_surface_format(&[]), None);
}

#[test]
fn surface_alpha_and_present_modes_validate_against_capabilities() {
    assert_eq!(
        select_alpha_mode(&[
            wgpu::CompositeAlphaMode::Inherit,
            wgpu::CompositeAlphaMode::Opaque,
        ]),
        Some(wgpu::CompositeAlphaMode::Opaque)
    );
    assert_eq!(
        select_alpha_mode(&[
            wgpu::CompositeAlphaMode::PreMultiplied,
            wgpu::CompositeAlphaMode::Auto,
        ]),
        Some(wgpu::CompositeAlphaMode::Auto)
    );
    assert_eq!(
        select_alpha_mode(&[wgpu::CompositeAlphaMode::Inherit]),
        Some(wgpu::CompositeAlphaMode::Inherit)
    );
    assert_eq!(select_alpha_mode(&[]), None);

    assert_eq!(
        select_present_mode(&[wgpu::PresentMode::Immediate, wgpu::PresentMode::Fifo]),
        Some(wgpu::PresentMode::Fifo)
    );
    assert_eq!(
        select_present_mode(&[wgpu::PresentMode::Mailbox]),
        Some(wgpu::PresentMode::Mailbox)
    );
    assert_eq!(select_present_mode(&[]), None);

    let caps = wgpu::SurfaceCapabilities {
        formats: vec![wgpu::TextureFormat::Rgba8UnormSrgb],
        present_modes: vec![wgpu::PresentMode::Mailbox],
        alpha_modes: vec![wgpu::CompositeAlphaMode::Inherit],
        usages: wgpu::TextureUsages::RENDER_ATTACHMENT,
    };
    let config = build_surface_configuration(&caps, 0, 600).expect("valid caps");
    assert_eq!(config.format, wgpu::TextureFormat::Rgba8UnormSrgb);
    assert_eq!(config.present_mode, wgpu::PresentMode::Mailbox);
    assert_eq!(config.alpha_mode, wgpu::CompositeAlphaMode::Inherit);
    assert_eq!((config.width, config.height), (1, 600));
    assert!(config.view_formats.is_empty());
}

fn dummy_validation_error(msg: &str) -> wgpu::Error {
    wgpu::Error::Validation {
        source: Box::new(std::io::Error::other(msg)),
        description: msg.to_string(),
    }
}

#[test]
fn validation_errors_escalate_only_on_third_consecutive_and_reset_on_healthy_frame() {
    assert_eq!(CONSECUTIVE_VALIDATION_ERROR_LIMIT, 3);
    let lost = AtomicBool::new(false);
    let streak = AtomicU32::new(0);

    // 2 consecutive validation errors do NOT trigger device lost.
    handle_uncaptured_error(&dummy_validation_error("v1"), &lost, &streak);
    assert!(!is_device_lost(&lost));
    assert_eq!(streak.load(Ordering::Acquire), 1);

    handle_uncaptured_error(&dummy_validation_error("v2"), &lost, &streak);
    assert!(!is_device_lost(&lost));
    assert_eq!(streak.load(Ordering::Acquire), 2);

    // If a new validation error occurs during a frame, finish_healthy_frame preserves the streak.
    let before = streak.load(Ordering::Acquire);
    handle_uncaptured_error(&dummy_validation_error("v2b"), &lost, &streak);
    assert!(
        is_device_lost(&lost),
        "3rd consecutive error triggers device lost"
    );
    assert_eq!(streak.load(Ordering::Acquire), 3);
    finish_healthy_frame(&lost, &streak, before);
    assert!(is_device_lost(&lost));
    assert_eq!(streak.load(Ordering::Acquire), 3);

    // Resetting clears the streak and allows 2 more errors without device lost.
    lost.store(false, Ordering::Release);
    reset_validation_streak(&streak);
    assert_eq!(streak.load(Ordering::Acquire), 0);

    handle_uncaptured_error(&dummy_validation_error("v3"), &lost, &streak);
    handle_uncaptured_error(&dummy_validation_error("v4"), &lost, &streak);
    assert!(!is_device_lost(&lost));
    assert_eq!(streak.load(Ordering::Acquire), 2);

    // A healthy frame with no new validation errors resets the streak back to 0.
    let streak_before_healthy = streak.load(Ordering::Acquire);
    finish_healthy_frame(&lost, &streak, streak_before_healthy);
    assert_eq!(streak.load(Ordering::Acquire), 0);
    assert!(!is_device_lost(&lost));

    // So two more errors after a healthy frame still do not trigger device lost.
    handle_uncaptured_error(&dummy_validation_error("v5"), &lost, &streak);
    handle_uncaptured_error(&dummy_validation_error("v6"), &lost, &streak);
    assert!(!is_device_lost(&lost));

    // 3rd consecutive triggers it.
    handle_uncaptured_error(&dummy_validation_error("v7"), &lost, &streak);
    assert!(is_device_lost(&lost));
}

#[test]
fn oom_and_internal_errors_mark_device_lost_immediately() {
    for err in [
        wgpu::Error::OutOfMemory {
            source: Box::new(std::io::Error::other("oom")),
        },
        wgpu::Error::Internal {
            source: Box::new(std::io::Error::other("internal")),
            description: "internal".to_string(),
        },
    ] {
        let lost = AtomicBool::new(false);
        let streak = AtomicU32::new(0);
        handle_uncaptured_error(&err, &lost, &streak);
        assert!(is_device_lost(&lost));
    }
}

fn solid_quad(rect: [f32; 4], color: Color) -> DrawCommand {
    DrawCommand::Quad(QuadPrimitive {
        rect: Rect::new(rect[0], rect[1], rect[2], rect[3]),
        color,
        radius: 0.0,
        border_width: 0.0,
        border_color: Color::TRANSPARENT,
    })
}

#[test]
fn compile_ops_handles_layers_clips_spanning_layers_and_enforces_max_depth() {
    let mut scene = Scene::new();
    scene.push(DrawCommand::BeginLayer(LayerParams { opacity: 1.5 }));
    scene.push(solid_quad(
        [0.0, 0.0, 10.0, 10.0],
        Color::rgba(1.0, 0.0, 0.0, 1.0),
    ));
    scene.push(DrawCommand::PushClip(Rect::new(2.0, 2.0, 8.0, 8.0)));
    scene.push(solid_quad(
        [0.0, 0.0, 10.0, 10.0],
        Color::rgba(0.0, 1.0, 0.0, 1.0),
    ));
    scene.push(DrawCommand::EndLayer);
    scene.push(solid_quad(
        [0.0, 0.0, 10.0, 10.0],
        Color::rgba(0.0, 0.0, 1.0, 1.0),
    ));
    scene.push(DrawCommand::PopClip);

    let ops = try_compile_ops(&scene).expect("valid clip-spanning layer scene");
    assert_eq!(ops.len(), 5);
    assert_eq!(ops[0], RenderOp::BeginLayer { opacity: 1.0 });
    assert!(matches!(ops[1], RenderOp::Draw(ref b) if b.clip.is_none() && b.layer == 1));
    assert!(matches!(
        ops[2],
        RenderOp::Draw(ref b) if b.clip == Some([2.0, 2.0, 8.0, 8.0]) && b.layer == 1
    ));
    assert_eq!(ops[3], RenderOp::EndLayer);
    assert!(matches!(
        ops[4],
        RenderOp::Draw(ref b) if b.clip == Some([2.0, 2.0, 8.0, 8.0]) && b.layer == 0
    ));

    // Legacy compile_scene preserves exact batch count and order without layer ops.
    let batches = compile_scene(&scene);
    assert_eq!(batches.len(), 3);
    assert_eq!(batches[0].pipeline, BatchPipeline::Quad);

    // Non-finite / negative opacity clamps cleanly to 0.0.
    let mut nan_layer = Scene::new();
    nan_layer.push(DrawCommand::BeginLayer(LayerParams { opacity: f32::NAN }));
    nan_layer.push(DrawCommand::EndLayer);
    let nan_ops = try_compile_ops(&nan_layer).unwrap();
    assert_eq!(nan_ops[0], RenderOp::BeginLayer { opacity: 0.0 });

    // Exactly MAX_GPU_LAYERS (16) is allowed; 17 fails with LayerLimitExceeded.
    let mut max_ok = Scene::new();
    for _ in 0..MAX_GPU_LAYERS {
        max_ok.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
    }
    for _ in 0..MAX_GPU_LAYERS {
        max_ok.push(DrawCommand::EndLayer);
    }
    assert!(try_compile_ops(&max_ok).is_ok());

    let mut too_deep = Scene::new();
    for _ in 0..=MAX_GPU_LAYERS {
        too_deep.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
    }
    for _ in 0..=MAX_GPU_LAYERS {
        too_deep.push(DrawCommand::EndLayer);
    }
    assert_eq!(
        try_compile_ops(&too_deep),
        Err(CompileError::LayerLimitExceeded {
            depth: MAX_GPU_LAYERS + 1,
            max: MAX_GPU_LAYERS,
        })
    );

    let mut unbalanced = Scene::new();
    unbalanced.push(DrawCommand::EndLayer);
    assert_eq!(
        try_compile_ops(&unbalanced),
        Err(CompileError::Scene(SceneError::LayerUnderflow))
    );
}

#[test]
fn extract_frame_draws_reuses_sibling_layer_slots_and_tracks_counts() {
    let mut scene = Scene::new();
    // Sibling 1 (depth 1 -> slot 0)
    scene.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
    scene.push(solid_quad(
        [0.0, 0.0, 10.0, 10.0],
        Color::rgba(1.0, 0.0, 0.0, 1.0),
    ));
    scene.push(DrawCommand::EndLayer);
    // Sibling 2 (depth 1 -> slot 0, nested -> slot 1)
    scene.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.75 }));
    scene.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.25 }));
    scene.push(solid_quad(
        [0.0, 0.0, 10.0, 10.0],
        Color::rgba(0.0, 1.0, 0.0, 1.0),
    ));
    scene.push(DrawCommand::EndLayer);
    scene.push(DrawCommand::EndLayer);

    let ops = try_compile_ops(&scene).unwrap();
    let extracted = extract_frame_draws(&scene, &ops, 1.0, 64, 64);
    assert_eq!(extracted.max_layer_depth, 2);
    assert_eq!(extracted.layer_blit_count, 3);
    assert_eq!(extracted.quads.len(), 2);
    assert_eq!(extracted.glyphs.len(), 3);
    assert!(extracted.glyphs.iter().all(|g| g.viewport_mode[2] == 2.0));

    let end_layers: Vec<(usize, f32)> = extracted
        .draw_batches
        .iter()
        .filter_map(|d| match d {
            DrawBatchDesc::EndLayer(comp) => Some((comp.layer_index, comp.opacity)),
            _ => None,
        })
        .collect();
    assert_eq!(end_layers, vec![(0, 0.5), (1, 0.25), (0, 0.75)]);
}

#[test]
fn linearized_clear_color_converts_srgb_targets_only() {
    let gray = Color::rgba(0.5, 0.5, 0.5, 1.0);
    let non_srgb = linearized_clear_color(gray, false);
    assert!((non_srgb.r - 0.5).abs() < 1e-6);
    assert!((non_srgb.a - 1.0).abs() < 1e-6);

    let srgb = linearized_clear_color(gray, true);
    assert!((srgb.r - 0.21404114).abs() < 1e-5);
    assert!((srgb.a - 1.0).abs() < 1e-6);
}

fn align_to_256(bytes_per_row: u32) -> u32 {
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    bytes_per_row.div_ceil(align) * align
}

struct OffscreenTestHarness {
    adapter_label: String,
    device: wgpu::Device,
    queue: wgpu::Queue,
    target_format: wgpu::TextureFormat,
    resources: crate::pipelines::RenderResources,
    atlas_pages: AtlasPages,
    images: HashMap<crate::images::ImageResourceKey, ImageResource>,
    layer_targets: Vec<LayerTarget>,
    quad_buffer: wgpu::Buffer,
    glyph_buffer: wgpu::Buffer,
    /// Kept across renders, like the renderer's mask, to exercise reuse.
    mesh_resources: Option<crate::mesh::MeshResources>,
}

impl OffscreenTestHarness {
    fn new(force_warp: bool, target_format: wgpu::TextureFormat) -> Option<Self> {
        let instance = create_instance();
        let adapter = if force_warp {
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::None,
                force_fallback_adapter: true,
                compatible_surface: None,
            }))
            .ok()?
        } else {
            pollster::block_on(request_adapter_with_fallback(&instance, None)).ok()?
        };
        let info = adapter.get_info();
        let adapter_label = format!("{} ({:?}, {:?})", info.name, info.backend, info.device_type);
        let (device, queue) = pollster::block_on(request_device_with_igpu_limits(&adapter)).ok()?;
        let resources = build_render_resources(&device, target_format);
        let quad_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("offscreen test quad buffer"),
            size: 64 * std::mem::size_of::<Instance>() as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::VERTEX,
            mapped_at_creation: false,
        });
        let glyph_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("offscreen test glyph buffer"),
            size: 64 * std::mem::size_of::<GlyphInstance>() as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::VERTEX,
            mapped_at_creation: false,
        });
        Some(Self {
            adapter_label,
            device,
            queue,
            target_format,
            resources,
            atlas_pages: AtlasPages::default(),
            images: HashMap::new(),
            layer_targets: Vec::new(),
            quad_buffer,
            glyph_buffer,
            mesh_resources: None,
        })
    }

    fn render_and_readback(
        &mut self,
        scene: &Scene,
        width: u32,
        height: u32,
        scale: f32,
    ) -> Vec<u8> {
        let ops = try_compile_ops(scene).expect("valid scene");
        // Upload any atlas regions and images referenced by the scene.
        for cmd in scene.commands() {
            if let DrawCommand::Text(prim) = cmd {
                for upload in &prim.uploads {
                    validate_scene_upload(upload).expect("valid upload");
                    let bpp = scene_bytes_per_pixel(upload.format) as u32;
                    let page = self.atlas_pages.ensure(
                        &self.device,
                        &self.resources.texture_layout,
                        &self.resources.image_sampler,
                        upload.format,
                        upload.page,
                    );
                    self.queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: &page.texture,
                            mip_level: 0,
                            origin: wgpu::Origin3d {
                                x: upload.origin[0],
                                y: upload.origin[1],
                                z: 0,
                            },
                            aspect: wgpu::TextureAspect::All,
                        },
                        &upload.pixels,
                        wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(upload.size[0] * bpp),
                            rows_per_image: Some(upload.size[1]),
                        },
                        wgpu::Extent3d {
                            width: upload.size[0],
                            height: upload.size[1],
                            depth_or_array_layers: 1,
                        },
                    );
                }
            }
        }
        let max_dim = self.device.limits().max_texture_dimension_2d;
        for (key, image) in collect_scene_images(scene) {
            if !self.images.contains_key(&key) {
                let layout = validate_image_upload(image.width(), image.height(), max_dim).unwrap();
                let res = create_image_resource(
                    &self.device,
                    &self.queue,
                    &self.resources.texture_layout,
                    &self.resources.image_sampler,
                    image.clone(),
                    layout,
                );
                self.images.insert(key, res);
            }
        }

        let mut extracted = extract_frame_draws(scene, &ops, scale, width, height);
        if let Some(mask) = crate::mesh::MeshResources::prepare(
            &mut self.mesh_resources,
            &self.device,
            &self.queue,
            &self.resources.texture_layout,
            &self.resources.image_sampler,
            &extracted.meshes,
        ) {
            crate::mesh::normalize_uvs(&mut extracted.glyphs, &extracted.draw_batches, mask);
        }
        if !extracted.quads.is_empty() {
            let needed = (extracted.quads.len() * std::mem::size_of::<Instance>()) as u64;
            if needed > self.quad_buffer.size() {
                self.quad_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("offscreen test quad buffer"),
                    size: needed,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::VERTEX,
                    mapped_at_creation: false,
                });
            }
            self.queue
                .write_buffer(&self.quad_buffer, 0, bytemuck::cast_slice(&extracted.quads));
        }
        if !extracted.glyphs.is_empty() {
            let needed = (extracted.glyphs.len() * std::mem::size_of::<GlyphInstance>()) as u64;
            if needed > self.glyph_buffer.size() {
                self.glyph_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("offscreen test glyph buffer"),
                    size: needed,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::VERTEX,
                    mapped_at_creation: false,
                });
            }
            self.queue.write_buffer(
                &self.glyph_buffer,
                0,
                bytemuck::cast_slice(&extracted.glyphs),
            );
        }

        for draw in &extracted.draw_batches {
            if let DrawBatchDesc::Glyph(run) = draw {
                self.atlas_pages.ensure(
                    &self.device,
                    &self.resources.texture_layout,
                    &self.resources.image_sampler,
                    run.format,
                    run.page,
                );
            }
        }
        ensure_layer_targets(
            &self.device,
            &self.resources.texture_layout,
            &self.resources.image_sampler,
            &mut self.layer_targets,
            extracted.max_layer_depth,
            width,
            height,
        );

        let target_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen readback target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.target_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let target_view = target_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("offscreen test frame"),
            });
        let clear_color = linearized_clear_color(scene.clear, self.target_format.is_srgb());
        record_scene_passes(
            &mut encoder,
            &target_view,
            clear_color,
            &self.resources.surface_pipelines,
            &self.resources.offscreen_pipelines,
            &self.layer_targets,
            &self.atlas_pages,
            &self.images,
            &self.quad_buffer,
            &self.glyph_buffer,
            self.mesh_resources.as_ref(),
            &extracted.draw_batches,
            width,
            height,
            scale,
        );

        let padded_row = align_to_256(width * 4);
        let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("offscreen pixel readback"),
            size: u64::from(padded_row) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            target_texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit([encoder.finish()]);

        let (tx, rx) = std::sync::mpsc::channel();
        readback
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |res| tx.send(res).unwrap());
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
        rx.recv().unwrap().unwrap();
        let mapped = readback.slice(..).get_mapped_range();
        let row_bytes = (width * 4) as usize;
        let mut pixels = Vec::with_capacity(row_bytes * height as usize);
        for row in 0..height as usize {
            let start = row * padded_row as usize;
            pixels.extend_from_slice(&mapped[start..start + row_bytes]);
        }
        pixels
    }
}

fn pixel_at(pixels: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let idx = (y * width + x) as usize * 4;
    [
        pixels[idx],
        pixels[idx + 1],
        pixels[idx + 2],
        pixels[idx + 3],
    ]
}

fn assert_pixel_close(actual: [u8; 4], expected: [u8; 4], tolerance: u8, context: &str) {
    let diff = max_pixel_diff(&actual, &expected);
    assert!(
        diff <= tolerance,
        "{context}: actual={actual:?} expected={expected:?} diff={diff} > tol={tolerance}"
    );
}

#[test]
#[ignore = "requires GPU or WARP adapter; run with cargo test -p acmeui-render-wgpu -- --ignored"]
fn offscreen_layer_opacity_overlapping_quads_primary_and_warp_ignored() {
    let _gpu_guard = GPU_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for force_warp in [false, true] {
        let Some(mut harness) =
            OffscreenTestHarness::new(force_warp, wgpu::TextureFormat::Rgba8Unorm)
        else {
            eprintln!("skipping force_warp={force_warp}: no adapter available");
            continue;
        };
        eprintln!(
            "testing overlapping layer opacity on {}",
            harness.adapter_label
        );

        // 1. Overlapping opaque red quads inside BeginLayer(0.5) over opaque black:
        //    entire covered region must have uniform [128, 0, 0, 255] with NO overlap seam.
        let mut opaque_overlap = Scene::with_clear(Color::rgba(0.0, 0.0, 0.0, 1.0));
        opaque_overlap.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
        opaque_overlap.push(solid_quad(
            [0.0, 0.0, 24.0, 24.0],
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        opaque_overlap.push(solid_quad(
            [8.0, 8.0, 24.0, 24.0],
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        opaque_overlap.push(DrawCommand::EndLayer);
        let px = harness.render_and_readback(&opaque_overlap, 32, 32, 1.0);
        assert_pixel_close(pixel_at(&px, 32, 4, 4), [128, 0, 0, 255], 1, "quad1 only");
        assert_pixel_close(
            pixel_at(&px, 32, 16, 16),
            [128, 0, 0, 255],
            1,
            "overlap region",
        );
        assert_pixel_close(pixel_at(&px, 32, 28, 28), [128, 0, 0, 255], 1, "quad2 only");
        assert_pixel_close(pixel_at(&px, 32, 28, 4), [0, 0, 0, 255], 0, "outside quads");

        // 2. Overlapping translucent red (0.5) & blue (0.5) inside BeginLayer(0.5) over opaque white:
        //    matches CPU Porter-Duff group compositing ([191, 159, 223, 255] in overlap).
        let mut translucent_overlap = Scene::with_clear(Color::rgba(1.0, 1.0, 1.0, 1.0));
        translucent_overlap.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
        translucent_overlap.push(solid_quad(
            [0.0, 0.0, 24.0, 32.0],
            Color::rgba(1.0, 0.0, 0.0, 0.5),
        ));
        translucent_overlap.push(solid_quad(
            [8.0, 0.0, 24.0, 32.0],
            Color::rgba(0.0, 0.0, 1.0, 0.5),
        ));
        translucent_overlap.push(DrawCommand::EndLayer);
        let px = harness.render_and_readback(&translucent_overlap, 32, 32, 1.0);
        assert_pixel_close(
            pixel_at(&px, 32, 4, 16),
            [255, 191, 191, 255],
            2,
            "red half",
        );
        assert_pixel_close(
            pixel_at(&px, 32, 16, 16),
            [191, 159, 223, 255],
            2,
            "translucent overlap",
        );
        assert_pixel_close(
            pixel_at(&px, 32, 28, 16),
            [191, 191, 255, 255],
            2,
            "blue half",
        );

        // 3. Opaque green over opaque red inside BeginLayer(0.5) over black:
        //    red must be occluded inside the layer before group opacity applies.
        let mut occlude = Scene::with_clear(Color::rgba(0.0, 0.0, 0.0, 1.0));
        occlude.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
        occlude.push(solid_quad(
            [0.0, 0.0, 32.0, 32.0],
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        occlude.push(solid_quad(
            [16.0, 0.0, 16.0, 32.0],
            Color::rgba(0.0, 1.0, 0.0, 1.0),
        ));
        occlude.push(DrawCommand::EndLayer);
        let px = harness.render_and_readback(&occlude, 32, 32, 1.0);
        assert_pixel_close(
            pixel_at(&px, 32, 8, 16),
            [128, 0, 0, 255],
            1,
            "occluded left",
        );
        assert_pixel_close(
            pixel_at(&px, 32, 24, 16),
            [0, 128, 0, 255],
            1,
            "occluded right",
        );
    }
}

#[test]
#[ignore = "requires GPU or WARP adapter; run with cargo test -p acmeui-render-wgpu -- --ignored"]
fn offscreen_nested_layers_zero_full_opacity_and_spanning_clips_ignored() {
    let _gpu_guard = GPU_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for force_warp in [false, true] {
        let Some(mut harness) =
            OffscreenTestHarness::new(force_warp, wgpu::TextureFormat::Rgba8Unorm)
        else {
            continue;
        };
        eprintln!(
            "testing nested/0/1 layers & spanning clips on {}",
            harness.adapter_label
        );

        // Nested 0.5 inside 0.5 => 0.25 -> [64, 0, 0, 255] over black.
        let mut nested = Scene::with_clear(Color::rgba(0.0, 0.0, 0.0, 1.0));
        nested.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
        nested.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
        nested.push(solid_quad(
            [0.0, 0.0, 16.0, 16.0],
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        nested.push(DrawCommand::EndLayer);
        nested.push(DrawCommand::EndLayer);
        let px = harness.render_and_readback(&nested, 16, 16, 1.0);
        assert_pixel_close(pixel_at(&px, 16, 8, 8), [64, 0, 0, 255], 2, "nested 0.25");

        // opacity 0.0 leaves background untouched; opacity 1.0 writes full color.
        let mut zero_and_one = Scene::with_clear(Color::rgba(0.0, 0.0, 0.0, 1.0));
        zero_and_one.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.0 }));
        zero_and_one.push(solid_quad(
            [0.0, 0.0, 16.0, 16.0],
            Color::rgba(1.0, 1.0, 1.0, 1.0),
        ));
        zero_and_one.push(DrawCommand::EndLayer);
        zero_and_one.push(DrawCommand::BeginLayer(LayerParams { opacity: 1.0 }));
        zero_and_one.push(solid_quad(
            [16.0, 0.0, 16.0, 16.0],
            Color::rgba(0.25, 0.5, 0.75, 1.0),
        ));
        zero_and_one.push(DrawCommand::EndLayer);
        let px = harness.render_and_readback(&zero_and_one, 32, 16, 1.0);
        assert_pixel_close(pixel_at(&px, 32, 8, 8), [0, 0, 0, 255], 0, "opacity 0.0");
        assert_pixel_close(
            pixel_at(&px, 32, 24, 8),
            [64, 128, 191, 255],
            1,
            "opacity 1.0",
        );

        // Clips spanning across BeginLayer and EndLayer boundaries + text/image inside layer.
        let img = Rgba8Image::new(ImageKey::new(77), 1, 1, 1, vec![0, 255, 0, 255]).unwrap();
        let mut spanning = Scene::with_clear(Color::rgba(0.0, 0.0, 0.0, 1.0));
        spanning.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
        spanning.push(solid_quad(
            [0.0, 0.0, 32.0, 32.0],
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        spanning.push(DrawCommand::PushClip(Rect::new(16.0, 0.0, 16.0, 32.0)));
        spanning.push(DrawCommand::Image(ImagePrimitive {
            image: img,
            rect: Rect::new(0.0, 0.0, 32.0, 32.0),
            fit: ImageFit::Fill,
        }));
        spanning.push(DrawCommand::EndLayer);
        spanning.push(solid_quad(
            [0.0, 16.0, 32.0, 16.0],
            Color::rgba(0.0, 0.0, 1.0, 1.0),
        ));
        spanning.push(DrawCommand::PopClip);
        let px = harness.render_and_readback(&spanning, 48, 32, 1.0);
        // (8, 8): left of clip, drawn before PushClip inside BeginLayer(0.5) -> [128, 0, 0, 255].
        assert_pixel_close(
            pixel_at(&px, 48, 8, 8),
            [128, 0, 0, 255],
            1,
            "unclipped inside layer",
        );
        // (24, 8): inside clip inside layer -> green image at 0.5 -> [0, 128, 0, 255].
        assert_pixel_close(
            pixel_at(&px, 48, 24, 8),
            [0, 128, 0, 255],
            1,
            "clipped image inside layer",
        );
        // (8, 24): outside clip after EndLayer -> blue quad clipped out, keeps layer red [128, 0, 0, 255].
        assert_pixel_close(
            pixel_at(&px, 48, 8, 24),
            [128, 0, 0, 255],
            1,
            "blue clipped outside",
        );
        // (24, 24): inside clip after EndLayer -> solid blue [0, 0, 255, 255].
        assert_pixel_close(
            pixel_at(&px, 48, 24, 24),
            [0, 0, 255, 255],
            1,
            "blue clipped inside",
        );
        // (40, 8): outside all quads -> clear black.
        assert_pixel_close(pixel_at(&px, 48, 40, 8), [0, 0, 0, 255], 0, "outside");

        // Verify pooled LayerTarget resize & suspend cleanup.
        assert_eq!(harness.layer_targets.len(), 2);
        assert_eq!(harness.layer_targets[0].size, (48, 32));
        resize_layer_targets(
            &harness.device,
            &harness.resources.texture_layout,
            &harness.resources.image_sampler,
            &mut harness.layer_targets,
            24,
            24,
        );
        assert_eq!(harness.layer_targets[0].size, (24, 24));
        resize_layer_targets(
            &harness.device,
            &harness.resources.texture_layout,
            &harness.resources.image_sampler,
            &mut harness.layer_targets,
            0,
            0,
        );
        assert!(harness.layer_targets.is_empty());
    }
}

#[test]
#[ignore = "requires GPU or WARP adapter; run with cargo test -p acmeui-render-wgpu -- --ignored"]
fn offscreen_srgb_target_override_prevents_double_gamma_primary_and_warp_ignored() {
    let _gpu_guard = GPU_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for force_warp in [false, true] {
        let Some(mut srgb_harness) =
            OffscreenTestHarness::new(force_warp, wgpu::TextureFormat::Rgba8UnormSrgb)
        else {
            continue;
        };
        eprintln!(
            "testing surface_is_srgb override on {}",
            srgb_harness.adapter_label
        );

        let img = Rgba8Image::new(ImageKey::new(91), 1, 1, 1, vec![128, 64, 192, 255]).unwrap();
        let mut scene = Scene::with_clear(Color::rgba(0.5, 0.5, 0.5, 1.0));
        // Opaque quad in bottom-left
        scene.push(solid_quad(
            [0.0, 0.0, 16.0, 16.0],
            Color::rgba(0.25, 0.5, 0.75, 1.0),
        ));
        // Opaque image in top-right
        scene.push(DrawCommand::Image(ImagePrimitive {
            image: img,
            rect: Rect::new(16.0, 0.0, 16.0, 16.0),
            fit: ImageFit::Fill,
        }));
        // Alpha8 glyph on bottom-left
        scene.push(DrawCommand::Text(TextPrimitive {
            origin: Point::new(0.0, 16.0),
            color: Color::rgba(0.25, 0.5, 0.75, 1.0),
            glyphs: vec![GlyphDraw {
                x: 0.0,
                y: 0.0,
                width: 16.0,
                height: 16.0,
                atlas_x: 0,
                atlas_y: 0,
                atlas_page: 0,
                format: SceneGlyphFormat::Alpha8,
            }],
            uploads: vec![acmeui_core::AtlasUpload {
                page: 0,
                origin: [0, 0],
                size: [16, 16],
                format: SceneGlyphFormat::Alpha8,
                pixels: vec![255; 16 * 16],
            }],
        }));
        // Overlapping quads in BeginLayer(0.5) on bottom-right vs direct 0.5 translucent quad
        scene.push(solid_quad(
            [16.0, 16.0, 8.0, 16.0],
            Color::rgba(1.0, 0.0, 0.0, 0.5),
        ));
        scene.push(DrawCommand::BeginLayer(LayerParams { opacity: 0.5 }));
        scene.push(solid_quad(
            [24.0, 16.0, 8.0, 16.0],
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        scene.push(solid_quad(
            [24.0, 16.0, 8.0, 16.0],
            Color::rgba(1.0, 0.0, 0.0, 1.0),
        ));
        scene.push(DrawCommand::EndLayer);

        let px = srgb_harness.render_and_readback(&scene, 32, 32, 1.0);
        // Clear gray (0.5 -> 128, NOT double-gamma 188):
        assert_pixel_close(
            pixel_at(&px, 32, 20, 20),
            pixel_at(&px, 32, 28, 20),
            1,
            "layer matches direct translucent on sRGB",
        );
        assert_pixel_close(
            pixel_at(&px, 32, 8, 8),
            [64, 128, 191, 255],
            1,
            "quad sRGB exact",
        );
        assert_pixel_close(
            pixel_at(&px, 32, 24, 8),
            [128, 64, 192, 255],
            1,
            "image sRGB exact",
        );
        assert_pixel_close(
            pixel_at(&px, 32, 8, 24),
            [64, 128, 191, 255],
            1,
            "glyph sRGB exact",
        );

        // Also check clear pixel when scene is empty with gray clear, plus a
        // translucent primitive inside BeginLayer(1.0) over the same gray clear:
        // proves premultiplied layer blit un-premultiplies before sRGB->linear.
        let mut premul_srgb = Scene::with_clear(Color::rgba(0.5, 0.5, 0.5, 1.0));
        premul_srgb.push(DrawCommand::BeginLayer(LayerParams { opacity: 1.0 }));
        premul_srgb.push(solid_quad(
            [0.0, 0.0, 4.0, 8.0],
            Color::rgba(0.5, 0.5, 0.5, 0.5),
        ));
        premul_srgb.push(DrawCommand::EndLayer);
        let clear_px = srgb_harness.render_and_readback(&premul_srgb, 8, 8, 1.0);
        assert_pixel_close(
            pixel_at(&clear_px, 8, 2, 4),
            [128, 128, 128, 255],
            1,
            "translucent layer premul sRGB exact",
        );
        assert_pixel_close(
            pixel_at(&clear_px, 8, 6, 4),
            [128, 128, 128, 255],
            1,
            "clear sRGB exact",
        );
    }
}

#[path = "../../acme-render-cpu/tests/fixtures/mesh_parity.rs"]
mod mesh_parity;

#[test]
fn mesh_batch_keeps_clip_layer_and_order() {
    let batches = compile_scene(&mesh_parity::scene());
    assert_eq!(batches.len(), 2);
    assert_eq!(batches[0].pipeline, BatchPipeline::Mesh);
    assert_eq!(batches[0].layer, 1);
    assert_eq!(batches[0].clip, Some([1., 1., 5.5, 6.]));
    assert_eq!(batches[1].pipeline, BatchPipeline::Quad);
}

#[test]
#[ignore = "offscreen GPU (primary and fallback)"]
fn offscreen_mesh_cpu_parity_ignored() {
    let _guard = GPU_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for fallback in [false, true] {
        let Some(mut gpu) = OffscreenTestHarness::new(fallback, wgpu::TextureFormat::Rgba8Unorm)
        else {
            eprintln!("NOT_RUN mesh parity fallback={fallback}: no adapter");
            continue;
        };
        for (scene, rows) in [
            (mesh_parity::scene(), mesh_parity::rows()),
            mesh_parity::mixed(),
        ] {
            let pixels = gpu.render_and_readback(&scene, 8, 8, 1.);
            for (i, c) in rows.into_iter().flatten().enumerate() {
                let expected = mesh_parity::value(*c);
                // At the clipped triangle tip the analytic area is 1/8 pixel.
                // Four-sample MSAA quantizes that one tip to 0 or 1/4.
                let tolerance = if *c == b'e' { 17 } else { 2 };
                assert_pixel_close(
                    pixel_at(&pixels, 8, i as u32 % 8, i as u32 / 8),
                    [expected, expected, expected, 255],
                    tolerance,
                    &format!("{} pixel {i}", gpu.adapter_label),
                );
            }
        }
        eprintln!("mesh parity PASS {} (128 pixels)", gpu.adapter_label);
    }
}

#[test]
#[ignore = "offscreen GPU (primary and fallback)"]
fn offscreen_mesh_reused_larger_mask_parity_ignored() {
    let _guard = GPU_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for fallback in [false, true] {
        let Some(mut gpu) = OffscreenTestHarness::new(fallback, wgpu::TextureFormat::Rgba8Unorm)
        else {
            eprintln!("NOT_RUN mesh mask reuse fallback={fallback}: no adapter");
            continue;
        };
        // A full-frame mesh grows the mask to 32 x 32 before the small scene.
        let mut p = acmeui_core::Painter::new();
        p.fill_rect(Rect::new(0., 0., 32., 32.), Color::rgba(0., 0., 0., 1.));
        p.fill_convex_polygon(
            &[
                acmeui_core::Point::new(0., 0.),
                acmeui_core::Point::new(32., 0.),
                acmeui_core::Point::new(32., 32.),
                acmeui_core::Point::new(0., 32.),
            ],
            Color::rgba(1., 1., 1., 1.),
        );
        gpu.render_and_readback(&p.finish(), 32, 32, 1.);
        assert_eq!(
            gpu.mesh_resources.as_ref().map(|m| m.resolved.size),
            Some((32, 32))
        );
        let (scene, rows) = (mesh_parity::scene(), mesh_parity::rows());
        let pixels = gpu.render_and_readback(&scene, 8, 8, 1.);
        // The 8 x 8 frame reused the larger mask.
        assert_eq!(
            gpu.mesh_resources.as_ref().map(|m| m.resolved.size),
            Some((32, 32))
        );
        for (i, c) in rows.into_iter().flatten().enumerate() {
            let expected = mesh_parity::value(*c);
            let tolerance = if *c == b'e' { 17 } else { 2 };
            assert_pixel_close(
                pixel_at(&pixels, 8, i as u32 % 8, i as u32 / 8),
                [expected, expected, expected, 255],
                tolerance,
                &format!("{} reused mask pixel {i}", gpu.adapter_label),
            );
        }
        eprintln!("mesh mask reuse PASS {}", gpu.adapter_label);
    }
}

#[test]
fn mesh_mask_only_grows() {
    use crate::mesh::mask_size;
    assert_eq!(mask_size(None, [10, 6]), (10, 6));
    // A smaller mesh keeps the existing mask instead of reallocating it.
    assert_eq!(mask_size(Some((32, 16)), [10, 6]), (32, 16));
    // Each axis grows independently and never shrinks.
    assert_eq!(mask_size(Some((32, 16)), [8, 40]), (32, 40));
}

#[test]
fn mesh_composite_uv_uses_prepared_mask_size() {
    let mut scene = Scene::new();
    scene.push(DrawCommand::Mesh {
        triangles: vec![[
            acmeui_core::Point::new(0., 0.),
            acmeui_core::Point::new(10., 0.),
            acmeui_core::Point::new(0., 6.),
        ]],
        color: Color::rgba(1., 1., 1., 1.),
    });
    let ops = try_compile_ops(&scene).unwrap();
    let mut extracted = extract_frame_draws(&scene, &ops, 1.0, 64, 64);
    let Some(DrawBatchDesc::Mesh(draw)) = extracted.draw_batches.first() else {
        panic!("missing mesh draw")
    };
    let composite = draw.composite as usize;
    // Extraction keeps pixel units until the mask size is known.
    assert_eq!(extracted.glyphs[composite].uv, [0., 0., 10., 6.]);
    crate::mesh::normalize_uvs(&mut extracted.glyphs, &extracted.draw_batches, (32, 16));
    assert_eq!(
        extracted.glyphs[composite].uv,
        [0., 0., 10. / 32., 6. / 16.]
    );
}
