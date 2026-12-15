//! ROADMAP 120: the browser components from `acmeui_ui::browser` that are
//! implemented, as static previews. The other twelve are placeholders,
//! listed apart in the inventory.
use super::*;
use acmeui_ui::browser::{carousel, carousel_slide, lightbox, zoom_view};

/// The catalog carousel's slides: (key, title).
pub(super) const CAROUSEL_SLIDES: [(&str, &str); 2] = [
    ("catalog_slide_1", "Harbour · 港口"),
    ("catalog_slide_2", "Night market · 夜市"),
];

/// The browser catalog entries in display order: (name, node). The
/// carousel shows `slide` and the zoom view `zoom`; their buttons send
/// messages (ROADMAP 127).
pub(super) fn browser_catalog_entries(
    slide: usize,
    zoom: f32,
) -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    let carousel = CAROUSEL_SLIDES.iter().enumerate().fold(
        carousel("catalog_carousel_view"),
        |carousel, (index, (key, title))| {
            let slide = carousel_slide(*key, *title);
            carousel.slide(if index == 0 {
                slide.caption("Keelung")
            } else {
                slide
            })
        },
    );
    vec![
        (
            "carousel",
            carousel
                .active_index(slide)
                .show_arrows(true)
                .show_dots(true)
                .on_prev(GalleryMessage::CarouselPrev)
                .on_next(GalleryMessage::CarouselNext)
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
                .zoom_level(zoom)
                .show_controls(true)
                .on_zoom_in(GalleryMessage::ZoomIn)
                .on_zoom_out(GalleryMessage::ZoomOut)
                .child(label("Zoomed content · 縮放內容"))
                .into(),
        ),
    ]
}

pub(super) fn browser_catalog(slide: usize, zoom: f32) -> WidgetNode<GalleryMessage> {
    super::foundations_catalog::catalog("browser_catalog", browser_catalog_entries(slide, zoom))
}
