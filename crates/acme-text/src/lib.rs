//! Text shaping and renderer-neutral glyph atlas preparation for AcmeUI.
#![forbid(unsafe_op_in_unsafe_fn)]

mod atlas;
mod shape_cache;

use std::collections::HashSet;

use cosmic_text::{
    Attrs, Buffer, CacheKey, Family, FontSystem as CosmicFontSystem, Metrics, Shaping,
    Style as FontStyle, SwashCache, SwashContent, Weight, Wrap,
};

use atlas::RasterizedGlyph;
pub use atlas::{AtlasFormat, AtlasUpload, GlyphAtlas, GlyphAtlasConfig};
use shape_cache::{ShapeCache, ShapeKey};

/// A renderer-neutral text style expressed in logical pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct TextStyle {
    pub font_size: f32,
    pub line_height: f32,
    pub family: String,
    /// Bold weight (700) instead of normal (400). Falls back through the font system
    /// when the family has no bold face.
    pub bold: bool,
    /// Italic style. Falls back through the font system when no italic face exists.
    pub italic: bool,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            font_size: 16.0,
            line_height: 20.0,
            family: "sans-serif".into(),
            bold: false,
            italic: false,
        }
    }
}

/// Map a [`TextStyle`] onto cosmic-text attributes (family, weight, style).
fn style_attrs<'a>(style: &'a TextStyle, default_family: Option<&'a str>) -> Attrs<'a> {
    let family = style.family.trim();
    let family = match family {
        "" | "sans-serif" => default_family.unwrap_or(family),
        _ => family,
    };
    let attrs = match family {
        "" | "sans-serif" => Attrs::new().family(Family::SansSerif),
        "monospace" => Attrs::new().family(Family::Monospace),
        "serif" => Attrs::new().family(Family::Serif),
        name => Attrs::new().family(Family::Name(name)),
    };
    let attrs = if style.bold {
        attrs.weight(Weight::BOLD)
    } else {
        attrs
    };
    if style.italic {
        attrs.style(FontStyle::Italic)
    } else {
        attrs
    }
}

/// Constraints for shaping. `max_width` is in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextConstraints {
    pub max_width: Option<f32>,
    pub wrap: TextWrap,
}

impl Default for TextConstraints {
    fn default() -> Self {
        Self {
            max_width: None,
            wrap: TextWrap::WordOrGlyph,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextWrap {
    None,
    Word,
    Glyph,
    WordOrGlyph,
}

/// One positioned glyph. Coordinates are logical pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapedGlyph {
    pub line: usize,
    pub byte_range: std::ops::Range<usize>,
    pub x: f32,
    pub y: f32,
    pub advance: f32,
}

#[derive(Clone, Debug)]
pub struct TextLayout {
    pub width: f32,
    pub height: f32,
    pub line_count: usize,
    /// Distance from the top of the layout to the first baseline.
    pub baseline: f32,
    pub glyphs: Vec<ShapedGlyph>,
    pub(crate) raster_glyphs: Vec<RasterGlyph>,
}

impl TextLayout {
    /// Each visual line's ink extent and baseline, as `(x_start, x_end,
    /// baseline)` in line order, with the baseline measured from the top of
    /// the layout. Hosts draw underline and strikethrough along these
    /// (ROADMAP 130). Lines without glyphs are left out.
    pub fn line_extents(&self) -> Vec<(f32, f32, f32)> {
        // Group by baseline: `ShapedGlyph::line` is the source line, which
        // every visual line of a wrapped paragraph shares.
        let mut lines: Vec<(f32, f32, f32)> = Vec::new();
        for glyph in &self.glyphs {
            match lines.last_mut() {
                Some(line) if (line.2 - glyph.y).abs() < 0.01 => {
                    line.0 = line.0.min(glyph.x);
                    line.1 = line.1.max(glyph.x + glyph.advance);
                }
                _ => lines.push((glyph.x, glyph.x + glyph.advance, glyph.y)),
            }
        }
        lines
    }
}

#[derive(Clone, Copy, Debug)]
struct RasterGlyph {
    cache_key: CacheKey,
    x: i32,
    y: i32,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FallbackDiagnostics {
    pub system_faces: usize,
    pub distinct_fonts_used: usize,
    pub missing_glyphs: usize,
    pub atlas_full_glyphs: usize,
    pub used_multiple_fonts: bool,
}

/// Owns the system font database and rasterizer. Third-party types remain private.
pub struct FontSystem {
    inner: CosmicFontSystem,
    rasterizer: SwashCache,
    diagnostics: FallbackDiagnostics,
    default_family: Option<String>,
    shape_calls: u64,
    shape_cache: ShapeCache,
}

/// Where a shaping result lives: in the cache, or owned when too large to keep.
enum Shaped {
    Cached(u64),
    Owned(TextLayout),
}

impl Default for FontSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl FontSystem {
    pub fn new() -> Self {
        let inner = CosmicFontSystem::new();
        let system_faces = inner.db().faces().count();
        Self {
            inner,
            rasterizer: SwashCache::new(),
            diagnostics: FallbackDiagnostics {
                system_faces,
                ..FallbackDiagnostics::default()
            },
            default_family: None,
            shape_calls: 0,
            shape_cache: ShapeCache::default(),
        }
    }

    /// Build a font system that uses only the given font files (TrueType,
    /// OpenType or collections) and never reads the host's installed fonts.
    ///
    /// Shaping and rasterizing then give the same glyphs on every machine, which
    /// is what pixel goldens and apps that ship their own fonts need. The generic
    /// families (`sans-serif`, `serif`, `monospace`, `cursive`, `fantasy`) map to
    /// the first loaded family. Data that is not a font is skipped; with no usable
    /// font, text shapes to an empty layout. The locale is fixed to `en-US`.
    pub fn with_fonts(fonts: impl IntoIterator<Item = Vec<u8>>) -> Self {
        let mut db = cosmic_text::fontdb::Database::new();
        for data in fonts {
            db.load_font_data(data);
        }
        let first_family = db
            .faces()
            .find_map(|face| face.families.first().map(|(name, _)| name.clone()));
        if let Some(family) = first_family {
            db.set_sans_serif_family(family.clone());
            db.set_serif_family(family.clone());
            db.set_monospace_family(family.clone());
            db.set_cursive_family(family.clone());
            db.set_fantasy_family(family);
        }
        let system_faces = db.faces().count();
        Self {
            inner: CosmicFontSystem::new_with_locale_and_db("en-US".to_owned(), db),
            rasterizer: SwashCache::new(),
            diagnostics: FallbackDiagnostics {
                system_faces,
                ..FallbackDiagnostics::default()
            },
            default_family: None,
            shape_calls: 0,
            shape_cache: ShapeCache::default(),
        }
    }

    /// Use this family for text with an empty or `sans-serif` family. Other
    /// explicit [`TextStyle::family`] values keep their meaning. Font fallback
    /// still applies when the selected family lacks a face or glyph.
    ///
    /// Pass `None`, a blank name, or `sans-serif` to restore system defaults.
    /// Recompute cached layout and shaped text when changing this setting.
    pub fn set_default_family(&mut self, family: Option<&str>) {
        let family = family
            .map(str::trim)
            .filter(|family| !matches!(*family, "" | "sans-serif"))
            .map(str::to_owned);
        if family != self.default_family {
            // Cached layouts were shaped with the old family.
            self.shape_cache.clear();
            self.default_family = family;
        }
    }

    /// The configured default family, if the system default was overridden.
    pub fn default_family(&self) -> Option<&str> {
        self.default_family.as_deref()
    }

    pub fn diagnostics(&self) -> &FallbackDiagnostics {
        &self.diagnostics
    }

    /// Number of shaping requests since this font system was created. Every
    /// [`shape`](Self::shape) call counts once, including the calls made by
    /// [`measure`](Self::measure), [`shape_with_ellipsis`](Self::shape_with_ellipsis)
    /// and text measurement inside layout. A diagnostic for finding repeated
    /// shaping; it never resets.
    pub fn shape_calls(&self) -> u64 {
        self.shape_calls
    }

    /// How many of the [`shape_calls`](Self::shape_calls) reused a cached
    /// layout instead of shaping again. Text, style, width, wrap mode and scale
    /// must all match; the cache is bounded and drops its least recently used
    /// layouts. It never resets.
    pub fn shape_cache_hits(&self) -> u64 {
        self.shape_cache.hits()
    }

    pub fn shape(
        &mut self,
        text: &str,
        style: &TextStyle,
        constraints: TextConstraints,
        scale: f32,
    ) -> TextLayout {
        match self.shape_inner(text, style, constraints, scale) {
            Shaped::Cached(hash) => self
                .shape_cache
                .layout(hash)
                .expect("shape_inner returned a cached slot")
                .clone(),
            Shaped::Owned(layout) => layout,
        }
    }

    /// Shape through the cache. Diagnostics describe this run, hit or miss.
    fn shape_inner(
        &mut self,
        text: &str,
        style: &TextStyle,
        constraints: TextConstraints,
        scale: f32,
    ) -> Shaped {
        self.shape_calls = self.shape_calls.saturating_add(1);
        let font_size = finite_positive(style.font_size, 16.0);
        let key = ShapeKey {
            text,
            family: &style.family,
            font_size,
            line_height: finite_positive(style.line_height, font_size * 1.25),
            bold: style.bold,
            italic: style.italic,
            max_width: constraints
                .max_width
                .filter(|value| value.is_finite() && *value >= 0.0),
            wrap: constraints.wrap,
            scale: finite_positive(scale, 1.0),
        };
        let hash = key.hash64();
        if let Some(fonts_used) = self.shape_cache.touch(&key, hash) {
            self.record_fonts_used(fonts_used);
            return Shaped::Cached(hash);
        }
        let (layout, fonts_used) = self.shape_uncached(&key, style);
        self.record_fonts_used(fonts_used);
        match self.shape_cache.insert(key, hash, layout, fonts_used) {
            Ok(()) => Shaped::Cached(hash),
            Err(layout) => Shaped::Owned(layout),
        }
    }

    fn record_fonts_used(&mut self, fonts_used: usize) {
        self.diagnostics.distinct_fonts_used = fonts_used;
        self.diagnostics.used_multiple_fonts = fonts_used > 1;
    }

    /// Run the shaper. `key` holds the normalized inputs; returns the layout and
    /// the number of distinct fonts it used.
    fn shape_uncached(&mut self, key: &ShapeKey<'_>, style: &TextStyle) -> (TextLayout, usize) {
        if self.inner.db().faces().next().is_none() {
            // The shaper panics when no face exists; a host with no fonts gets
            // an empty layout instead.
            let layout = TextLayout {
                width: 0.0,
                height: 0.0,
                line_count: 0,
                baseline: 0.0,
                glyphs: Vec::new(),
                raster_glyphs: Vec::new(),
            };
            return (layout, 0);
        }
        let mut buffer = Buffer::new(
            &mut self.inner,
            Metrics::new(key.font_size, key.line_height),
        );
        buffer.set_size(&mut self.inner, key.max_width, None);
        buffer.set_wrap(&mut self.inner, map_wrap(key.wrap));

        let attrs = style_attrs(style, self.default_family.as_deref());
        buffer.set_text(&mut self.inner, key.text, &attrs, Shaping::Advanced);

        let mut glyphs = Vec::new();
        let mut raster_glyphs = Vec::new();
        let mut fonts = HashSet::new();
        let mut measured_width = 0.0_f32;
        let mut measured_height = 0.0_f32;
        let mut line_count = 0;
        let mut baseline = 0.0_f32;
        for run in buffer.layout_runs() {
            line_count += 1;
            if line_count == 1 {
                baseline = run.line_y;
            }
            measured_width = measured_width.max(run.line_w);
            measured_height = measured_height.max(run.line_top + run.line_height);
            for glyph in run.glyphs {
                fonts.insert(glyph.font_id);
                // Prepared text is drawn relative to the first baseline. The
                // shaper's glyph coordinates are local to each visual line;
                // physical() takes its offset in physical pixels.
                let physical =
                    glyph.physical((0.0, (run.line_y - baseline) * key.scale), key.scale);
                glyphs.push(ShapedGlyph {
                    line: run.line_i,
                    byte_range: glyph.start..glyph.end,
                    x: glyph.x,
                    y: run.line_y + glyph.y,
                    advance: glyph.w,
                });
                raster_glyphs.push(RasterGlyph {
                    cache_key: physical.cache_key,
                    x: physical.x,
                    y: physical.y,
                });
            }
        }
        let layout = TextLayout {
            width: measured_width,
            height: measured_height,
            line_count,
            baseline,
            glyphs,
            raster_glyphs,
        };
        (layout, fonts.len())
    }

    /// Shape the first line of `text`, adding an ellipsis if it exceeds `width`.
    /// Shrinks at shaping-cluster boundaries and returns an empty run when
    /// even the ellipsis cannot fit.
    pub fn shape_with_ellipsis(
        &mut self,
        text: &str,
        style: &TextStyle,
        width: f32,
        scale: f32,
    ) -> TextLayout {
        let line = text.lines().next().unwrap_or_default();
        let constraints = TextConstraints {
            max_width: None,
            wrap: TextWrap::None,
        };
        let full = self.shape(line, style, constraints, scale);
        if full.width <= width {
            return full;
        }
        let mut best = self.shape("…", style, constraints, scale);
        if best.width > width {
            return self.shape("", style, constraints, scale);
        }

        let mut boundaries: Vec<_> = full
            .glyphs
            .iter()
            .map(|glyph| glyph.byte_range.start)
            .collect();
        boundaries.sort_unstable();
        boundaries.dedup();
        let mut low = boundaries.partition_point(|&end| end == 0);
        let mut high = boundaries.len();
        while low < high {
            let mid = low + (high - low) / 2;
            let prefix = &line[..boundaries[mid]];
            let candidate = self.shape(&format!("{prefix}…"), style, constraints, scale);
            if candidate.width <= width {
                best = candidate;
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        best
    }

    pub fn measure(
        &mut self,
        text: &str,
        style: &TextStyle,
        constraints: TextConstraints,
    ) -> TextMeasurement {
        let measured = |layout: &TextLayout| TextMeasurement {
            width: layout.width,
            height: layout.height,
            line_count: layout.line_count,
            baseline: layout.baseline,
        };
        // A cache hit is read in place, without copying its glyphs.
        match self.shape_inner(text, style, constraints, 1.0) {
            Shaped::Cached(hash) => measured(
                self.shape_cache
                    .layout(hash)
                    .expect("shape_inner returned a cached slot"),
            ),
            Shaped::Owned(layout) => measured(&layout),
        }
    }

    /// Rasterize and place all glyphs not already present in `atlas`.
    pub fn prepare(&mut self, layout: &TextLayout, atlas: &mut GlyphAtlas) -> PreparedText {
        self.diagnostics.missing_glyphs = 0;
        self.diagnostics.atlas_full_glyphs = 0;
        let mut glyphs = Vec::with_capacity(layout.raster_glyphs.len());
        let mut uploads = Vec::new();
        for glyph in &layout.raster_glyphs {
            let entry = if let Some(entry) = atlas.lookup(&glyph.cache_key) {
                Some(entry)
            } else {
                let image = self
                    .rasterizer
                    .get_image_uncached(&mut self.inner, glyph.cache_key);
                match image {
                    Some(image) if image.placement.width > 0 && image.placement.height > 0 => {
                        let format = match image.content {
                            SwashContent::Color => AtlasFormat::Rgba8,
                            SwashContent::Mask | SwashContent::SubpixelMask => AtlasFormat::Alpha8,
                        };
                        atlas.insert(
                            glyph.cache_key,
                            RasterizedGlyph {
                                width: image.placement.width,
                                height: image.placement.height,
                                left: image.placement.left,
                                top: image.placement.top,
                                format,
                                pixels: image.data,
                            },
                            &mut uploads,
                        )
                    }
                    _ => {
                        self.diagnostics.missing_glyphs += 1;
                        None
                    }
                }
            };
            if let Some(entry) = entry {
                glyphs.push(PreparedGlyph {
                    atlas_id: entry.id,
                    x: glyph.x + entry.left,
                    y: glyph.y - entry.top,
                    width: entry.width,
                    height: entry.height,
                    atlas_x: entry.x,
                    atlas_y: entry.y,
                    atlas_page: entry.page,
                    format: entry.format,
                });
            } else if self
                .rasterizer
                .get_image(&mut self.inner, glyph.cache_key)
                .as_ref()
                .is_some_and(|image| image.placement.width > 0 && image.placement.height > 0)
            {
                // Only a glyph with a bitmap can be refused for lack of atlas
                // space; whitespace has none.
                self.diagnostics.atlas_full_glyphs += 1;
            }
        }
        PreparedText {
            atlas_generation: atlas.generation(),
            glyphs,
            uploads,
        }
    }
}

#[cfg(test)]
mod ellipsis_tests {
    use super::*;

    /// ROADMAP 130: one extent per visual line, each on its own baseline.
    #[test]
    fn line_extents_follow_each_wrapped_line() {
        let mut fonts = FontSystem::new();
        let style = TextStyle::default();
        let one = fonts.shape("Deleted", &style, TextConstraints::default(), 1.0);
        let [(start, end, baseline)] = one.line_extents()[..] else {
            panic!("one line: {:?}", one.line_extents());
        };
        assert!(
            start.abs() < 0.5 && (end - one.width).abs() < 0.5,
            "{start} {end}"
        );
        assert!((baseline - one.baseline).abs() < 0.01);

        let wrapped = fonts.shape(
            "alpha beta gamma",
            &style,
            TextConstraints {
                max_width: Some(one.width),
                wrap: TextWrap::Word,
            },
            1.0,
        );
        let lines = wrapped.line_extents();
        assert_eq!(lines.len(), wrapped.line_count);
        assert!(lines.len() >= 2, "{lines:?}");
        assert!(
            lines.windows(2).all(|pair| pair[1].2 > pair[0].2),
            "{lines:?}"
        );
        assert!(
            lines.iter().all(|line| line.1 <= one.width + 0.5),
            "{lines:?}"
        );
    }

    #[test]
    fn ellipsis_fits_the_shaped_width() {
        let mut fonts = FontSystem::new();
        let style = TextStyle::default();
        let expected = fonts.shape("很長…", &style, TextConstraints::default(), 1.0);
        let shortened = fonts.shape_with_ellipsis("很長的說明文字", &style, expected.width, 1.0);
        assert_eq!(shortened.glyphs, expected.glyphs);
        assert!(
            fonts
                .shape_with_ellipsis("很長的說明文字", &style, 0.0, 1.0)
                .glyphs
                .is_empty()
        );
        let full = fonts.shape_with_ellipsis("很長", &style, 200.0, 1.0);
        assert_eq!(
            full.glyphs,
            fonts
                .shape("很長", &style, TextConstraints::default(), 1.0)
                .glyphs
        );
    }
}

pub trait TextMeasurer {
    fn measure_text(
        &mut self,
        text: &str,
        style: &TextStyle,
        constraints: TextConstraints,
    ) -> TextMeasurement;
}

impl TextMeasurer for FontSystem {
    fn measure_text(
        &mut self,
        text: &str,
        style: &TextStyle,
        constraints: TextConstraints,
    ) -> TextMeasurement {
        self.measure(text, style, constraints)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextMeasurement {
    pub width: f32,
    pub height: f32,
    pub line_count: usize,
    /// Distance from the top of the layout to the first baseline.
    /// Useful for precise vertical centering — set origin_y so that
    /// `origin_y - baseline` aligns the visual text top with the desired
    /// container top, or use `top + (height - layout_height) / 2 + baseline`
    /// for centering within a rect.
    pub baseline: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreparedGlyph {
    pub atlas_id: u64,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub atlas_x: u32,
    pub atlas_y: u32,
    /// Atlas page holding the glyph.
    pub atlas_page: u32,
    pub format: AtlasFormat,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreparedText {
    pub atlas_generation: u64,
    pub glyphs: Vec<PreparedGlyph>,
    pub uploads: Vec<AtlasUpload>,
}

fn finite_positive(value: f32, fallback: f32) -> f32 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        fallback
    }
}

fn map_wrap(wrap: TextWrap) -> Wrap {
    match wrap {
        TextWrap::None => Wrap::None,
        TextWrap::Word => Wrap::Word,
        TextWrap::Glyph => Wrap::Glyph,
        TextWrap::WordOrGlyph => Wrap::WordOrGlyph,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Synthetic keys and pixels keep allocator regressions independent of host fonts.
    fn test_key(glyph: u16) -> CacheKey {
        CacheKey::new(
            Default::default(),
            glyph,
            16.0,
            (0.0, 0.0),
            cosmic_text::CacheKeyFlags::empty(),
        )
        .0
    }

    fn test_glyph() -> RasterizedGlyph {
        RasterizedGlyph {
            width: 2,
            height: 2,
            left: 0,
            top: 0,
            format: AtlasFormat::Alpha8,
            pixels: vec![255; 4],
        }
    }

    #[test]
    fn overflow_preserves_current_frame_glyphs_until_begin_frame() {
        let mut atlas = GlyphAtlas::new(5, 3);
        let mut uploads = Vec::new();
        atlas
            .insert(test_key(1), test_glyph(), &mut uploads)
            .unwrap();
        for _ in 0..61 {
            atlas.begin_frame();
        }
        let live = atlas
            .insert(test_key(2), test_glyph(), &mut uploads)
            .unwrap();
        let generation = atlas.generation();
        assert!(
            atlas
                .insert(test_key(3), test_glyph(), &mut uploads)
                .is_none(),
            "overflow must not overwrite glyphs already issued this frame"
        );
        assert_eq!(atlas.generation(), generation);
        assert_eq!(atlas.entries[&test_key(2)].id, live.id);
        assert_eq!(
            uploads.len(),
            2,
            "overflow must not emit an overlapping upload"
        );
        atlas.begin_frame();
        assert!(
            atlas.is_empty(),
            "pending eviction runs at the frame boundary"
        );
        assert_eq!(atlas.generation(), generation + 1);
        assert!(
            atlas
                .insert(test_key(3), test_glyph(), &mut uploads)
                .is_some()
        );
    }

    #[test]
    fn with_fonts_never_loads_host_fonts() {
        let mut fonts = FontSystem::with_fonts([b"not a font".to_vec()]);
        assert_eq!(fonts.diagnostics().system_faces, 0);
        let layout = fonts.shape(
            "Hello",
            &TextStyle::default(),
            TextConstraints::default(),
            1.0,
        );
        assert!(layout.glyphs.is_empty());
        assert!(layout.width.is_finite());
    }

    #[test]
    fn shape_calls_count_every_shaping_run() {
        let mut fonts = FontSystem::with_fonts([]);
        assert_eq!(fonts.shape_calls(), 0);
        let style = TextStyle::default();
        fonts.shape("a", &style, TextConstraints::default(), 1.0);
        fonts.measure("b", &style, TextConstraints::default());
        assert_eq!(fonts.shape_calls(), 2);
        // Too narrow for the text: the full run, then the ellipsis alone.
        fonts.shape_with_ellipsis("long text", &style, -1.0, 1.0);
        assert!(fonts.shape_calls() >= 4);
    }

    /// Small deterministic generator (xorshift64*).
    struct Rng(u64);

    impl Rng {
        fn pick<T: Copy>(&mut self, items: &[T]) -> T {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            items[(self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 33) as usize % items.len()]
        }
    }

    fn snapshot(layout: &TextLayout) -> String {
        format!("{layout:?}")
    }

    const INDICES: [usize; 66] = {
        let mut indices = [0; 66];
        let mut i = 0;
        while i < 66 {
            indices[i] = i;
            i += 1;
        }
        indices
    };

    #[test]
    fn cached_layouts_match_fresh_shaping() {
        // Host fonts: bold, italic and the generic families resolve to real
        // faces where the host has them. Small pools make repeats likely.
        let mut fonts = FontSystem::new();
        let mut rng = Rng(0x00c0_ffee_1234_5678);
        let texts = [
            "Label",
            "Two words here",
            "第一行\n第二行",
            "",
            "wrap me please now",
        ];
        // Six random calls, each with variants that change exactly one input,
        // repeated in random order: a key that ignores an input returns the
        // neighbour's layout and fails the comparison.
        let bases: Vec<_> = (0..6)
            .map(|i| {
                let style = TextStyle {
                    font_size: rng.pick(&[12.0, 16.0, 16.5, f32::NAN]),
                    line_height: rng.pick(&[0.0, 20.0, 24.0]),
                    family: rng.pick(&["sans-serif", "serif", "monospace", ""]).into(),
                    bold: rng.pick(&[false, true]),
                    italic: rng.pick(&[false, true]),
                };
                let constraints = TextConstraints {
                    max_width: rng.pick(&[
                        None,
                        Some(40.0),
                        Some(80.5),
                        Some(f32::NAN),
                        Some(-1.0),
                    ]),
                    wrap: rng.pick(&[
                        TextWrap::None,
                        TextWrap::Word,
                        TextWrap::Glyph,
                        TextWrap::WordOrGlyph,
                    ]),
                };
                let text = texts[i % texts.len()];
                let scale = rng.pick(&[1.0, 1.25, 2.0]);
                let measure = rng.pick(&[false, false, true]);
                (text, style, constraints, scale, measure)
            })
            .collect();
        let mut specs = Vec::new();
        for (i, base) in bases.into_iter().enumerate() {
            let (text, style, constraints, scale, measure) = base.clone();
            let with_style = |change: &dyn Fn(&mut TextStyle)| {
                let mut style = style.clone();
                change(&mut style);
                (text, style, constraints, scale, measure)
            };
            let with_constraints = |max_width, wrap| {
                (
                    text,
                    style.clone(),
                    TextConstraints { max_width, wrap },
                    scale,
                    measure,
                )
            };
            specs.extend([
                base.clone(),
                (
                    texts[(i + 1) % texts.len()],
                    style.clone(),
                    constraints,
                    scale,
                    measure,
                ),
                with_style(&|s| {
                    s.family = if s.family == "serif" {
                        "monospace".into()
                    } else {
                        "serif".into()
                    }
                }),
                with_style(&|s| s.font_size = if s.font_size == 12.0 { 16.0 } else { 12.0 }),
                with_style(&|s| s.line_height += 4.0),
                with_style(&|s| s.bold = !s.bold),
                with_style(&|s| s.italic = !s.italic),
                // A narrow width wraps; no width, or no wrap mode, does not.
                with_constraints(Some(30.0), TextWrap::Glyph),
                with_constraints(None, TextWrap::Glyph),
                with_constraints(Some(30.0), TextWrap::None),
                // measure() always shapes at scale 1, so vary scale on a shape call.
                (
                    text,
                    style.clone(),
                    constraints,
                    if scale == 1.0 { 2.0 } else { 1.0 },
                    false,
                ),
            ]);
        }
        assert_eq!(specs.len(), INDICES.len());
        for step in 0..900 {
            if step % 97 == 0 {
                fonts.set_default_family(rng.pick(&[None, Some("serif"), Some("monospace")]));
            }
            let (text, style, constraints, scale, measure) = specs[rng.pick(&INDICES)].clone();

            let cached = if measure {
                let m = fonts.measure(text, &style, constraints);
                format!("{} {} {} {}", m.width, m.height, m.line_count, m.baseline)
            } else {
                snapshot(&fonts.shape(text, &style, constraints, scale))
            };
            let fonts_used = fonts.diagnostics().distinct_fonts_used;

            // The oracle: the same inputs shaped again, bypassing the cache.
            let font_size = finite_positive(style.font_size, 16.0);
            let key = ShapeKey {
                text,
                family: &style.family,
                font_size,
                line_height: finite_positive(style.line_height, font_size * 1.25),
                bold: style.bold,
                italic: style.italic,
                max_width: constraints
                    .max_width
                    .filter(|value| value.is_finite() && *value >= 0.0),
                wrap: constraints.wrap,
                scale: if measure { 1.0 } else { scale },
            };
            let (fresh, fresh_fonts) = fonts.shape_uncached(&key, &style);
            let fresh = if measure {
                format!(
                    "{} {} {} {}",
                    fresh.width, fresh.height, fresh.line_count, fresh.baseline
                )
            } else {
                snapshot(&fresh)
            };
            assert_eq!(cached, fresh, "step {step}: {key:?}");
            assert_eq!(fonts_used, fresh_fonts, "step {step}: diagnostics");
        }
        assert_eq!(fonts.shape_calls(), 900);
        assert!(
            fonts.shape_cache_hits() > 200,
            "{} hits",
            fonts.shape_cache_hits()
        );
    }

    #[test]
    fn repeated_text_is_shaped_once() {
        let mut fonts = FontSystem::new();
        let style = TextStyle::default();
        let constraints = TextConstraints::default();
        let first = fonts.shape("Cached", &style, constraints, 1.0);
        let second = fonts.shape("Cached", &style, constraints, 1.0);
        assert_eq!(snapshot(&first), snapshot(&second));
        assert_eq!((fonts.shape_calls(), fonts.shape_cache_hits()), (2, 1));
        // measure() shapes at scale 1.0, so it reuses the same entry.
        let measured = fonts.measure("Cached", &style, constraints);
        assert_eq!(measured.width, first.width);
        assert_eq!(fonts.shape_cache_hits(), 2);
        // A different scale is a different layout.
        fonts.shape("Cached", &style, constraints, 2.0);
        assert_eq!(fonts.shape_cache_hits(), 2);
    }

    #[test]
    fn changing_the_default_family_drops_cached_layouts() {
        let mut fonts = FontSystem::new();
        let style = TextStyle::default();
        fonts.shape("Family", &style, TextConstraints::default(), 1.0);
        fonts.set_default_family(Some("sans-serif"));
        fonts.shape("Family", &style, TextConstraints::default(), 1.0);
        assert_eq!(fonts.shape_cache_hits(), 1, "no change keeps the cache");
        fonts.set_default_family(Some("monospace"));
        fonts.shape("Family", &style, TextConstraints::default(), 1.0);
        assert_eq!(fonts.shape_cache_hits(), 1, "a new family shapes again");
    }

    #[test]
    fn empty_text_is_safe() {
        let mut fonts = FontSystem::new();
        let layout = fonts.shape("", &TextStyle::default(), TextConstraints::default(), 1.0);
        assert!(layout.glyphs.is_empty());
        assert!(layout.width.is_finite());
        assert!(layout.height.is_finite());
    }

    #[test]
    fn constrained_text_wraps() {
        let mut fonts = FontSystem::new();
        let unconstrained = fonts.shape(
            "one two three four five",
            &TextStyle::default(),
            TextConstraints {
                max_width: None,
                wrap: TextWrap::WordOrGlyph,
            },
            1.0,
        );
        let wrapped = fonts.shape(
            "one two three four five",
            &TextStyle::default(),
            TextConstraints {
                max_width: Some(50.0),
                wrap: TextWrap::WordOrGlyph,
            },
            1.0,
        );
        assert!(wrapped.line_count > unconstrained.line_count);
        assert!(wrapped.width <= 50.01);
    }

    #[test]
    fn prepared_multiline_glyphs_preserve_line_offsets_from_the_first_baseline() {
        let mut fonts = FontSystem::new();
        for scale in [1.0, 1.25, 2.0] {
            let style = TextStyle {
                font_size: 16.0,
                line_height: 21.5,
                ..TextStyle::default()
            };
            let single = fonts.shape("A", &style, TextConstraints::default(), scale);
            let single = fonts.prepare(&single, &mut GlyphAtlas::default());
            for (text, width) in [("A\nA\nA", None), ("AAAAAAAAAAAA", Some(16.0))] {
                let layout = fonts.shape(
                    text,
                    &style,
                    TextConstraints {
                        max_width: width,
                        wrap: TextWrap::Glyph,
                    },
                    scale,
                );
                assert!(layout.line_count >= 3);
                let prepared = fonts.prepare(&layout, &mut GlyphAtlas::default());
                assert_eq!(prepared.glyphs.len(), layout.glyphs.len());
                assert_eq!(prepared.glyphs[0].y, single.glyphs[0].y);
                for (shaped, glyph) in layout.glyphs.iter().zip(&prepared.glyphs) {
                    // Identical glyphs have identical bearings. Only the line
                    // baseline changes; physical pixel rounding permits <1 px.
                    let expected = (shaped.y - layout.glyphs[0].y) * scale;
                    let actual = (glyph.y - prepared.glyphs[0].y) as f32;
                    assert!(
                        (actual - expected).abs() < 1.0,
                        "line offset lost: expected={expected}, actual={actual}, scale={scale}"
                    );
                }
            }
        }
    }

    #[test]
    fn traditional_chinese_and_emoji_shape_without_panicking() {
        let mut fonts = FontSystem::new();
        let layout = fonts.shape(
            "繁體中文，標點。ABC🙂",
            &TextStyle::default(),
            TextConstraints::default(),
            1.0,
        );
        assert!(!layout.glyphs.is_empty());
        assert!(
            layout
                .glyphs
                .iter()
                .all(|glyph| glyph.x.is_finite() && glyph.advance.is_finite())
        );
        assert!(fonts.diagnostics().system_faces > 0);
    }

    #[test]
    fn dpi_changes_raster_keys_not_logical_measurement() {
        let mut fonts = FontSystem::new();
        let one = fonts.shape(
            "DPI 縮放",
            &TextStyle::default(),
            TextConstraints::default(),
            1.0,
        );
        let two = fonts.shape(
            "DPI 縮放",
            &TextStyle::default(),
            TextConstraints::default(),
            2.0,
        );
        assert_eq!(one.width, two.width);
        assert_eq!(one.height, two.height);
        assert_eq!(one.glyphs, two.glyphs);
        assert!(
            one.raster_glyphs
                .iter()
                .zip(&two.raster_glyphs)
                .any(|(a, b)| a.cache_key != b.cache_key)
        );
    }

    #[test]
    fn whitespace_is_not_counted_as_an_atlas_full_glyph() {
        let mut fonts = FontSystem::new();
        let layout = fonts.shape(
            "a b c",
            &TextStyle::default(),
            TextConstraints::default(),
            1.0,
        );
        let mut atlas = GlyphAtlas::new(512, 512);
        let prepared = fonts.prepare(&layout, &mut atlas);
        if prepared.glyphs.is_empty() {
            eprintln!("SKIP: no usable host font");
            return;
        }
        assert_eq!(
            fonts.diagnostics().atlas_full_glyphs,
            0,
            "a space has no bitmap, so it is never dropped for lack of atlas space"
        );
    }

    #[test]
    fn preparation_reuses_atlas_entries() {
        let mut fonts = FontSystem::new();
        let layout = fonts.shape(
            "Atlas",
            &TextStyle::default(),
            TextConstraints::default(),
            1.0,
        );
        let mut atlas = GlyphAtlas::new(512, 512);
        let first = fonts.prepare(&layout, &mut atlas);
        let second = fonts.prepare(&layout, &mut atlas);
        assert!(!first.glyphs.is_empty());
        assert!(!first.uploads.is_empty());
        assert!(second.uploads.is_empty());
        assert_eq!(first.glyphs, second.glyphs);
    }

    #[test]
    fn atlas_clear_forces_reupload_after_recovery() {
        // Encodes the GPU-recovery invalidation contract: after the CPU atlas is
        // cleared (as the app must do post device-loss), the next identical
        // prepare must re-emit uploads and advance the atlas generation so the
        // (now empty) GPU atlas gets repopulated instead of referencing blanks.
        let mut fonts = FontSystem::new();
        let layout = fonts.shape(
            "Recover",
            &TextStyle::default(),
            TextConstraints::default(),
            1.0,
        );
        let mut atlas = GlyphAtlas::new(512, 512);

        let first = fonts.prepare(&layout, &mut atlas);
        assert!(
            !first.uploads.is_empty(),
            "first prepare must upload glyphs"
        );
        let gen_before = atlas.generation();

        // Cache hit — no uploads on immediate identical prepare.
        let second = fonts.prepare(&layout, &mut atlas);
        assert!(
            second.uploads.is_empty(),
            "cache hit must not re-upload glyphs"
        );
        assert_eq!(second.atlas_generation, gen_before);

        // Simulate device-loss recovery: the app clears its CPU atlas.
        atlas.clear();
        assert!(atlas.is_empty());
        assert!(
            atlas.generation() > gen_before,
            "clear must advance the atlas generation"
        );

        // After invalidation, glyphs must be re-uploaded with a higher generation.
        let third = fonts.prepare(&layout, &mut atlas);
        assert!(
            !third.uploads.is_empty(),
            "post-clear prepare must re-upload glyphs"
        );
        assert!(
            third.atlas_generation > first.atlas_generation,
            "post-clear prepare must report a higher atlas generation"
        );
        assert_eq!(third.glyphs.len(), first.glyphs.len());
    }

    #[test]
    fn atlas_evict_stale_clears_all_entries() {
        let mut fonts = FontSystem::new();
        let layout = fonts.shape(
            "Evict",
            &TextStyle::default(),
            TextConstraints::default(),
            1.0,
        );
        let mut atlas = GlyphAtlas::new(512, 512);

        // First prepare: upload glyphs.
        let first = fonts.prepare(&layout, &mut atlas);
        assert!(!first.uploads.is_empty());
        assert_eq!(atlas.len(), first.glyphs.len());
        let gen_before = atlas.generation();

        // Advance frames so entries become stale (max_age = 1 frame).
        atlas.begin_frame(); // frame 1
        atlas.begin_frame(); // frame 2

        assert!(
            atlas.stale_count(1) > 0,
            "entries should be stale after 2 frames with max_age=1"
        );

        // Evict stale entries — should clear everything.
        let evicted = atlas.evict_stale(1);
        assert!(evicted > 0, "must have evicted at least one entry");
        assert!(
            atlas.is_empty(),
            "all entries must be cleared after eviction"
        );
        assert!(
            atlas.generation() > gen_before,
            "evict_stale must advance the atlas generation"
        );
    }

    #[test]
    fn atlas_auto_evict_on_full() {
        let mut fonts = FontSystem::new();
        // Tiny atlas so it fills up fast.
        let mut atlas = GlyphAtlas::new(32, 32);

        // Fill the atlas until it is full.
        let mut full = false;
        for letter in 'A'..='Z' {
            let letter_layout = fonts.shape(
                &letter.to_string(),
                &TextStyle::default(),
                TextConstraints::default(),
                1.0,
            );
            let prepared = fonts.prepare(&letter_layout, &mut atlas);
            if prepared.uploads.is_empty() && !prepared.glyphs.is_empty() {
                continue; // all cached
            }
            if fonts.diagnostics().atlas_full_glyphs > 0 {
                full = true;
                break;
            }
        }
        if !full {
            // 32×32 atlas didn't fill with A-Z (very compact glyphs).
            return;
        }

        // Advance frame counter past the 60-frame max_age used by auto-eviction.
        for _ in 0..61 {
            atlas.begin_frame();
        }

        // A glyph did not fit, so the frame boundary evicted the stale entries.
        assert!(
            atlas.generation() > 0,
            "begin_frame must evict once entries are stale after an overflow"
        );

        // The glyph that did not fit is now placed.
        let new_layout = fonts.shape("!", &TextStyle::default(), TextConstraints::default(), 1.0);
        let after = fonts.prepare(&new_layout, &mut atlas);
        assert!(
            !after.uploads.is_empty(),
            "new glyph should have been uploaded after auto-eviction"
        );
        assert!(
            !after.glyphs.is_empty(),
            "new glyph should be present after auto-eviction"
        );
        // Generation should have been bumped by the eviction.
        assert!(
            after.atlas_generation > 0,
            "atlas generation must be >0 after eviction"
        );
    }

    #[test]
    fn atlas_touch_updates_last_used() {
        let mut fonts = FontSystem::new();
        let layout = fonts.shape(
            "Touch",
            &TextStyle::default(),
            TextConstraints::default(),
            1.0,
        );
        let mut atlas = GlyphAtlas::new(512, 512);

        let first = fonts.prepare(&layout, &mut atlas);
        assert!(!first.uploads.is_empty());
        assert_eq!(first.glyphs.len(), atlas.len());

        // Advance frame counter.
        atlas.begin_frame();

        // Second prepare: should touch all cache keys, updating last_used.
        let second = fonts.prepare(&layout, &mut atlas);
        assert!(second.uploads.is_empty(), "cache hit must not re-upload");

        // After one frame advance, entries should NOT be stale (they were touched).
        atlas.begin_frame();
        assert_eq!(atlas.stale_count(1), 0, "touched entries must not be stale");
    }

    #[test]
    fn begin_frame_pressure_check_does_not_overflow_on_tall_atlas() {
        let mut atlas = GlyphAtlas::new(1, u32::MAX);
        atlas.begin_frame();
        assert_eq!(atlas.generation(), 0);
    }

    #[test]
    fn clear_resets_deferred_eviction_request() {
        let mut fonts = FontSystem::new();
        let mut atlas = GlyphAtlas::new(64, 64);
        let style = TextStyle {
            font_size: 24.0,
            line_height: 30.0,
            ..TextStyle::default()
        };
        let overflow = fonts.shape(
            "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
            &style,
            TextConstraints::default(),
            1.0,
        );
        fonts.prepare(&overflow, &mut atlas);
        assert!(
            fonts.diagnostics().atlas_full_glyphs > 0,
            "precondition: overflow"
        );
        atlas.clear();
        let generation = atlas.generation();

        let one = fonts.shape("A", &style, TextConstraints::default(), 1.0);
        fonts.prepare(&one, &mut atlas);
        for _ in 0..70 {
            atlas.begin_frame();
        }
        assert_eq!(
            atlas.generation(),
            generation,
            "a nearly empty atlas must not be evicted by a request made before clear()"
        );
        assert_eq!(atlas.len(), 1);
    }
}

#[cfg(test)]
mod style_attr_tests {
    use super::*;

    #[test]
    fn default_style_is_regular_upright() {
        let style = TextStyle::default();
        assert!(!style.bold && !style.italic);
        let attrs = style_attrs(&style, None);
        assert_eq!(attrs.weight, Weight::NORMAL);
        assert_eq!(attrs.style, FontStyle::Normal);
        assert_eq!(attrs.family, Family::SansSerif);
    }

    #[test]
    fn bold_italic_monospace_map_to_cosmic_attrs() {
        let style = TextStyle {
            family: "monospace".into(),
            bold: true,
            italic: true,
            ..TextStyle::default()
        };
        let attrs = style_attrs(&style, None);
        assert_eq!(attrs.weight, Weight::BOLD);
        assert_eq!(attrs.style, FontStyle::Italic);
        assert_eq!(attrs.family, Family::Monospace);
    }

    #[test]
    fn named_family_is_trimmed() {
        let style = TextStyle {
            family: "  Consolas ".into(),
            ..TextStyle::default()
        };
        assert_eq!(style_attrs(&style, None).family, Family::Name("Consolas"));
    }

    #[test]
    fn configured_default_family_preserves_explicit_styles_and_can_be_reset() {
        let mut fonts = FontSystem::new();
        let style = TextStyle::default();
        let text = "Invoice W1 0.1.0";
        let constraints = TextConstraints::default();
        let original = fonts.measure(text, &style, constraints);
        assert!(original.width > 0.0);

        fonts.set_default_family(Some(" monospace "));
        assert_eq!(fonts.default_family(), Some("monospace"));
        let mono = TextStyle {
            family: "monospace".into(),
            ..style.clone()
        };
        assert_eq!(
            fonts.measure(text, &style, constraints),
            fonts.measure(text, &mono, constraints)
        );
        let serif = TextStyle {
            family: "serif".into(),
            ..style.clone()
        };
        let explicit = fonts.measure(text, &serif, constraints);
        assert_eq!(
            style_attrs(&serif, fonts.default_family()).family,
            Family::Serif
        );

        for reset in [None, Some(" "), Some("sans-serif")] {
            fonts.set_default_family(Some("monospace"));
            fonts.set_default_family(reset);
            assert_eq!(fonts.default_family(), None);
            assert_eq!(fonts.measure(text, &style, constraints), original);
            assert_eq!(fonts.measure(text, &serif, constraints), explicit);
        }
    }

    #[test]
    fn bold_shapes_and_prepares_glyphs() {
        let mut fonts = FontSystem::new();
        let mut atlas = GlyphAtlas::new(512, 512);
        let style = TextStyle {
            bold: true,
            ..TextStyle::default()
        };
        let layout = fonts.shape("Bold", &style, TextConstraints::default(), 1.0);
        assert_eq!(layout.glyphs.len(), 4);
        let prepared = fonts.prepare(&layout, &mut atlas);
        assert!(!prepared.glyphs.is_empty());
    }
}
