//! A scannable QR code (Model 2, byte mode, error-correction level M).
//!
//! The value is encoded as UTF-8 bytes in the smallest version that fits, up
//! to version 40 (2,331 bytes). The modules are painted with the darker of the
//! theme's `foreground` and `surface_elevated` colours on the lighter one, so
//! the code stays dark-on-light (the polarity scanners expect) in every theme,
//! inside the four-module quiet zone the standard requires.
//!
//! The API shape aligns with the Ant Design QRCode component.

use super::qr_encode::{QrMatrix, encode};
use crate::WidgetNode;
use acmeui_core::{Rect, WidgetKey};
use acmeui_widgets::painter_bridge::theme_color;
use acmeui_widgets::{canvas, stack};

/// Modules of light margin the standard requires around the symbol.
const QUIET_ZONE: usize = 4;

/// Builder for a scannable QR code.
pub struct QRCodeBuilder<M> {
    pub id: WidgetKey,
    pub value: String,
    pub size: f32,
    _phantom: std::marker::PhantomData<M>,
}

/// Creates a QR code that encodes `value`.
///
/// A value longer than 2,331 UTF-8 bytes does not fit in a QR code; the
/// widget then paints an empty frame and its accessible label says so.
pub fn qr_code<M: Clone + 'static>(value: impl Into<String>) -> QRCodeBuilder<M> {
    QRCodeBuilder {
        id: WidgetKey::from("qr_code"),
        value: value.into(),
        size: 128.0,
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
}

/// Dark runs of each row, as `(row, first column, length)`.
fn dark_runs(matrix: &QrMatrix) -> Vec<(usize, usize, usize)> {
    let mut runs = Vec::new();
    for row in 0..matrix.size {
        let mut column = 0;
        while column < matrix.size {
            if matrix.dark(row, column) {
                let start = column;
                while column < matrix.size && matrix.dark(row, column) {
                    column += 1;
                }
                runs.push((row, start, column - start));
            } else {
                column += 1;
            }
        }
    }
    runs
}

impl<M: Clone + 'static> From<QRCodeBuilder<M>> for WidgetNode<M> {
    fn from(b: QRCodeBuilder<M>) -> Self {
        let size = b.size.max(21.0);
        let matrix = encode(b.value.as_bytes());
        let accessible = match matrix {
            Some(_) => format!("QR code: {}", b.value),
            None => "QR code unavailable: the value is longer than 2,331 bytes".to_string(),
        };
        let runs = matrix.as_ref().map(dark_runs).unwrap_or_default();
        let modules = matrix.as_ref().map_or(21, |m| m.size);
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
                for &(row, column, len) in &runs {
                    painter.fill_rect(
                        Rect::new(
                            origin_x + column as f32 * cell,
                            origin_y + row as f32 * cell,
                            cell * len as f32,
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
        assert_eq!(
            label(&"x".repeat(2332)).as_deref(),
            Some("QR code unavailable: the value is longer than 2,331 bytes")
        );
    }

    /// Paint the widget, rasterise its quads to greyscale and decode them.
    fn scan(value: &str, side: f32, theme: &Theme) -> String {
        let node: WidgetNode<Msg> = qr_code(value).size(side).into();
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
        super::super::qr_encode::test_support::decode(n, n, &pixels).2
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
