//! Surface acquisition outcomes, adapter/device setup, capability validation,
//! device-lost recovery state and wgpu error hooks.

use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use crate::{RenderError, SurfaceAction, SurfaceStatus};

/// Number of consecutive `wgpu::Error::Validation` errors before escalating to device loss.
pub(crate) const CONSECUTIVE_VALIDATION_ERROR_LIMIT: u32 = 3;

/// Cap non-sampler descriptor bindings to avoid multi-megabyte D3D12 descriptor heaps on iGPUs.
pub(crate) const MAX_IGPU_NON_SAMPLER_BINDINGS: u32 = 4096;

/// Adapter selection priority order for x86 Intel/AMD and software fallback environments.
pub(crate) const ADAPTER_FALLBACK_ORDER: [(wgpu::PowerPreference, bool); 4] = [
    (wgpu::PowerPreference::HighPerformance, false),
    (wgpu::PowerPreference::LowPower, false),
    (wgpu::PowerPreference::None, false),
    (wgpu::PowerPreference::None, true),
];

/// Shared lock serializing GPU-device-creating tests so Win32/WGL/Vulkan/winit
/// driver loaders do not deadlock across concurrent `cargo test` threads.
#[cfg(test)]
pub(crate) static GPU_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AcquireOutcome {
    Success,
    Suboptimal,
    OutdatedOrLost,
    TimeoutOrOccluded,
    Validation,
}

pub(crate) fn resolve_surface_action(
    suspended: bool,
    device_lost: bool,
    acquire: AcquireOutcome,
) -> SurfaceAction {
    if suspended {
        return SurfaceAction::Skip;
    }
    if device_lost {
        return SurfaceAction::DeviceLost;
    }
    match acquire {
        AcquireOutcome::Success | AcquireOutcome::Suboptimal => SurfaceAction::Rendered,
        AcquireOutcome::OutdatedOrLost => SurfaceAction::Reconfigure,
        AcquireOutcome::TimeoutOrOccluded | AcquireOutcome::Validation => SurfaceAction::Skip,
    }
}

pub(crate) fn is_device_lost(flag: &AtomicBool) -> bool {
    flag.load(Ordering::Acquire)
}

/// Creates a wgpu instance targeting primary desktop APIs plus OpenGL/ANGLE fallback,
/// while still honoring explicit `WGPU_BACKEND` environment overrides.
pub(crate) fn create_instance() -> wgpu::Instance {
    let desc = wgpu::InstanceDescriptor {
        backends: wgpu::Backends::PRIMARY | wgpu::Backends::GL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    }
    .with_env();
    wgpu::Instance::new(desc)
}

/// Computes iGPU-safe device limits starting from `downlevel_webgl2_defaults()`,
/// inheriting adapter resolution/alignment limits and capping `max_non_sampler_bindings`.
pub(crate) fn igpu_safe_limits(adapter_limits: &wgpu::Limits) -> wgpu::Limits {
    let mut limits = wgpu::Limits::downlevel_webgl2_defaults()
        .using_resolution(adapter_limits.clone())
        .using_alignment(adapter_limits.clone());
    limits.max_non_sampler_bindings = limits
        .max_non_sampler_bindings
        .min(adapter_limits.max_non_sampler_bindings)
        .min(MAX_IGPU_NON_SAMPLER_BINDINGS);
    limits
}

/// Evaluates adapter candidates in [`ADAPTER_FALLBACK_ORDER`] until `try_adapter` succeeds.
pub(crate) async fn select_adapter_with_fallback<T, F, Fut>(
    instance: &wgpu::Instance,
    compatible_surface: Option<&wgpu::Surface<'_>>,
    mut try_adapter: F,
) -> Result<T, RenderError>
where
    F: FnMut(wgpu::Adapter) -> Fut,
    Fut: Future<Output = Result<T, RenderError>>,
{
    let mut last_error = RenderError::Adapter;
    for (power_preference, force_fallback_adapter) in ADAPTER_FALLBACK_ORDER {
        let Ok(adapter) = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference,
                force_fallback_adapter,
                compatible_surface,
            })
            .await
        else {
            continue;
        };
        match try_adapter(adapter).await {
            Ok(value) => {
                tracing::debug!(
                    ?power_preference,
                    force_fallback_adapter,
                    "initialized GPU adapter"
                );
                return Ok(value);
            }
            Err(error) => {
                tracing::warn!(
                    ?power_preference,
                    force_fallback_adapter,
                    %error,
                    "adapter candidate failed initialization; trying next fallback"
                );
                last_error = error;
            }
        }
    }
    Err(last_error)
}

/// Requests the highest-priority compatible adapter using [`ADAPTER_FALLBACK_ORDER`].
#[cfg(test)]
pub(crate) async fn request_adapter_with_fallback(
    instance: &wgpu::Instance,
    compatible_surface: Option<&wgpu::Surface<'_>>,
) -> Result<wgpu::Adapter, RenderError> {
    select_adapter_with_fallback(instance, compatible_surface, |adapter| async move {
        Ok(adapter)
    })
    .await
}

/// Requests a device + queue from `adapter` using [`igpu_safe_limits`].
pub(crate) async fn request_device_with_igpu_limits(
    adapter: &wgpu::Adapter,
) -> Result<(wgpu::Device, wgpu::Queue), RenderError> {
    let adapter_limits = adapter.limits();
    let required_limits = igpu_safe_limits(&adapter_limits);
    adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("acmeui-render-wgpu device"),
            required_features: wgpu::Features::empty(),
            required_limits,
            ..Default::default()
        })
        .await
        .map_err(|error| RenderError::Device(error.to_string()))
}

/// Selects an 8-bit swapchain format from `formats`:
/// 1) `formats[0]` if it is already 8-bit non-sRGB (`Bgra8Unorm` / `Rgba8Unorm`),
/// 2) `formats[0].remove_srgb_suffix()` if `formats[0]` is 8-bit sRGB and that variant is supported,
/// 3) any supported 8-bit non-sRGB format (`Bgra8Unorm` / `Rgba8Unorm`),
/// 4) any supported 8-bit sRGB format (`Bgra8UnormSrgb` / `Rgba8UnormSrgb`),
/// 5) otherwise `formats[0]`.
pub(crate) fn select_surface_format(
    formats: &[wgpu::TextureFormat],
) -> Option<wgpu::TextureFormat> {
    let preferred = *formats.first()?;
    if matches!(
        preferred,
        wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm
    ) {
        return Some(preferred);
    }
    if matches!(
        preferred,
        wgpu::TextureFormat::Bgra8UnormSrgb | wgpu::TextureFormat::Rgba8UnormSrgb
    ) {
        let non_srgb_preferred = preferred.remove_srgb_suffix();
        if formats.contains(&non_srgb_preferred) {
            return Some(non_srgb_preferred);
        }
    }
    if let Some(non_srgb) = formats.iter().copied().find(|fmt| {
        matches!(
            fmt,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm
        )
    }) {
        return Some(non_srgb);
    }
    if let Some(srgb) = formats.iter().copied().find(|fmt| {
        matches!(
            fmt,
            wgpu::TextureFormat::Bgra8UnormSrgb | wgpu::TextureFormat::Rgba8UnormSrgb
        )
    }) {
        return Some(srgb);
    }
    Some(preferred)
}

/// Selects a supported alpha mode, preferring `Opaque`, then `Auto`, then `alpha_modes[0]`.
pub(crate) fn select_alpha_mode(
    alpha_modes: &[wgpu::CompositeAlphaMode],
) -> Option<wgpu::CompositeAlphaMode> {
    if alpha_modes.contains(&wgpu::CompositeAlphaMode::Opaque) {
        Some(wgpu::CompositeAlphaMode::Opaque)
    } else if alpha_modes.contains(&wgpu::CompositeAlphaMode::Auto) {
        Some(wgpu::CompositeAlphaMode::Auto)
    } else {
        alpha_modes.first().copied()
    }
}

/// Selects a supported present mode, preferring `Fifo`, then `present_modes[0]`.
pub(crate) fn select_present_mode(
    present_modes: &[wgpu::PresentMode],
) -> Option<wgpu::PresentMode> {
    if present_modes.contains(&wgpu::PresentMode::Fifo) {
        Some(wgpu::PresentMode::Fifo)
    } else {
        present_modes.first().copied()
    }
}

/// Builds a capability-validated `SurfaceConfiguration` from `caps`.
pub(crate) fn build_surface_configuration(
    caps: &wgpu::SurfaceCapabilities,
    width: u32,
    height: u32,
) -> Option<wgpu::SurfaceConfiguration> {
    let format = select_surface_format(&caps.formats)?;
    let alpha_mode = select_alpha_mode(&caps.alpha_modes)?;
    let present_mode = select_present_mode(&caps.present_modes)?;
    Some(wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: width.max(1),
        height: height.max(1),
        present_mode,
        desired_maximum_frame_latency: 2,
        alpha_mode,
        view_formats: Vec::new(),
    })
}

/// Shared initialization / recovery helper: selects an adapter with fallback,
/// validates surface capabilities, requests an iGPU-safe device, registers error
/// handlers, and configures the surface.
pub(crate) async fn init_device_and_surface(
    instance: &wgpu::Instance,
    surface: &wgpu::Surface<'_>,
    width: u32,
    height: u32,
    device_lost_flag: &Arc<AtomicBool>,
    validation_streak: &Arc<AtomicU32>,
) -> Result<(wgpu::Device, wgpu::Queue, wgpu::SurfaceConfiguration), RenderError> {
    let safe_width = width.max(1);
    let safe_height = height.max(1);
    select_adapter_with_fallback(instance, Some(surface), |adapter| async move {
        let caps = surface.get_capabilities(&adapter);
        let config = build_surface_configuration(&caps, safe_width, safe_height)
            .ok_or(RenderError::Adapter)?;
        let (device, queue) = request_device_with_igpu_limits(&adapter).await?;
        register_device_error_handlers(&device, device_lost_flag, validation_streak);
        surface.configure(&device, &config);
        Ok((device, queue, config))
    })
    .await
}

/// Resets the consecutive validation error streak counter to zero.
pub(crate) fn reset_validation_streak(validation_streak: &AtomicU32) {
    validation_streak.store(0, Ordering::Release);
}

/// Clears the consecutive validation error streak if the frame stayed healthy
/// (no device loss and no new validation errors raised during the frame).
pub(crate) fn finish_healthy_frame(
    device_lost: &AtomicBool,
    validation_streak: &AtomicU32,
    streak_before: u32,
) {
    if !is_device_lost(device_lost) && streak_before != 0 {
        let _ = validation_streak.compare_exchange(
            streak_before,
            0,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
    }
}

pub(crate) fn complete_recovery_state(
    device_lost: &AtomicBool,
    validation_streak: &AtomicU32,
    status: &mut SurfaceStatus,
    gpu_epoch: &mut u64,
) {
    reset_validation_streak(validation_streak);
    device_lost.store(false, Ordering::Release);
    *status = SurfaceStatus::Ready;
    *gpu_epoch = gpu_epoch.wrapping_add(1);
}

/// Handles a single uncaptured wgpu error, escalating after
/// [`CONSECUTIVE_VALIDATION_ERROR_LIMIT`] consecutive validation errors.
pub(crate) fn handle_uncaptured_error(
    error: &wgpu::Error,
    device_lost: &AtomicBool,
    validation_streak: &AtomicU32,
) {
    match error {
        wgpu::Error::Validation { description, .. } => {
            let mut prev = validation_streak.load(Ordering::Acquire);
            let streak = loop {
                let next = prev.saturating_add(1);
                match validation_streak.compare_exchange_weak(
                    prev,
                    next,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                ) {
                    Ok(_) => break next,
                    Err(actual) => prev = actual,
                }
            };
            if streak >= CONSECUTIVE_VALIDATION_ERROR_LIMIT {
                tracing::error!(
                    streak,
                    %description,
                    "consecutive wgpu validation errors reached limit; marking device lost"
                );
                device_lost.store(true, Ordering::Release);
            } else {
                tracing::error!(streak, %description, "wgpu validation error");
            }
        }
        wgpu::Error::OutOfMemory { .. } => {
            tracing::error!(%error, "wgpu out-of-memory; marking device lost");
            device_lost.store(true, Ordering::Release);
        }
        wgpu::Error::Internal { description, .. } => {
            tracing::error!(%description, "wgpu internal error; marking device lost");
            device_lost.store(true, Ordering::Release);
        }
    }
}

/// Register wgpu callbacks that mark the shared device-lost flag.
///
/// - `set_device_lost_callback`: real device loss
/// - `on_uncaptured_error`: Internal / OutOfMemory → treat as lost;
///   Validation → escalate to lost after 3 consecutive validation errors
pub(crate) fn register_device_error_handlers(
    device: &wgpu::Device,
    flag: &Arc<AtomicBool>,
    validation_streak: &Arc<AtomicU32>,
) {
    let lost_flag = Arc::clone(flag);
    device.set_device_lost_callback(move |reason, message| {
        tracing::error!(?reason, %message, "GPU device lost callback fired");
        lost_flag.store(true, Ordering::Release);
    });

    let err_flag = Arc::clone(flag);
    let err_streak = Arc::clone(validation_streak);
    device.on_uncaptured_error(Arc::new(move |error: wgpu::Error| {
        handle_uncaptured_error(&error, &err_flag, &err_streak);
    }));
}
