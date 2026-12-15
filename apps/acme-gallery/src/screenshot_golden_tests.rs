//! Gallery screenshot goldens.
//!
//! Whole Gallery frames are rendered by the CPU renderer at a fixed 1100×700
//! logical viewport and scale 1.0, then compared with committed PNG fixtures in
//! `tests/golden/`. Text uses only the bundled Noto Sans Regular
//! (`tests/fonts`, SIL OFL 1.1) through `FontSystem::with_fonts`, so no host
//! font is involved. Glyphs Noto Sans lacks (CJK, emoji, some symbols) render
//! as the font's missing-glyph box on every OS; the goldens do not cover how
//! those scripts look with real system fonts.
//!
//! Regenerate fixtures only after an intentional visual change:
//!
//! ```text
//! ACME_BLESS_GOLDEN=1 cargo test --locked -p acme-ui-gallery screenshot_golden
//! ```
//!
//! On mismatch the rendered frame is written to
//! `target/gallery-golden-actual/<name>.png` and a red difference mask to
//! `<name>.diff.png`.

use super::*;
use acmeui_render_cpu::CpuRenderer;
use std::io::Cursor;
use std::path::{Path, PathBuf};

const WIDTH: u32 = 1100;
const HEIGHT: u32 = 700;
/// Maximum per-channel difference (0..=255) that still counts as equal.
const CHANNEL_TOLERANCE: u8 = 2;
/// Pixels allowed past `CHANNEL_TOLERANCE` before a page fails.
const MAX_DIFFERING_PIXELS: usize = 0;
const BLESS_ENV: &str = "ACME_BLESS_GOLDEN";
const BLESS_COMMAND: &str =
    "ACME_BLESS_GOLDEN=1 cargo test --locked -p acme-ui-gallery screenshot_golden";
const NOTO_SANS: &[u8] = include_bytes!("../tests/fonts/NotoSans-Regular.ttf");

struct Case {
    name: &'static str,
    category: usize,
    dark: bool,
    /// Page scroll offset in logical pixels, applied after the first frame.
    scroll: f32,
}

const CASES: &[Case] = &[
    Case {
        name: "design_system_dark",
        category: 0,
        dark: true,
        scroll: 0.0,
    },
    Case {
        name: "foundations_light",
        category: 1,
        dark: false,
        scroll: 0.0,
    },
    Case {
        name: "charts_light",
        category: 6,
        dark: false,
        scroll: 0.0,
    },
    // Pie, Donut and Area charts are drawn as triangle meshes.
    Case {
        name: "charts_meshes_light",
        category: 6,
        dark: false,
        scroll: 900.0,
    },
    Case {
        name: "mobile_start_light",
        category: CATEGORIES.len() - 1,
        dark: false,
        scroll: 0.0,
    },
];

struct Frame {
    rgb: Vec<u8>,
    glyphs: usize,
    /// Pixels that change when the frame's text commands are left out.
    text_pixels: usize,
}

fn to_rgb(cpu: &CpuRenderer) -> Vec<u8> {
    cpu.pixels()
        .iter()
        .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
        .collect()
}

fn context() -> FrameContext {
    FrameContext {
        window: WindowId(1),
        logical_width: WIDTH as f32,
        logical_height: HEIGHT as f32,
        scale_factor: 1.0,
    }
}

fn render(case: &Case) -> Frame {
    let mut gallery = Gallery::new();
    gallery.fonts = FontSystem::with_fonts([NOTO_SANS.to_vec()]);
    assert_eq!(gallery.fonts.diagnostics().system_faces, 1);
    gallery.selected_category = case.category;
    gallery.dark = case.dark;
    // The first frame measures scroll extents; capture the settled second one.
    // Both go through one renderer: the second frame reuses glyphs the first
    // uploaded and carries no atlas uploads of its own.
    let mut cpu = CpuRenderer::new(WIDTH, HEIGHT, 1.0).expect("valid golden size");
    cpu.render_scene(&gallery.frame(context()))
        .expect("first gallery scene renders");
    gallery.scroll = case.scroll.min(gallery.max_scroll);
    let scene = gallery.frame(context());
    let glyphs = scene
        .commands()
        .iter()
        .map(|command| match command {
            DrawCommand::Text(text) => text.glyphs.len(),
            _ => 0,
        })
        .sum();
    cpu.render_scene(&scene).expect("gallery scene renders");
    let rgb = to_rgb(&cpu);

    let mut without_text = acmeui_core::Scene::with_clear(scene.clear_color());
    for command in scene.commands() {
        if !matches!(command, DrawCommand::Text(_)) {
            without_text.push(command.clone());
        }
    }
    let mut cpu = CpuRenderer::new(WIDTH, HEIGHT, 1.0).expect("valid golden size");
    cpu.render_scene(&without_text)
        .expect("text-free gallery scene renders");
    let text_pixels = rgb
        .chunks(3)
        .zip(to_rgb(&cpu).chunks(3))
        .filter(|(with, without)| with != without)
        .count();
    Frame {
        rgb,
        glyphs,
        text_pixels,
    }
}

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fixture_path(name: &str) -> PathBuf {
    crate_dir()
        .join("tests")
        .join("golden")
        .join(format!("{name}.png"))
}

fn actual_dir() -> PathBuf {
    crate_dir()
        .join("..")
        .join("..")
        .join("target")
        .join("gallery-golden-actual")
}

fn encode_png(rgb: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, WIDTH, HEIGHT);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    let mut writer = encoder.write_header().expect("png header");
    writer.write_image_data(rgb).expect("png data");
    writer.finish().expect("png finish");
    out
}

fn decode_png(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let decoder = png::Decoder::new(Cursor::new(bytes));
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let size = reader
        .output_buffer_size()
        .ok_or("fixture is too large to decode")?;
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    if (info.width, info.height) != (WIDTH, HEIGHT)
        || info.color_type != png::ColorType::Rgb
        || info.bit_depth != png::BitDepth::Eight
    {
        return Err(format!(
            "fixture is {}x{} {:?}/{:?}; expected {WIDTH}x{HEIGHT} RGB8",
            info.width, info.height, info.color_type, info.bit_depth
        ));
    }
    buf.truncate(info.buffer_size());
    Ok(buf)
}

fn write(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().expect("file has a parent")).expect("create dir");
    std::fs::write(path, bytes).expect("write file");
}

/// Returns `None` when equal within tolerance, else a report and a diff mask.
fn compare(expected: &[u8], actual: &[u8]) -> Option<(String, Vec<u8>)> {
    let mut differing = 0;
    let mut max_delta = 0;
    let mut first = None;
    let mut mask = vec![0; actual.len()];
    for (index, (e, a)) in expected.chunks(3).zip(actual.chunks(3)).enumerate() {
        let delta = e.iter().zip(a).map(|(e, a)| e.abs_diff(*a)).max().unwrap();
        max_delta = max_delta.max(delta);
        if delta > CHANNEL_TOLERANCE {
            differing += 1;
            first.get_or_insert(index);
            mask[index * 3] = 255;
        } else {
            let gray = (a[0] as u16 + a[1] as u16 + a[2] as u16) / 12;
            mask[index * 3..index * 3 + 3].fill(gray as u8);
        }
    }
    (differing > MAX_DIFFERING_PIXELS).then(|| {
        let first = first.unwrap_or(0) as u32;
        (
            format!(
                "{differing} pixels differ by more than {CHANNEL_TOLERANCE} (max {max_delta}); \
                 first at ({}, {})",
                first % WIDTH,
                first / WIDTH
            ),
            mask,
        )
    })
}

#[test]
fn screenshot_golden_gallery_pages_match_fixtures() {
    let bless = std::env::var(BLESS_ENV).is_ok_and(|v| v == "1");
    let mut failures = Vec::new();
    for case in CASES {
        let frame = render(case);
        // Guard against blessing a blank page or one drawn without the font.
        assert!(
            frame.glyphs > 200,
            "{}: only {} glyphs",
            case.name,
            frame.glyphs
        );
        assert!(
            frame.text_pixels > 2_000,
            "{}: text paints only {} pixels",
            case.name,
            frame.text_pixels
        );
        let background = &frame.rgb[..3];
        let painted = frame
            .rgb
            .chunks(3)
            .filter(|pixel| *pixel != background)
            .count();
        assert!(
            painted * 20 > (WIDTH * HEIGHT) as usize,
            "{}: only {painted} pixels differ from the corner colour",
            case.name
        );

        let fixture = fixture_path(case.name);
        if bless {
            write(&fixture, &encode_png(&frame.rgb));
            continue;
        }
        let expected = match std::fs::read(&fixture) {
            Ok(bytes) => decode_png(&bytes)
                .unwrap_or_else(|e| panic!("{}: bad fixture: {e}", fixture.display())),
            Err(e) => {
                failures.push(format!(
                    "{}: missing fixture {} ({e}); run `{BLESS_COMMAND}`",
                    case.name,
                    fixture.display()
                ));
                continue;
            }
        };
        if let Some((report, mask)) = compare(&expected, &frame.rgb) {
            let dir = actual_dir();
            write(
                &dir.join(format!("{}.png", case.name)),
                &encode_png(&frame.rgb),
            );
            write(
                &dir.join(format!("{}.diff.png", case.name)),
                &encode_png(&mask),
            );
            failures.push(format!(
                "{}: {report}; actual frame in {}",
                case.name,
                dir.display()
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "Gallery screenshot goldens differ:\n{}\nIf the change is intended, run `{BLESS_COMMAND}`.",
        failures.join("\n")
    );
}

#[test]
fn screenshot_golden_frames_are_deterministic() {
    let case = &CASES[2];
    assert_eq!(render(case).rgb, render(case).rgb);
}

#[test]
fn screenshot_golden_compare_flags_a_single_changed_pixel() {
    let expected = vec![10; (WIDTH * HEIGHT * 3) as usize];
    let mut actual = expected.clone();
    assert!(compare(&expected, &actual).is_none());
    actual[3 * (WIDTH as usize + 5) + 1] = 10 + CHANNEL_TOLERANCE;
    assert!(compare(&expected, &actual).is_none());
    actual[3 * (WIDTH as usize + 5) + 1] = 11 + CHANNEL_TOLERANCE;
    let (report, mask) = compare(&expected, &actual).expect("difference is reported");
    assert!(report.contains("first at (5, 1)"), "{report}");
    assert_eq!(&mask[3 * (WIDTH as usize + 5)..][..3], &[255, 0, 0]);
}
