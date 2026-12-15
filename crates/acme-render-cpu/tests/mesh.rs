use acmeui_core::{Color, Logical, Painter, Point, Rect};
use acmeui_render_cpu::CpuRenderer;

const WHITE: Color = Color {
    r: 1.,
    g: 1.,
    b: 1.,
    a: 1.,
};
fn pixel_scene(draw: impl FnOnce(&mut Painter<'_>)) -> Vec<u32> {
    let mut painter = Painter::new();
    draw(&mut painter);
    let mut cpu = CpuRenderer::new(8, 8, 1.).unwrap();
    cpu.render_scene(&painter.finish_checked().unwrap())
        .unwrap();
    cpu.pixels().to_vec()
}
fn square() -> [Point<Logical>; 4] {
    [
        Point::new(1., 1.),
        Point::new(6., 1.),
        Point::new(6., 6.),
        Point::new(1., 6.),
    ]
}
#[test]
fn triangle_has_half_covered_diagonal() {
    let s = square();
    let p = pixel_scene(|p| p.fill_triangles(&[[s[0], s[1], s[2]]], WHITE));
    assert!((126..=129).contains(&(p[18] & 255)));
    assert_eq!(p[12], 0xffffff);
    assert_eq!(p[33], 0);
}
#[test]
fn convex_polygon_handles_reverse_winding() {
    let mut s = square();
    s.reverse();
    let p = pixel_scene(|p| p.fill_convex_polygon(&s, WHITE));
    assert_eq!(p.iter().filter(|&&v| v == 0xffffff).count(), 25);
}
#[test]
fn shared_edges_and_overlaps_blend_once() {
    let [a, b, c, d] = square();
    let p = pixel_scene(|p| {
        p.fill_triangles(
            &[[a, b, c], [a, d, c], [a, b, c]],
            Color::rgba(1., 0., 0., 0.5),
        )
    });
    assert!(
        p.chunks(8)
            .skip(1)
            .take(5)
            .all(|r| r[1..6] == [0x800000; 5])
    );
}
#[test]
fn thin_diagonal_has_continuous_partial_coverage() {
    let p = pixel_scene(|p| p.line(Point::new(1., 1.), Point::new(7., 7.), 0.5, WHITE));
    for i in 2..6 {
        assert!((90..190).contains(&(p[i * 9] & 255)));
    }
}
#[test]
fn mesh_intersects_fractional_clip() {
    let p = pixel_scene(|p| {
        p.with_clip(Rect::new(2.25, 2.5, 2.75, 2.5), |p| {
            p.fill_convex_polygon(&square(), WHITE)
        })
    });
    assert!((95..=97).contains(&(p[18] & 255)));
    assert_eq!(p[17], 0);
    assert_eq!(p[27], 0xffffff);
}
#[test]
fn mesh_composites_into_active_layer() {
    let p = pixel_scene(|p| {
        p.with_layer(0.5, |p| {
            p.fill_convex_polygon(&square(), Color::rgba(1., 0.5, 0., 0.5))
        })
    });
    assert_eq!(p[27], 0x402000);
}

#[path = "fixtures/mesh_parity.rs"]
mod parity;
#[test]
fn mesh_reference_pixels() {
    let mut cpu = CpuRenderer::new(8, 8, 1.).unwrap();
    for (scene, rows) in [(parity::scene(), parity::rows()), parity::mixed()] {
        cpu.render_scene(&scene).unwrap();
        for (i, c) in rows.into_iter().flatten().enumerate() {
            assert_eq!(
                cpu.pixels()[i],
                u32::from(parity::value(*c)) * 0x010101,
                "pixel {i}"
            );
        }
    }
}
#[test]
fn translucent_stroke_split_across_meshes_blends_once() {
    // 20,000 points exceed one mesh's 65,536-triangle limit, so the stroke is
    // split. The zigzag repeatedly covers the same pixels from both meshes.
    let points: Vec<Point<Logical>> = (0..20_000)
        .map(|i| Point::new(if i % 2 == 0 { 1. } else { 7. }, 2. + (i % 5) as f32))
        .collect();
    let p = pixel_scene(|p| p.polyline(&points, 1., Color::rgba(1., 0., 0., 0.5)));
    let max = p.iter().map(|v| (v >> 16) & 255).max().unwrap();
    assert!((126..=129).contains(&max), "max red {max}");
}
