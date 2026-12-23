//! ROADMAP 235 W5: leaving off-screen leaves unpainted changes nothing that
//! can be seen, and no hit region.

use super::*;
use crate::content_painter::{CANVAS_MARGIN, without_culling};
use acmeui_core::Scene;
use acmeui_render_cpu::CpuRenderer;

const NOTO_SANS: &[u8] = include_bytes!("../tests/fonts/NotoSans-Regular.ttf");

/// `(logical width, logical height, scale factor)`; the last is narrower than
/// the page's minimum content width.
const VIEWPORTS: [(f32, f32, f32); 4] = [
    (1100.0, 700.0, 1.0),
    (720.0, 480.0, 1.5),
    (640.0, 420.0, 2.0),
    (520.0, 420.0, 1.0),
];

fn gallery(category: usize, dark: bool) -> Gallery {
    let mut gallery = Gallery::new();
    gallery.fonts = FontSystem::with_fonts([NOTO_SANS.to_vec()]);
    gallery.theme_pack = "default".into();
    gallery.dark = dark;
    gallery.selected_category = category;
    gallery
}

fn context((width, height, scale): (f32, f32, f32)) -> FrameContext {
    FrameContext {
        window: WindowId(1),
        logical_width: width,
        logical_height: height,
        scale_factor: scale,
    }
}

fn renderer((width, height, scale): (f32, f32, f32)) -> CpuRenderer {
    CpuRenderer::new((width * scale) as u32, (height * scale) as u32, scale).expect("size")
}

fn glyphs(scene: &Scene) -> usize {
    scene
        .commands()
        .iter()
        .map(|command| match command {
            DrawCommand::Text(text) => text.glyphs.len(),
            _ => 0,
        })
        .sum()
}

fn hit_regions(gallery: &Gallery) -> Vec<([f32; 4], GalleryMessage, bool, NodeId)> {
    gallery
        .button_info
        .iter()
        .zip(&gallery.hit_nodes)
        .map(|(h, node)| (h.rect, h.message, h.scrolled, *node))
        .collect()
}

/// The last and first page buttons now in view. A hit index that drifted over
/// an unpainted node puts their hover and press styles elsewhere.
fn visible_page_buttons(gallery: &Gallery) -> (Option<usize>, Option<usize>) {
    let [_, top, _, height] = gallery.viewport_clip;
    let seen: Vec<usize> = gallery
        .button_info
        .iter()
        .enumerate()
        .filter(|(_, hit)| {
            let y = hit.rect[1] - gallery.scroll;
            hit.scrolled && y >= top && y + hit.rect[3] <= top + height
        })
        .map(|(index, _)| index)
        .collect();
    (seen.last().copied(), seen.first().copied())
}

fn assert_same_pixels(culled: &CpuRenderer, uncut: &CpuRenderer, what: &str) {
    let differing = culled
        .pixels()
        .iter()
        .zip(uncut.pixels())
        .position(|(a, b)| a != b);
    let width = culled.dimensions().0 as usize;
    assert_eq!(
        differing.map(|i| (i % width, i / width)),
        None,
        "{what}: first differing pixel"
    );
}

/// Every page, light and dark, at several scroll offsets.
fn assert_culled_pages_match(viewport: (f32, f32, f32)) {
    let (mut culled_glyphs, mut uncut_glyphs) = (0, 0);
    for category in 0..CATEGORIES.len() {
        for dark in [false, true] {
            let mut culled = gallery(category, dark);
            let mut uncut = gallery(category, dark);
            let mut culled_cpu = renderer(viewport);
            let mut uncut_cpu = renderer(viewport);
            // The first frame measures the extents.
            culled_cpu
                .render_scene(&culled.frame(context(viewport)))
                .expect("scene");
            let scene = without_culling(|| uncut.frame(context(viewport)));
            uncut_cpu.render_scene(&scene).expect("scene");
            for fraction in [0.0, 0.3, 0.65, 1.0] {
                let scroll = (culled.max_scroll * fraction).round();
                (culled.scroll, uncut.scroll) = (scroll, scroll);
                let (hovered, pressed) = visible_page_buttons(&culled);
                (culled.hovered, uncut.hovered) = (hovered, hovered);
                (culled.pressed, uncut.pressed) = (pressed, pressed);
                let culled_scene = culled.frame(context(viewport));
                let uncut_scene = without_culling(|| uncut.frame(context(viewport)));
                culled_cpu.render_scene(&culled_scene).expect("scene");
                uncut_cpu.render_scene(&uncut_scene).expect("scene");
                let what =
                    format!("page {category} dark {dark} viewport {viewport:?} scroll {scroll}");
                assert_same_pixels(&culled_cpu, &uncut_cpu, &what);
                assert_eq!(hit_regions(&culled), hit_regions(&uncut), "{what}");
                culled_glyphs += glyphs(&culled_scene);
                uncut_glyphs += glyphs(&uncut_scene);
            }
        }
    }
    // The oracle really paints what the culled frames leave out.
    assert!(
        culled_glyphs * 3 < uncut_glyphs * 2,
        "culled {culled_glyphs} of {uncut_glyphs} glyphs"
    );
}

#[test]
fn culled_pages_match_at_scale_1() {
    assert_culled_pages_match(VIEWPORTS[0]);
}

#[test]
fn culled_pages_match_at_scale_1_5() {
    assert_culled_pages_match(VIEWPORTS[1]);
}

#[test]
fn culled_pages_match_at_scale_2() {
    assert_culled_pages_match(VIEWPORTS[2]);
}

#[test]
fn culled_pages_match_in_a_narrow_window() {
    assert_culled_pages_match(VIEWPORTS[3]);
}

/// Atlas uploads travel with the text that first needs them, so content that
/// scrolls into view must bring its own to a renderer that never saw it.
#[test]
fn scrolling_step_by_step_through_one_renderer_matches_an_uncut_twin() {
    let viewport = (720.0, 480.0, 1.0);
    let mut late_uploads = 0;
    for category in 0..CATEGORIES.len() {
        let mut culled = gallery(category, false);
        let mut uncut = gallery(category, false);
        let mut culled_cpu = renderer(viewport);
        let mut uncut_cpu = renderer(viewport);
        culled_cpu
            .render_scene(&culled.frame(context(viewport)))
            .expect("scene");
        let scene = without_culling(|| uncut.frame(context(viewport)));
        uncut_cpu.render_scene(&scene).expect("scene");
        let steps = (culled.max_scroll / 170.0).ceil() as usize;
        // To the bottom, then back up by a different stride.
        let down = std::iter::repeat_n(-170.0, steps);
        let up = std::iter::repeat_n(410.0, steps * 170 / 410 + 1);
        for (step, delta_y) in down.chain(up).enumerate() {
            let event = PlatformEvent::Scroll {
                window: WindowId(1),
                delta_x: 0.0,
                delta_y,
                lines: false,
                x: 400.0,
                y: 200.0,
                shift: false,
                ctrl: false,
                alt: false,
                meta: false,
            };
            culled.event(event.clone());
            uncut.event(event);
            let culled_scene = culled.frame(context(viewport));
            let uncut_scene = without_culling(|| uncut.frame(context(viewport)));
            late_uploads += culled_scene
                .commands()
                .iter()
                .map(|command| match command {
                    DrawCommand::Text(text) => text.uploads.len(),
                    _ => 0,
                })
                .sum::<usize>();
            culled_cpu.render_scene(&culled_scene).expect("scene");
            uncut_cpu.render_scene(&uncut_scene).expect("scene");
            assert_same_pixels(
                &culled_cpu,
                &uncut_cpu,
                &format!("page {category} step {step} scroll {}", culled.scroll),
            );
        }
    }
    assert!(late_uploads > 0, "no glyph first appeared while scrolling");
}

/// A draw command that reaches the screen, without its atlas uploads, and the
/// clip it is drawn under.
type Seen = (DrawCommand, [f32; 4]);

fn overlaps([x, y, w, h]: [f32; 4], clip: [f32; 4]) -> bool {
    let [_, _, width, height] = intersect_clip([x, y, w, h], clip);
    width > 0.0 && height > 0.0
}

fn bounds(points: impl Iterator<Item = (f32, f32)>) -> [f32; 4] {
    let (l, t, r, b) = points.fold(
        (f32::MAX, f32::MAX, f32::MIN, f32::MIN),
        |(l, t, r, b), (x, y)| (l.min(x), t.min(y), r.max(x), b.max(y)),
    );
    [l, t, r - l, b - t]
}

/// The draws of `scene` that reach the window of logical size `window`.
fn seen(scene: &Scene, scale: f32, window: [f32; 4]) -> Vec<Seen> {
    let rect = |r: acmeui_core::Rect<acmeui_core::Logical>| {
        [
            r.origin.x.get(),
            r.origin.y.get(),
            r.size.width.get(),
            r.size.height.get(),
        ]
    };
    let mut clips = vec![window];
    let mut out = Vec::new();
    for command in scene.commands() {
        let clip = *clips.last().expect("balanced clips");
        let mut command = command.clone();
        let visible = match &mut command {
            DrawCommand::PushClip(r) => {
                clips.push(intersect_clip(rect(*r), clip));
                continue;
            }
            DrawCommand::PopClip => {
                clips.pop();
                continue;
            }
            DrawCommand::Quad(q) => overlaps(rect(q.rect), clip),
            DrawCommand::Image(image) => overlaps(rect(image.rect), clip),
            DrawCommand::Mesh { triangles, .. } => overlaps(
                bounds(triangles.iter().flatten().map(|p| (p.x.get(), p.y.get()))),
                clip,
            ),
            DrawCommand::Text(text) => {
                text.uploads.clear();
                let (x, y) = (text.origin.x.get(), text.origin.y.get());
                text.glyphs.iter().any(|g| {
                    overlaps(
                        [
                            x + g.x / scale,
                            y + g.y / scale,
                            g.width / scale,
                            g.height / scale,
                        ],
                        clip,
                    )
                })
            }
            DrawCommand::BeginLayer(_) | DrawCommand::EndLayer => true,
        };
        if visible {
            out.push((command, clip));
        }
    }
    out
}

fn assert_same_draws(culled: &[Seen], uncut: &[Seen], what: &str) {
    if culled != uncut {
        let first = culled
            .iter()
            .zip(uncut)
            .position(|(a, b)| a != b)
            .unwrap_or(culled.len().min(uncut.len()));
        panic!(
            "{what}: {} visible draws against {} uncut; first difference at {first}:\n\
             culled {:?}\nuncut {:?}",
            culled.len(),
            uncut.len(),
            culled.get(first),
            uncut.get(first)
        );
    }
}

fn page_rects(
    layout: &LayoutNode,
    snapshot: &acmeui_layout::LayoutSnapshot,
    out: &mut Vec<[f32; 2]>,
) {
    if let Some(r) = snapshot.get(layout.id) {
        out.push([r.y, r.y + r.height]);
    }
    for child in &layout.children {
        page_rects(child, snapshot, out);
    }
}

/// A page and what to open on it.
type State = (usize, fn(&mut Gallery));

#[test]
fn no_visible_draw_is_lost_at_node_edges_on_the_first_pages() {
    assert_node_edges(&[(0, |_| {}), (1, |_| {}), (2, |_| {}), (3, |_| {})]);
}

#[test]
fn no_visible_draw_is_lost_at_node_edges_on_the_last_pages() {
    assert_node_edges(&[(4, |_| {}), (5, |_| {}), (6, |_| {}), (7, |_| {})]);
}

#[test]
fn no_visible_draw_is_lost_at_node_edges_with_overlays_open() {
    assert_node_edges(&[
        (4, |g| g.context_menu_open = true),
        (4, |g| g.dropdown_open = true),
        (4, |g| g.modal_dismissible = true),
    ]);
}

/// Scroll to where page nodes are just outside or just inside either edge of
/// the viewport, which is where a too-small extent would show.
fn assert_node_edges(states: &[State]) {
    let viewport = (900.0, 400.0, 1.0);
    let window = [0.0, 0.0, 900.0, 400.0];
    let context = context(viewport);
    for (state, &(category, arrange)) in states.iter().enumerate() {
        let mut gallery = gallery(category, state % 2 == 1);
        arrange(&mut gallery);
        gallery.frame(context.clone());
        let theme = gallery.current_theme();
        let layout = gallery.build_frame_layout(&context, &theme);
        let mut rects = Vec::new();
        let (root, snapshot) = gallery.last_frame_layout.as_ref().expect("layout");
        page_rects(&root.children[1].children[1], snapshot, &mut rects);
        let [_, top, _, height] = gallery.viewport_clip;
        let mut offsets: Vec<i64> = rects
            .iter()
            .flat_map(|[y0, y1]| [y1 - top, y0 - (top + height)])
            // Quarter pixels, either side of the edge.
            .flat_map(|edge| [-3_i64, -1, 1, 3].map(|d| (edge * 4.0).round() as i64 + d))
            .filter(|quarter| (0..=(gallery.max_scroll * 4.0) as i64).contains(quarter))
            .collect();
        offsets.sort_unstable();
        offsets.dedup();
        // A sample of up to about 240; an odd stride mixes the shifts.
        let stride = (offsets.len() / 240) | 1;
        for quarter in offsets.into_iter().step_by(stride) {
            gallery.scroll = quarter as f32 / 4.0;
            gallery.collect_frame_hit_regions(&layout);
            let paint = |gallery: &mut Gallery| {
                let mut painter = Painter::new();
                gallery.paint_page_content(&mut painter, &layout, &theme, 1.0);
                gallery.paint_overlay_preview(&mut painter, &layout, &context, &theme);
                painter.finish()
            };
            let uncut = without_culling(|| paint(&mut gallery));
            gallery.collect_frame_hit_regions(&layout);
            let culled = paint(&mut gallery);
            assert_same_draws(
                &seen(&culled, 1.0, window),
                &seen(&uncut, 1.0, window),
                &format!("page {category} state {state} scroll {}", gallery.scroll),
            );
        }
    }
}

/// Content that paints outside its layout rect, which the Gallery pages may
/// not have today: tiny line boxes, a shadow, and a canvas drawing past its
/// rect.
#[test]
fn paint_beyond_a_layout_rect_is_not_culled() {
    let widget: WidgetNode<GalleryMessage> = column()
        .gap(30.0)
        .child(
            acmeui_widgets::label_builder("Ágjy {overflowing}")
                .font_size(40.0)
                .line_height(4.0)
                .underline()
                .build(),
        )
        .child(
            acmeui_widgets::label_builder("A line much wider than its narrow box")
                .w(Length::px(10.0))
                .h(Length::px(2.0))
                .build(),
        )
        .child(
            card()
                .variant(CardVariant::Elevated)
                .h(Length::px(20.0))
                .child(label("card"))
                .build(),
        )
        .child(
            canvas::<GalleryMessage>()
                .width(40.0)
                .height(10.0)
                .paint(|painter, rect, theme| {
                    painter.fill_rect(
                        Rect::new(
                            rect.origin.x.get(),
                            rect.origin.y.get() - 40.0,
                            8.0,
                            rect.size.height.get() + 80.0,
                        ),
                        theme_color(theme.colors.primary),
                    );
                })
                .build(),
        )
        // Marks stacked many times higher, and lower, than the line box.
        .child(label(format!("a{}", "\u{0301}".repeat(30))))
        .child(label(format!("a{}", "\u{0323}".repeat(30))))
        .child(button("overflow_button", "Button").on_click(GalleryMessage::DpiInfo))
        .child(separator())
        .child(acmeui_widgets::text_input("overflow_input").w(Length::px(100.0)))
        .child(
            scroll_view("overflow_scroll")
                .viewport_height(30.0)
                .child(label("first"))
                .child(label("second"))
                .child(label("third"))
                .build(),
        )
        .build();
    let mut g = gallery(0, false);
    let theme = g.current_theme();
    let layout = widget.to_layout_with_context(
        NodeId::new(1),
        &WidgetLayoutContext {
            body_font_size: theme.typography.body,
            body_line_height: theme.typography.body * theme.typography.line_height,
            label_font_size: theme.typography.label,
            control_height: 36.0,
            scale_factor: 1.0,
        },
    );
    let snapshot = g
        .layout
        .compute_with_text(&layout, (300.0, 900.0), &mut g.fonts, 1.0)
        .expect("layout");
    let clip = [0.0, 200.0, 300.0, 100.0];
    let mut paint = |scroll: f32| {
        let mut painter = Painter::new();
        painter.with_clip(Rect::new(clip[0], clip[1], clip[2], clip[3]), |painter| {
            let mut index = 0;
            render_content_painter(
                painter,
                &widget,
                &layout,
                &snapshot,
                &theme,
                1.0,
                scroll,
                clip,
                &mut index,
                None,
                None,
                &mut g.fonts,
                &mut g.atlas,
            );
        });
        painter.finish()
    };
    for half in -600..1400 {
        let scroll = half as f32 / 2.0;
        let uncut = without_culling(|| paint(scroll));
        let culled = paint(scroll);
        let window = [0.0, 0.0, 300.0, 900.0];
        assert_same_draws(
            &seen(&culled, 1.0, window),
            &seen(&uncut, 1.0, window),
            &format!("scroll {scroll}"),
        );
    }
}

/// Hit indices count the widgets that culling leaves unpainted. No Gallery
/// page has a button after its one activatable canvas, so build one here.
#[test]
fn culled_widgets_keep_their_hit_indices() {
    let widget: WidgetNode<GalleryMessage> = column()
        .gap(200.0)
        .child(
            canvas::<GalleryMessage>()
                .width(40.0)
                .height(20.0)
                .on_click(GalleryMessage::CanvasPing)
                .build(),
        )
        .child(
            acmeui_ui::foundations::collapsible("index_header")
                .title("Header")
                .on_toggle(GalleryMessage::CollapsibleToggle),
        )
        .child(button("index_above", "Above").on_click(GalleryMessage::DpiInfo))
        .child(button("index_target", "Target").on_click(GalleryMessage::DpiInfo))
        .build();
    let mut g = gallery(0, false);
    let theme = g.current_theme();
    let layout = widget.to_layout_with_context(
        NodeId::new(1),
        &WidgetLayoutContext {
            body_font_size: theme.typography.body,
            body_line_height: theme.typography.body * theme.typography.line_height,
            label_font_size: theme.typography.label,
            control_height: 36.0,
            scale_factor: 1.0,
        },
    );
    let snapshot = g
        .layout
        .compute_with_text(&layout, (300.0, 900.0), &mut g.fonts, 1.0)
        .expect("layout");
    let target = snapshot.get(layout.children[3].id).expect("target");
    let clip = [0.0, 0.0, 300.0, 40.0];
    let mut paint = |index_of: Option<usize>| {
        let mut painter = Painter::new();
        let mut index = 0;
        painter.with_clip(Rect::new(clip[0], clip[1], clip[2], clip[3]), |painter| {
            render_content_painter(
                painter,
                &widget,
                &layout,
                &snapshot,
                &theme,
                1.0,
                target.y - 5.0,
                clip,
                &mut index,
                index_of,
                None,
                &mut g.fonts,
                &mut g.atlas,
            );
        });
        (painter.finish(), index)
    };
    let window = [0.0, 0.0, 300.0, 40.0];
    let plain = seen(&paint(None).0, 1.0, window);
    let mut highlighted = 0;
    for hovered in 0..4 {
        let (uncut, uncut_count) = without_culling(|| paint(Some(hovered)));
        let (culled, culled_count) = paint(Some(hovered));
        assert_eq!(culled_count, uncut_count);
        let culled = seen(&culled, 1.0, window);
        highlighted += usize::from(culled.len() != plain.len() || culled != plain);
        assert_same_draws(
            &culled,
            &seen(&uncut, 1.0, window),
            &format!("hovered {hovered}"),
        );
    }
    // Only the target is in view, so exactly one index changes what is seen.
    assert_eq!(highlighted, 1);
}

/// [`CANVAS_MARGIN`] covers every canvas in the Gallery.
#[test]
fn gallery_canvases_paint_within_the_canvas_margin() {
    fn walk(
        widget: &WidgetNode<GalleryMessage>,
        layout: &LayoutNode,
        snapshot: &acmeui_layout::LayoutSnapshot,
        theme: &Theme,
        worst: &mut f32,
        canvases: &mut usize,
    ) {
        match widget {
            WidgetNode::Canvas(c) => {
                if let Some(r) = snapshot.get(layout.id)
                    && r.width > 0.0
                    && r.height > 0.0
                {
                    let mut painter = Painter::new();
                    paint_canvas_with_theme(
                        c,
                        Rect::new(r.x, r.y, r.width, r.height),
                        theme,
                        &mut painter,
                    );
                    *canvases += 1;
                    let everywhere = [-1e6, -1e6, 2e6, 2e6];
                    for (command, _) in seen(&painter.finish(), 1.0, everywhere) {
                        let [x, y, w, h] = match command {
                            DrawCommand::Quad(q) => [
                                q.rect.origin.x.get(),
                                q.rect.origin.y.get(),
                                q.rect.size.width.get(),
                                q.rect.size.height.get(),
                            ],
                            DrawCommand::Mesh { triangles, .. } => {
                                bounds(triangles.iter().flatten().map(|p| (p.x.get(), p.y.get())))
                            }
                            DrawCommand::Image(image) => [
                                image.rect.origin.x.get(),
                                image.rect.origin.y.get(),
                                image.rect.size.width.get(),
                                image.rect.size.height.get(),
                            ],
                            DrawCommand::BeginLayer(_) | DrawCommand::EndLayer => continue,
                            other => panic!("unmeasured canvas command {other:?}"),
                        };
                        *worst = worst
                            .max(r.x - x)
                            .max(r.y - y)
                            .max(x + w - (r.x + r.width))
                            .max(y + h - (r.y + r.height));
                    }
                }
            }
            WidgetNode::Tooltip(t) => walk(&t.child, layout, snapshot, theme, worst, canvases),
            WidgetNode::Popover(p) => {
                walk(&p.children[0], layout, snapshot, theme, worst, canvases)
            }
            WidgetNode::Tree(t) => {
                for (node, row) in t.visible_nodes().iter().zip(&layout.children) {
                    if let Some(content) = row.children.first() {
                        walk(&node.content, content, snapshot, theme, worst, canvases);
                    }
                }
            }
            _ => {
                for (w, l) in widget.children().iter().zip(&layout.children) {
                    walk(w, l, snapshot, theme, worst, canvases);
                }
            }
        }
    }
    let (mut worst, mut canvases) = (0.0_f32, 0);
    for viewport in VIEWPORTS {
        for category in 0..CATEGORIES.len() {
            let mut g = gallery(category, false);
            g.frame(context(viewport));
            let theme = g.current_theme();
            let description = g.description();
            let (root, snapshot) = g.last_frame_layout.as_ref().expect("layout");
            walk(
                &description,
                root,
                snapshot,
                &theme,
                &mut worst,
                &mut canvases,
            );
        }
    }
    println!("{canvases} canvases, furthest paint beyond a rect: {worst} px");
    assert!(canvases > 40, "{canvases}");
    assert!(worst < CANVAS_MARGIN / 2.0, "{worst}");
}
