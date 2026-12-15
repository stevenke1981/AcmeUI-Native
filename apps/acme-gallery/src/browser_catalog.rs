//! ROADMAP 120: the browser components from `acmeui_ui::browser` that are
//! implemented, as static previews. The other twelve are placeholders,
//! listed apart in the inventory.
use super::*;
use acmeui_ui::browser::{carousel, carousel_slide, lightbox, zoom_view};

/// The browser catalog entries in display order: (name, node).
pub(super) fn browser_catalog_entries() -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    vec![
        (
            "carousel",
            carousel("catalog_carousel_view")
                .slide(carousel_slide("catalog_slide_1", "Harbour · 港口").caption("Keelung"))
                .slide(carousel_slide("catalog_slide_2", "Night market · 夜市"))
                .active_index(0)
                .show_arrows(true)
                .show_dots(true)
                .into(),
        ),
        (
            "lightbox",
            lightbox("catalog_lightbox_view", "Mountain view · 山景")
                .open(true)
                .caption("Alishan at sunrise")
                .into(),
        ),
        (
            "zoom_view",
            zoom_view("catalog_zoom_view")
                .zoom_level(1.25)
                .show_controls(true)
                .child(label("Zoomed content · 縮放內容"))
                .into(),
        ),
    ]
}

pub(super) fn browser_catalog() -> WidgetNode<GalleryMessage> {
    super::foundations_catalog::catalog("browser_catalog", browser_catalog_entries())
}
