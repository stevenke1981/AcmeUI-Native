//! The central [`Style`] struct that accumulates all visual and layout properties.
//!
//! A `Style` is built by chaining methods from the [`Styled`](crate::Styled) trait
//! and then applied to a widget during layout / rendering.

use crate::color::ColorToken;
pub use acmeui_layout::TextAlign;

/// A line drawn with a label's text (ROADMAP 130).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextDecoration {
    #[default]
    None,
    /// A line under the text.
    Underline,
    /// A line through the middle of the text.
    Strikethrough,
}

impl TextDecoration {
    /// The line's rectangle `[x, y, width, height]` for one line of text
    /// from `x_start` to `x_end` on `baseline`, at `font_size`; `None` for
    /// no decoration. The line is at least one logical pixel thick.
    pub fn line_rect(
        self,
        x_start: f32,
        x_end: f32,
        baseline: f32,
        font_size: f32,
    ) -> Option<[f32; 4]> {
        let thickness = (font_size / 14.0).max(1.0);
        let top = match self {
            Self::None => return None,
            Self::Underline => baseline + font_size * 0.1,
            // Through the middle of the lowercase letters.
            Self::Strikethrough => baseline - font_size * 0.3 - thickness / 2.0,
        };
        Some([x_start, top, (x_end - x_start).max(0.0), thickness])
    }
}
use acmeui_layout::{AlignItems, Edges, JustifyContent, LayoutKind, LayoutStyle, Length, Overflow};

/// Shadow descriptor (offset + blur + color).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowDef {
    /// Horizontal offset in logical pixels.
    pub offset_x: f32,
    /// Vertical offset in logical pixels.
    pub offset_y: f32,
    /// Blur radius in logical pixels.
    pub blur: f32,
    /// Shadow colour (theme‑aware).
    pub color: ColorToken,
}

impl ShadowDef {
    /// Create a new shadow definition.
    pub const fn new(offset_x: f32, offset_y: f32, blur: f32, color: ColorToken) -> Self {
        Self {
            offset_x,
            offset_y,
            blur,
            color,
        }
    }
}

/// Represents the display behaviour of a widget — analogous to CSS `display`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Display {
    /// The default flex behaviour (row / column / stack).
    #[default]
    Flex,
    /// The element is not displayed and takes no space.
    None,
}

/// Font weight — analogous to CSS `font-weight`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FontWeight {
    /// Thin (100).
    Thin,
    /// ExtraLight (200).
    ExtraLight,
    /// Light (300).
    Light,
    /// Normal (400).
    #[default]
    Normal,
    /// Medium (500).
    Medium,
    /// SemiBold (600).
    SemiBold,
    /// Bold (700).
    Bold,
    /// ExtraBold (800).
    ExtraBold,
    /// Black (900).
    Black,
}

/// Accumulated visual and layout properties.
///
/// All fields are `Option` so that a default `Style` is empty; only explicitly
/// set properties override the widget's built‑in defaults.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Style {
    // ── Sizing ───────────────────────────────────────────────────
    /// Explicit width override.
    pub width: Option<Length>,
    /// Explicit height override.
    pub height: Option<Length>,
    /// Minimum width.
    pub min_width: Option<Length>,
    /// Minimum height.
    pub min_height: Option<Length>,
    /// Maximum width.
    pub max_width: Option<Length>,
    /// Maximum height.
    pub max_height: Option<Length>,

    // ── Spacing ──────────────────────────────────────────────────
    /// Padding — inner spacing on all four sides.
    pub padding: Option<Edges>,
    /// Margin — outer spacing on all four sides.
    pub margin: Option<Edges>,
    /// Gap between children (for flex containers).
    pub gap: Option<f32>,

    // ── Flex ─────────────────────────────────────────────────────
    /// Flex grow factor.
    pub flex_grow: Option<f32>,
    /// Flex shrink factor.
    pub flex_shrink: Option<f32>,
    /// Override flex line wrapping.
    pub flex_wrap: Option<bool>,
    /// Main-axis distribution of spare space in a flex container.
    pub justify_content: Option<JustifyContent>,
    /// Cross-axis placement of children in a flex container.
    pub align_items: Option<AlignItems>,

    // ── Display / Layout kind ────────────────────────────────────
    /// The layout kind (row / column / stack).
    pub display: Option<Display>,
    /// The flex layout kind when display is `Flex`.
    pub layout_kind: Option<LayoutKind>,

    // ── Visual ───────────────────────────────────────────────────
    /// Background colour / fill.
    pub background: Option<ColorToken>,
    /// Opacity (0.0 – 1.0).
    pub opacity: Option<f32>,

    // ── Border ───────────────────────────────────────────────────
    /// Border colour.
    pub border_color: Option<ColorToken>,
    /// Border width in logical pixels.
    pub border_width: Option<f32>,
    /// Corner radius in logical pixels.
    pub border_radius: Option<f32>,

    // ── Shadow ───────────────────────────────────────────────────
    /// Drop shadow.
    pub shadow: Option<ShadowDef>,

    // ── Typography ───────────────────────────────────────────────
    /// Font size in logical pixels.
    pub font_size: Option<f32>,
    /// Font weight.
    pub font_weight: Option<FontWeight>,
    /// Line height (ratio × font_size).
    pub line_height: Option<f32>,
    /// Text colour.
    pub text_color: Option<ColorToken>,
    /// Text alignment.
    pub text_align: Option<TextAlign>,
    /// Allow a single-line label to shrink and show an ellipsis.
    pub truncate: Option<bool>,

    // ── Overflow ─────────────────────────────────────────────────
    pub overflow: Option<Overflow>,

    // ── Accessibility ────────────────────────────────────────────
    /// State reported to assistive technology (ROADMAP 126). Boxed, so a
    /// style without it costs one pointer; see [`Style::access_mut`].
    pub access: Option<Box<crate::AccessState>>,
}

impl Style {
    /// Create an empty `Style` (equivalent to `Default`).
    pub fn new() -> Self {
        Self::default()
    }

    /// Merge `other` into `self`.  Where `other` has a `Some` value, it
    /// overwrites `self`.
    pub fn merge(&mut self, other: &Self) {
        macro_rules! merge_opt {
            ($field:ident) => {
                if let Some(v) = other.$field {
                    self.$field = Some(v);
                }
            };
        }
        merge_opt!(width);
        merge_opt!(height);
        merge_opt!(min_width);
        merge_opt!(min_height);
        merge_opt!(max_width);
        merge_opt!(max_height);
        merge_opt!(padding);
        merge_opt!(margin);
        merge_opt!(gap);
        merge_opt!(flex_grow);
        merge_opt!(flex_shrink);
        merge_opt!(flex_wrap);
        merge_opt!(justify_content);
        merge_opt!(align_items);
        merge_opt!(display);
        merge_opt!(layout_kind);
        merge_opt!(background);
        merge_opt!(opacity);
        merge_opt!(border_color);
        merge_opt!(border_width);
        merge_opt!(border_radius);
        merge_opt!(shadow);
        merge_opt!(font_size);
        merge_opt!(font_weight);
        merge_opt!(line_height);
        merge_opt!(text_color);
        merge_opt!(text_align);
        merge_opt!(truncate);
        merge_opt!(overflow);
        if let Some(other) = &other.access {
            self.access_mut().merge(other);
        }
    }

    /// The accessibility state, created empty on first use.
    pub fn access_mut(&mut self) -> &mut crate::AccessState {
        self.access.get_or_insert_with(Box::default)
    }

    /// Apply this style's layout‑relevant fields to a [`LayoutStyle`], taking
    /// `self` by value (consume‑and‑apply).
    ///
    /// Each `Some` field in `self` overrides the corresponding field in `base`.
    pub fn apply_to_layout(self, base: &mut LayoutStyle) {
        macro_rules! apply_opt {
            ($field:ident) => {
                if let Some(v) = self.$field {
                    base.$field = v;
                }
            };
        }
        apply_opt!(width);
        apply_opt!(height);
        apply_opt!(min_width);
        apply_opt!(min_height);
        apply_opt!(max_width);
        apply_opt!(max_height);
        apply_opt!(gap);
        apply_opt!(flex_grow);
        apply_opt!(flex_shrink);
        apply_opt!(flex_wrap);
        apply_opt!(justify_content);
        apply_opt!(align_items);
        apply_opt!(overflow);
        if self.text_align.is_some() {
            base.text_align = self.text_align;
        }

        if let Some(p) = self.padding {
            base.padding = p;
        }
        if let Some(m) = self.margin {
            base.margin = m;
        }
        if let Some(kind) = self.layout_kind {
            base.kind = kind;
        }
    }

    /// Return the resolved padding, or `Edges::default()`.
    pub fn resolved_padding(&self) -> Edges {
        self.padding.unwrap_or_default()
    }

    /// Return the resolved margin, or `Edges::default()`.
    pub fn resolved_margin(&self) -> Edges {
        self.margin.unwrap_or_default()
    }

    /// Return `true` if this style has no overrides set.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

// ── Builder helpers ─────────────────────────────────────────────────

impl Style {
    /// Convenience: create a `Style` with `padding` set.
    pub fn with_padding(mut self, edges: Edges) -> Self {
        self.padding = Some(edges);
        self
    }

    /// Convenience: create a `Style` with uniform padding.
    pub fn with_padding_all(value: f32) -> Self {
        Self {
            padding: Some(Edges::all(value)),
            ..Self::default()
        }
    }

    /// Convenience: create a `Style` with `gap` set.
    pub fn with_gap(value: f32) -> Self {
        Self {
            gap: Some(value),
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ROADMAP 130: underline sits below the baseline, strikethrough
    /// through the letters, and both span the line at least 1 px thick.
    #[test]
    fn decoration_lines_sit_under_and_through_the_text() {
        assert_eq!(TextDecoration::None.line_rect(0.0, 50.0, 20.0, 14.0), None);
        let [x, y, w, h] = TextDecoration::Underline
            .line_rect(4.0, 54.0, 20.0, 14.0)
            .unwrap();
        assert_eq!((x, w), (4.0, 50.0));
        assert!(y > 20.0 && y < 20.0 + 14.0 * 0.25 && h >= 1.0, "{y} {h}");
        let [_, y, _, h] = TextDecoration::Strikethrough
            .line_rect(4.0, 54.0, 20.0, 14.0)
            .unwrap();
        assert!(y < 20.0 && y > 20.0 - 14.0 * 0.6 && h >= 1.0, "{y} {h}");
        let [_, _, _, h] = TextDecoration::Underline
            .line_rect(0.0, 10.0, 40.0, 42.0)
            .unwrap();
        assert!(h > 1.0, "thicker at large sizes");
    }

    #[test]
    fn default_style_is_empty() {
        assert!(Style::new().is_empty());
    }

    #[test]
    fn merge_overwrites_fields() {
        let mut s = Style::new();
        s.width = Some(Length::px(100.0));
        let other = Style {
            height: Some(Length::px(200.0)),
            ..Style::default()
        };
        s.merge(&other);
        assert_eq!(s.width, Some(Length::px(100.0)));
        assert_eq!(s.height, Some(Length::px(200.0)));
    }

    #[test]
    fn apply_to_layout_sets_fields() {
        let s = Style {
            width: Some(Length::px(320.0)),
            padding: Some(Edges::all(16.0)),
            ..Style::default()
        };
        let mut ls = LayoutStyle::default();
        s.apply_to_layout(&mut ls);
        assert_eq!(ls.width, Length::px(320.0));
        assert_eq!(ls.padding, Edges::all(16.0));
    }
}
