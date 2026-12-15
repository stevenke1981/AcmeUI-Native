//! Shared CPU/GPU reference frame, kept as eight human-readable rows.
//! RGB is grayscale on opaque black. 2 = white, 1 = half, h = quarter.
//! Run this test when changing the scene or its expected pixels.
use acmeui_core::{Color, Painter, Point, Rect, Scene};

pub fn scene() -> Scene {
    let white = Color::rgba(1., 1., 1., 1.);
    let mut p = Painter::with_clear(Color::rgba(0., 0., 0., 1.));
    p.with_layer(0.5, |p| {
        p.with_clip(Rect::new(1., 1., 5.5, 6.), |p| {
            let a = Point::new(0., 0.);
            let b = Point::new(8., 0.);
            let c = Point::new(8., 8.);
            p.fill_triangles(&[[a, b, c], [c, b, a]], white);
        })
    });
    p.fill_rect(Rect::new(3., 2., 2., 2.), white);
    p.finish()
}
pub fn rows() -> [&'static [u8; 8]; 8] {
    [
        b"00000000",
        b"0h1111h0",
        b"00h221h0",
        b"000221h0",
        b"0000h1h0",
        b"00000hh0",
        b"000000e0",
        b"00000000",
    ]
}
pub fn value(c: u8) -> u8 {
    match c {
        b'0' => 0,
        b'1' => 128,
        b'2' => 255,
        b'h' => 64,
        b'e' => 16,
        b't' => 160,
        _ => unreachable!(),
    }
}

/// Two mesh sizes share a scratch mask. The image covers the first mesh,
/// the glyph covers the image, and the second mesh covers both.
pub fn mixed() -> (Scene, [&'static [u8; 8]; 8]) {
    use acmeui_core::{AtlasUpload, GlyphDraw, GlyphFormat, ImageKey, Rgba8Image, TextPrimitive};
    let square = |a, b| {
        [
            Point::new(a, a),
            Point::new(b, a),
            Point::new(b, b),
            Point::new(a, b),
        ]
    };
    let white = Color::rgba(1., 1., 1., 1.);
    let mut p = Painter::with_clear(Color::rgba(0., 0., 0., 1.));
    p.fill_convex_polygon(&square(0., 6.), Color::rgba(1., 1., 1., 0.5));
    p.image(
        Rect::new(1., 1., 3., 3.),
        Rgba8Image::new(ImageKey::new(1), 1, 1, 1, vec![64, 64, 64, 255]).unwrap(),
    );
    p.text_primitive(TextPrimitive {
        origin: Point::new(2., 2.),
        color: white,
        glyphs: vec![GlyphDraw {
            x: 0.,
            y: 0.,
            width: 2.,
            height: 2.,
            atlas_x: 0,
            atlas_y: 0,
            atlas_page: 0,
            format: GlyphFormat::Alpha8,
        }],
        uploads: vec![AtlasUpload {
            page: 0,
            origin: [0, 0],
            size: [2, 2],
            format: GlyphFormat::Alpha8,
            pixels: vec![128; 4],
        }],
    });
    p.fill_convex_polygon(&square(3., 5.), white);
    (
        p.finish(),
        [
            b"11111100",
            b"1hhh1100",
            b"1htt1100",
            b"1ht22100",
            b"11122100",
            b"11111100",
            b"00000000",
            b"00000000",
        ],
    )
}
