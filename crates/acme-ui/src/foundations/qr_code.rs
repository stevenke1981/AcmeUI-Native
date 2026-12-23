//! A scannable QR code (Model 2).
//!
//! The value is encoded in the smallest version that fits, up to version 40,
//! at the chosen [`QrErrorCorrection`] level (M by default). The encoding mode
//! is chosen automatically (ROADMAP 132): digits use numeric mode, upper-case
//! letters, digits and ` $%*+-./:` alphanumeric mode, and anything else UTF-8
//! bytes. The modules are painted with the darker of the
//! theme's `foreground` and `surface_elevated` colours on the lighter one, so
//! the code stays dark-on-light (the polarity scanners expect) in every theme,
//! inside the four-module quiet zone the standard requires.
//!
//! A widget tree is rebuilt every frame, so the encoded symbols are kept in a
//! small bounded cache keyed by the value and the level (ROADMAP 235).
//!
//! The API shape aligns with the Ant Design QRCode component.

use super::qr_cache::symbol;
use crate::WidgetNode;
use acmeui_core::{Rect, WidgetKey};
use acmeui_widgets::painter_bridge::theme_color;
use acmeui_widgets::{canvas, stack};

/// Modules of light margin the standard requires around the symbol.
const QUIET_ZONE: usize = 4;

/// How much of a QR code can be damaged and still scan: about 7 % (L),
/// 15 % (M), 25 % (Q) or 30 % (H) of its codewords. A higher level holds less
/// data in the same version.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum QrErrorCorrection {
    L,
    #[default]
    M,
    Q,
    H,
}

/// Builder for a scannable QR code.
pub struct QRCodeBuilder<M> {
    pub id: WidgetKey,
    pub value: String,
    pub size: f32,
    /// The error-correction level (ROADMAP 132).
    pub error_correction: QrErrorCorrection,
    _phantom: std::marker::PhantomData<M>,
}

/// Creates a QR code that encodes `value`.
///
/// A value too long for version 40 at the chosen level (2,331 UTF-8 bytes at
/// M) does not fit; the widget then paints an empty frame and its accessible
/// label says so.
pub fn qr_code<M: Clone + 'static>(value: impl Into<String>) -> QRCodeBuilder<M> {
    QRCodeBuilder {
        id: WidgetKey::from("qr_code"),
        value: value.into(),
        size: 128.0,
        error_correction: QrErrorCorrection::M,
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> QRCodeBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }

    pub fn size(mut self, value: f32) -> Self {
        self.size = value;
        self
    }

    /// Set the error-correction level; the default is M.
    pub fn error_correction(mut self, level: QrErrorCorrection) -> Self {
        self.error_correction = level;
        self
    }
}

impl<M: Clone + 'static> From<QRCodeBuilder<M>> for WidgetNode<M> {
    fn from(b: QRCodeBuilder<M>) -> Self {
        let size = b.size.max(21.0);
        let symbol = symbol(b.value.as_bytes(), b.error_correction);
        let accessible = match symbol {
            Some(_) => format!("QR code: {}", b.value),
            None => format!(
                "QR code unavailable: the value is too long for error correction level {:?}",
                b.error_correction
            ),
        };
        let modules = symbol.as_ref().map_or(21, |s| s.modules);
        let runs = symbol.map(|s| s.runs);
        let canvas_node = canvas::<M>()
            .key(format!("{}_canvas", b.id.as_str()).as_str())
            .size(size, size)
            .accessible_label(accessible)
            .paint(move |painter, rect, theme| {
                let (a, b) = (theme.colors.foreground, theme.colors.surface_elevated);
                let (dark, light) = if a.relative_luminance() <= b.relative_luminance() {
                    (a, b)
                } else {
                    (b, a)
                };
                painter.rounded_rect_bordered(
                    rect,
                    6.0,
                    theme_color(light),
                    1.0,
                    theme_color(theme.colors.border),
                );

                let side = rect.size.width.get().min(rect.size.height.get());
                // Whole-pixel modules on whole-pixel origins keep every module
                // the same width; the remainder widens the quiet zone.
                let raw = side / (modules + 2 * QUIET_ZONE) as f32;
                let cell = if raw >= 1.0 { raw.floor() } else { raw };
                let inner = cell * modules as f32;
                let origin_x =
                    (rect.origin.x.get() + (rect.size.width.get() - inner) * 0.5).round();
                let origin_y =
                    (rect.origin.y.get() + (rect.size.height.get() - inner) * 0.5).round();
                let fg = theme_color(dark);
                for &(row, column, len) in runs.as_deref().unwrap_or_default() {
                    painter.fill_rect(
                        Rect::new(
                            origin_x + f32::from(column) * cell,
                            origin_y + f32::from(row) * cell,
                            cell * f32::from(len),
                            cell,
                        ),
                        fg,
                    );
                }
            })
            .build();

        stack::<M>()
            .key(b.id)
            .size(b.size, b.size)
            .child(canvas_node)
            .build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::{DrawCommand, Painter};
    use acmeui_theme::Theme;
    use acmeui_widgets::painter_bridge::paint_canvas_with_theme;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn the_label_names_the_encoded_value_or_says_it_does_not_fit() {
        let label = |value: &str| {
            let n: WidgetNode<()> = qr_code(value).into();
            let WidgetNode::Canvas(c) = &n.children()[0] else {
                panic!("expected Canvas")
            };
            c.accessible_label.clone()
        };
        assert_eq!(label("example").as_deref(), Some("QR code: example"));
        let unavailable = |level: &str| {
            format!("QR code unavailable: the value is too long for error correction level {level}")
        };
        assert_eq!(label(&"x".repeat(2332)), Some(unavailable("M")));
        // ROADMAP 132: the limit follows the level: 1,273 bytes fit 40-H, and
        // 2,332 fit 40-L.
        let at = |value: &str, level: QrErrorCorrection| {
            let n: WidgetNode<()> = qr_code(value).error_correction(level).into();
            let WidgetNode::Canvas(c) = &n.children()[0] else {
                panic!("expected Canvas")
            };
            c.accessible_label.clone().unwrap()
        };
        assert_eq!(
            at(&"x".repeat(1274), QrErrorCorrection::H),
            unavailable("H")
        );
        assert!(at(&"x".repeat(1273), QrErrorCorrection::H).starts_with("QR code: "));
        assert!(at(&"x".repeat(2332), QrErrorCorrection::L).starts_with("QR code: "));
    }

    /// ROADMAP 132: the painted code scans at every level, and the decoder
    /// reads back the chosen level.
    #[test]
    fn the_painted_code_scans_at_every_level() {
        let theme = Theme::light();
        for level in [
            QrErrorCorrection::L,
            QrErrorCorrection::M,
            QrErrorCorrection::Q,
            QrErrorCorrection::H,
        ] {
            let value = "https://acme-ui.native/levels";
            let (bits, text) = scan_at(value, 240.0, &theme, level);
            assert_eq!(text, value, "{level:?}");
            assert_eq!(u32::from(bits), level.format_bits(), "{level:?}");
        }
    }

    /// Paint the widget, rasterise its quads to greyscale and decode them.
    fn scan(value: &str, side: f32, theme: &Theme) -> String {
        scan_at(value, side, theme, QrErrorCorrection::M).1
    }

    /// `(level bits, text)` read back from the painted code at `level`.
    fn scan_at(value: &str, side: f32, theme: &Theme, level: QrErrorCorrection) -> (u16, String) {
        let node: WidgetNode<Msg> = qr_code(value).size(side).error_correction(level).into();
        let WidgetNode::Stack(stack) = &node else {
            panic!("expected Stack");
        };
        let WidgetNode::Canvas(c) = &stack.children[0] else {
            panic!("expected Canvas child");
        };
        let mut painter = Painter::new();
        paint_canvas_with_theme(c, Rect::new(0.0, 0.0, side, side), theme, &mut painter);
        let n = side as usize;
        let grey =
            |c: acmeui_core::Color| ((0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b) * 255.0) as u8;
        let mut pixels = vec![0u8; n * n];
        for command in painter.finish().commands() {
            let DrawCommand::Quad(q) = command else {
                continue;
            };
            let (x0, y0) = (q.rect.origin.x.get(), q.rect.origin.y.get());
            let (x1, y1) = (x0 + q.rect.size.width.get(), y0 + q.rect.size.height.get());
            let b = q.border_width;
            for y in 0..n {
                for x in 0..n {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    if px < x0 || px >= x1 || py < y0 || py >= y1 {
                        continue;
                    }
                    let edge = px < x0 + b || px >= x1 - b || py < y0 + b || py >= y1 - b;
                    pixels[y * n + x] = grey(if edge { q.border_color } else { q.color });
                }
            }
        }
        let (_, bits, text) = super::super::qr_encode::test_support::decode(n, n, &pixels);
        (bits, text)
    }

    #[test]
    fn the_painted_code_scans_dark_on_light_in_every_theme() {
        for name in acmeui_theme::packs::available_themes() {
            for mode in [
                acmeui_theme::ThemeMode::Light,
                acmeui_theme::ThemeMode::Dark,
            ] {
                let theme = acmeui_theme::packs::theme_by_name(name, mode).expect("pack");
                for (value, side) in [("https://acme-ui.native", 128.0), ("繁體中文 · 掃描", 96.0)]
                {
                    assert_eq!(scan(value, side, &theme), value, "{name} {mode:?}");
                }
            }
        }
    }

    #[test]
    fn a_long_value_still_scans_at_a_larger_size() {
        let value = "https://acme-ui.native/docs/components/qr-code?".repeat(8);
        assert_eq!(scan(&value, 480.0, &Theme::dark()), value);
    }

    /// ROADMAP 235: rebuilding the tree every frame encodes each value once,
    /// and the rebuilt widget paints the same modules.
    #[test]
    fn repeated_builds_encode_once() {
        use super::super::qr_cache::test_support::encodes;
        let paint = |node: WidgetNode<Msg>| {
            let WidgetNode::Canvas(c) = &node.children()[0] else {
                panic!("expected Canvas")
            };
            let mut painter = Painter::new();
            paint_canvas_with_theme(
                c,
                Rect::new(0.0, 0.0, 128.0, 128.0),
                &Theme::light(),
                &mut painter,
            );
            (c.accessible_label.clone(), painter.finish())
        };
        let build = || paint(qr_code("https://acme-ui.native/frames").into());
        let start = encodes();
        let first = build();
        for _ in 0..10 {
            let again = build();
            assert_eq!(again.0, first.0);
            assert_eq!(again.1.commands(), first.1.commands());
        }
        assert_eq!(encodes() - start, 1);
        // The size is not part of the key; the level is.
        let _: WidgetNode<Msg> = qr_code("https://acme-ui.native/frames").size(512.0).into();
        assert_eq!(encodes() - start, 1);
        let _: WidgetNode<Msg> = qr_code("https://acme-ui.native/frames")
            .error_correction(QrErrorCorrection::H)
            .into();
        assert_eq!(encodes() - start, 2);
        // "Does not fit" is remembered too.
        let too_long = "x".repeat(2_500);
        for _ in 0..3 {
            let _: WidgetNode<Msg> = qr_code(too_long.as_str()).into();
        }
        assert_eq!(encodes() - start, 3);
    }

    #[test]
    fn qr_code_produces_stack() {
        let node: WidgetNode<Msg> = qr_code("https://example.com").into();
        assert!(matches!(node, WidgetNode::Stack(_)));
    }

    #[test]
    fn qr_code_default_size() {
        let b = qr_code::<Msg>("test");
        assert_eq!(b.size, 128.0);
    }

    #[test]
    fn qr_code_custom_size() {
        let b = qr_code::<Msg>("x").size(256.0);
        assert_eq!(b.size, 256.0);
    }

    #[test]
    fn qr_code_canvas_paints_deterministic_modules_using_theme() {
        let node: WidgetNode<Msg> = qr_code("https://acme.ui").size(128.0).into();
        let WidgetNode::Stack(stack) = &node else {
            panic!("expected Stack");
        };
        let WidgetNode::Canvas(c) = &stack.children[0] else {
            panic!("expected Canvas child");
        };

        let mut light_painter = Painter::new();
        paint_canvas_with_theme(
            c,
            Rect::new(0.0, 0.0, 128.0, 128.0),
            &Theme::light(),
            &mut light_painter,
        );
        let light_scene = light_painter.finish();

        let mut dark_painter = Painter::new();
        paint_canvas_with_theme(
            c,
            Rect::new(0.0, 0.0, 128.0, 128.0),
            &Theme::dark(),
            &mut dark_painter,
        );
        let dark_scene = dark_painter.finish();

        let light_quads: Vec<_> = light_scene
            .commands()
            .iter()
            .filter_map(|cmd| match cmd {
                DrawCommand::Quad(q) => Some(q),
                _ => None,
            })
            .collect();
        let dark_quads: Vec<_> = dark_scene
            .commands()
            .iter()
            .filter_map(|cmd| match cmd {
                DrawCommand::Quad(q) => Some(q),
                _ => None,
            })
            .collect();

        assert!(light_quads.len() > 80);
        assert_eq!(light_quads.len(), dark_quads.len());
        assert_ne!(light_quads[1].color, dark_quads[1].color);
    }
}
