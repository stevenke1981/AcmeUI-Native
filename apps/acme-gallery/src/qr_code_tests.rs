//! ROADMAP 109: the QR code on the Foundations page scans. Whole Gallery
//! frames are rasterised by the CPU renderer, the code's rectangle is cut out
//! and an independent decoder (`rqrr`) reads it, in every theme pack and mode.
use super::*;
use acmeui_render_cpu::CpuRenderer;

const WIDTH: u32 = 1100;
const HEIGHT: u32 = 760;

fn context() -> FrameContext {
    FrameContext {
        window: WindowId(0),
        logical_width: WIDTH as f32,
        logical_height: HEIGHT as f32,
        scale_factor: 1.0,
    }
}

fn scan_gallery_qr(gallery: &mut Gallery) -> String {
    gallery.scroll = 0.0;
    gallery.frame(context());
    let desc = gallery.description();
    let (layout, snapshot) = gallery.last_frame_layout.as_ref().expect("frame");
    let (_, node) = overlay_preview::find_preview_node(&desc, layout, "foundations_qr_code")
        .expect("the Foundations page shows the QR code");
    let rect = *snapshot.get(node.id).expect("laid out");
    gallery.scroll = (rect.y - 200.0).clamp(0.0, gallery.max_scroll);
    let mut cpu = CpuRenderer::new(WIDTH, HEIGHT, 1.0).expect("valid size");
    cpu.render_scene(&gallery.frame(context()))
        .expect("renders");

    let (x0, y0) = (
        rect.x.round() as usize,
        (rect.y - gallery.scroll).round() as usize,
    );
    let (w, h) = (rect.width.round() as usize, rect.height.round() as usize);
    assert!(y0 + h <= HEIGHT as usize, "the code is inside the viewport");
    let pixels = cpu.pixels();
    let grey: Vec<u8> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| {
            let p = pixels[(y0 + y) * WIDTH as usize + x0 + x];
            let (r, g, b) = ((p >> 16) & 0xFF, (p >> 8) & 0xFF, p & 0xFF);
            ((2126 * r + 7152 * g + 722 * b) / 10000) as u8
        })
        .collect();
    let mut image = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| grey[y * w + x]);
    let grids = image.detect_grids();
    assert_eq!(grids.len(), 1, "one code in the cut-out");
    grids[0].decode().expect("the painted code decodes").1
}

#[test]
fn the_foundations_qr_code_scans_in_every_theme() {
    let mut gallery = Gallery::new();
    gallery.selected_category = 1;
    let mut packs = vec!["default".to_string()];
    packs.extend(available_themes().iter().map(|s| s.to_string()));
    for pack in packs {
        gallery.theme_pack.clone_from(&pack);
        for dark in [false, true] {
            gallery.dark = dark;
            assert_eq!(
                scan_gallery_qr(&mut gallery),
                "https://acme-ui.native",
                "{pack} dark={dark}"
            );
        }
    }
}
