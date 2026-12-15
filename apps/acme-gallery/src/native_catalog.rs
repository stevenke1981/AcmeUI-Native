//! ROADMAP 121: platform adaptation and application templates from
//! `acmeui_ui::native` and `acmeui_ui::template`, shown for every platform
//! profile so the differences are visible side by side.
use super::*;
use acmeui_ui::native::{NativePlatform, NativeProfile, native_button, native_button_for};
use acmeui_ui::{default_template, native_template, native_template_for};

/// The platforms whose button profile is shown, in display order.
pub(super) const PLATFORMS: [(NativePlatform, &str); 6] = [
    (NativePlatform::Windows, "Windows"),
    (NativePlatform::MacOs, "macOS"),
    (NativePlatform::Linux, "Linux"),
    (NativePlatform::Android, "Android"),
    (NativePlatform::Ios, "iOS"),
    (NativePlatform::Web, "Web"),
];

/// The key of the native button shown for `name`.
pub(super) fn platform_button_key(name: &str) -> String {
    format!("catalog_native_{}", name.to_lowercase())
}

/// The native catalog entries in display order: (name, node).
pub(super) fn native_catalog_entries() -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    let mut platforms = row().gap(12.0).flex_wrap();
    for (platform, name) in PLATFORMS {
        let button: WidgetNode<GalleryMessage> = native_button_for(
            NativeProfile::for_platform(platform),
            platform_button_key(name),
            name,
        )
        .into();
        platforms = platforms.child(button);
    }
    vec![
        ("native_button_for", platforms.build()),
        (
            "native_button",
            native_button::<GalleryMessage>("catalog_native_current", "This platform · 本平台")
                .into(),
        ),
        (
            "default_template",
            default_template("Inbox · 收件匣")
                .subtitle("Default shell")
                .child(label("3 unread messages"))
                .build(),
        ),
        (
            "native_template",
            native_template("Inbox · 收件匣")
                .subtitle("This platform's shell")
                .child(label("3 unread messages"))
                .build(),
        ),
        (
            "native_template_for",
            native_template_for(NativePlatform::MacOs, "Inbox · 收件匣")
                .subtitle("macOS shell")
                .child(label("3 unread messages"))
                .build(),
        ),
    ]
}

pub(super) fn native_catalog() -> WidgetNode<GalleryMessage> {
    super::foundations_catalog::catalog("native_catalog", native_catalog_entries())
}
