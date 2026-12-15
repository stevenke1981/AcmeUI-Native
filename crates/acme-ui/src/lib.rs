//! AcmeUI-Native Component Library — V2
//!
//! High-level UI components built on acmeui-widgets primitives.
//! Design system inspired by shadcn/ui, Material UI, and Ant Design.

pub mod native;
mod template;

#[cfg(feature = "browser")]
pub mod browser;
#[cfg(feature = "charts")]
pub mod charts;
#[cfg(feature = "desktop")]
pub mod desktop;
#[cfg(feature = "foundations")]
pub mod foundations;
#[cfg(feature = "inputs")]
pub mod inputs;
#[cfg(feature = "layout")]
pub mod layout;
#[cfg(feature = "mobile")]
pub mod mobile;
#[cfg(feature = "overlay")]
pub mod overlay;

// Re-export common types
pub use acmeui_core::{NodeId, WidgetKey};
pub use acmeui_layout::{
    AlignItems, JustifyContent, LayoutEngine, LayoutKind, LayoutNode, LayoutStyle, Length, Overflow,
};
pub use acmeui_theme::ThemeColor;
pub use acmeui_widgets::*;
pub use native::{
    NativeDensity, NativeMetrics, NativePlatform, NativeProfile, PrimaryShortcutModifier,
    native_button, native_button_for, native_layout_context, native_profile, native_theme,
};
pub use template::{
    AppleTemplate, DefaultTemplate, NativeTemplate, Ubuntu25Template, Windows11Template,
    apple_template, default_template, native_template, native_template_for, ubuntu25_template,
    windows11_template,
};

/// AcmeUI component-library version, kept in lockstep with the workspace package.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Design-token and default-template contract version.
pub const DESIGN_SYSTEM_VERSION: &str = "0.2.0";

/// The deterministic default semantic theme for new applications.
///
/// Use [`native_theme`] when the application should automatically select an
/// operating-system-aware palette, geometry, typography, and control scale.
pub fn default_theme() -> acmeui_theme::Theme {
    acmeui_theme::Theme::light()
}

/// Convenient imports for applications using the AcmeUI component layer.
pub mod prelude {
    pub use crate::{
        AppleTemplate, DESIGN_SYSTEM_VERSION, DefaultTemplate, NativeDensity, NativeMetrics,
        NativePlatform, NativeProfile, NativeTemplate, PrimaryShortcutModifier, Ubuntu25Template,
        VERSION, Windows11Template, apple_template, default_template, default_theme, native_button,
        native_button_for, native_layout_context, native_profile, native_template,
        native_template_for, native_theme, ubuntu25_template, windows11_template,
    };
    pub use crate::{ControlSize, Tone, resolve_tone, tone_color};
    pub use crate::{button, card, column, label, row, scroll_view, separator, stack};
    pub use acmeui_theme::{Theme, ThemeMode};
    pub use acmeui_widgets::WidgetNode;
}

// Re-export foundation types expected at the crate root
#[cfg(feature = "foundations")]
pub use foundations::icon::{IconName, icon};

/// Tone palette for semantic coloring — inspired by shadcn/ui status colors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    Primary,
    Success,
    Warning,
    Danger,
    Info,
}

/// Resolve tone → foreground/background pair from theme
pub struct ToneColors {
    pub bg: acmeui_theme::ThemeColor,
    pub fg: acmeui_theme::ThemeColor,
    pub soft_bg: Option<acmeui_theme::ThemeColor>,
    pub soft_fg: Option<acmeui_theme::ThemeColor>,
}

fn contrasting_fg(
    theme: &acmeui_theme::Theme,
    bg: acmeui_theme::ThemeColor,
) -> acmeui_theme::ThemeColor {
    let c = &theme.colors;
    let tokens = [
        c.foreground,
        c.primary_foreground,
        c.surface_foreground,
        c.secondary_foreground,
        c.accent_foreground,
        c.selection_foreground,
        c.muted_foreground,
        c.disabled_foreground,
        c.background,
        c.surface,
        c.muted,
        c.surface_elevated,
        c.surface_overlay,
        c.surface_tooltip,
    ];
    if let Some(ink) = tokens
        .into_iter()
        .find(|&ink| theme.contrast(ink, bg) >= 4.5)
    {
        return ink;
    }
    // Some status fills have no AA text/surface token. Only then use
    // the monochrome endpoint with the higher contrast against the fill.
    let white = acmeui_theme::ThemeColor::rgb(255, 255, 255);
    let black = acmeui_theme::ThemeColor::rgb(0, 0, 0);
    if theme.contrast(white, bg) > theme.contrast(black, bg) {
        white
    } else {
        black
    }
}

// Keep the status hue if readable. Otherwise find the first of 64 sRGB steps
// toward a readable theme ink, testing the same 8-bit colour the CPU paints.
fn soft_status_ink(
    theme: &acmeui_theme::Theme,
    status: ThemeColor,
    fill: ThemeColor,
) -> ThemeColor {
    if theme.contrast(status, fill) >= 4.5 {
        return status;
    }
    let target = contrasting_fg(theme, fill);
    let mut best = target;
    let (mut low, mut high) = (0, 64);
    while high - low > 1 {
        let mid = (low + high) / 2;
        let mixed = status.lerp(target, mid as f32 / 64.);
        let byte = |v: f32| (v * 255.).round() as u8;
        let ink = ThemeColor::rgb(byte(mixed.red), byte(mixed.green), byte(mixed.blue));
        if theme.contrast(ink, fill) >= 4.5 {
            high = mid;
            best = ink;
        } else {
            low = mid;
        }
    }
    best
}

/// Resolve solid and soft colours. Soft status text keeps the status colour
/// when readable and otherwise moves toward a contrasting ink on the soft fill.
pub fn resolve_tone(theme: &acmeui_theme::Theme, tone: Tone, _solid: bool) -> ToneColors {
    let c = &theme.colors;
    let status = |bg, soft_bg| ToneColors {
        bg,
        fg: contrasting_fg(theme, bg),
        soft_bg: Some(soft_bg),
        soft_fg: Some(soft_status_ink(theme, bg, soft_bg)),
    };
    match tone {
        Tone::Neutral => ToneColors {
            bg: c.secondary,
            fg: c.secondary_foreground,
            soft_bg: None,
            soft_fg: None,
        },
        Tone::Primary => ToneColors {
            bg: c.primary,
            fg: c.primary_foreground,
            soft_bg: Some(c.accent),
            soft_fg: Some(c.accent_foreground),
        },
        Tone::Success => status(c.success, c.success_soft),
        Tone::Warning => status(c.warning, c.warning_soft),
        Tone::Danger => status(c.danger, c.danger_soft),
        Tone::Info => status(c.info, c.info_soft),
    }
}

/// Control sizes matching V2 design system heights
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ControlSize {
    Xs, // 22px — badge, tag, small meta
    Sm, // 28px — compact toolbar
    #[default]
    Md, // 34px — default control
    Lg, // 40px — primary action
    Xl, // 48px — hero
}

impl ControlSize {
    /// Map to theme control heights
    pub fn height(&self, theme: &acmeui_theme::Theme) -> f32 {
        match self {
            Self::Xs => theme.control_heights.xs,
            Self::Sm => theme.control_heights.sm,
            Self::Md => theme.control_heights.md,
            Self::Lg => theme.control_heights.lg,
            Self::Xl => theme.control_heights.xl,
        }
    }
}

/// Access theme helper — retrieves the current theme's color for a tone.
pub fn tone_color(theme: &acmeui_theme::Theme, tone: Tone) -> acmeui_theme::ThemeColor {
    resolve_tone(theme, tone, true).bg
}

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_theme::packs::ThemePack;
    use acmeui_theme::packs::high_contrast::HighContrastPack;

    #[test]
    fn soft_badge_status_ink_meets_aa_in_every_theme() {
        use acmeui_theme::{Theme, ThemeMode, packs};

        let mut failures = Vec::new();
        for pack in std::iter::once(&"default").chain(packs::available_themes()) {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let theme = match (*pack, mode) {
                    ("default", ThemeMode::Light) => Theme::light(),
                    ("default", ThemeMode::Dark) => Theme::dark(),
                    _ => packs::theme_by_name(pack, mode).unwrap(),
                };
                for tone in [Tone::Success, Tone::Warning, Tone::Danger, Tone::Info] {
                    let colors = resolve_tone(&theme, tone, false);
                    let fill = colors.soft_bg.unwrap();
                    let ink = colors.soft_fg.unwrap();
                    let ratio = theme.contrast(ink, fill);
                    if theme.contrast(colors.bg, fill) >= 4.5 {
                        assert_eq!(ink, colors.bg, "{pack}/{mode:?} {tone:?} readable ink");
                    }
                    if ratio < 4.5 {
                        failures.push(format!("{pack}/{mode:?} {tone:?}: {ratio:.3}"));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn status_ink_prefers_readable_theme_tokens_across_packs() {
        use acmeui_theme::{
            ThemeMode, contrast_ratio,
            packs::{available_themes, theme_by_name},
        };
        let mut fallbacks = Vec::new();
        for &pack in available_themes() {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let theme = theme_by_name(pack, mode).unwrap();
                let c = &theme.colors;
                for (tone, fill) in [
                    ("success", c.success),
                    ("warning", c.warning),
                    ("danger", c.danger),
                    ("info", c.info),
                ] {
                    let ink = contrasting_fg(&theme, fill);
                    assert!(contrast_ratio(ink, fill) >= 4.5);
                    let tokens = [
                        c.foreground,
                        c.primary_foreground,
                        c.surface_foreground,
                        c.secondary_foreground,
                        c.accent_foreground,
                        c.selection_foreground,
                        c.muted_foreground,
                        c.disabled_foreground,
                        c.background,
                        c.surface,
                        c.muted,
                        c.surface_elevated,
                        c.surface_overlay,
                        c.surface_tooltip,
                    ];
                    if let Some(expected) =
                        tokens.into_iter().find(|&t| contrast_ratio(t, fill) >= 4.5)
                    {
                        assert_eq!(ink, expected, "{pack}/{mode:?}/{tone}");
                    } else {
                        let black = acmeui_theme::ThemeColor::rgb(0, 0, 0);
                        let white = acmeui_theme::ThemeColor::rgb(255, 255, 255);
                        let expected = if contrast_ratio(white, fill) > contrast_ratio(black, fill)
                        {
                            white
                        } else {
                            black
                        };
                        assert_eq!(ink, expected);
                        fallbacks.push((pack, mode, tone));
                    }
                }
            }
        }
        let expected: Vec<_> = ["nord", "solarized", "gruvbox", "one-dark"]
            .into_iter()
            .flat_map(|pack| {
                ["success", "warning", "info"].map(|tone| (pack, ThemeMode::Light, tone))
            })
            .collect();
        assert_eq!(fallbacks, expected);
    }

    #[test]
    fn resolve_tone_maintains_aa_contrast_on_high_contrast_dark_pack() {
        let hc_dark = HighContrastPack.dark();
        for tone in [
            Tone::Neutral,
            Tone::Primary,
            Tone::Success,
            Tone::Warning,
            Tone::Danger,
            Tone::Info,
        ] {
            let resolved = resolve_tone(&hc_dark, tone, true);
            let ratio = acmeui_theme::contrast_ratio(resolved.fg, resolved.bg);
            assert!(
                ratio >= 4.5,
                "tone {tone:?} on HighContrastPack::dark() has insufficient contrast {ratio}"
            );
        }
    }
}
