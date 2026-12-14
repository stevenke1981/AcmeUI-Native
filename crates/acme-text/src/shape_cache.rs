//! Bounded cache of shaped layouts, so unchanged text is not shaped again on
//! every layout pass and every frame.
//!
//! A key holds every input that changes the shaper's output: the text, the
//! style (family, size, line height, weight, slant), the width constraint, the
//! wrap mode and the scale factor. Values are normalized exactly as `shape`
//! normalizes them before shaping. The font database never changes after a
//! `FontSystem` is built; changing the default family clears the cache.
//!
//! The cache is bounded by entry count and by an estimate of the memory its
//! layouts hold. When either limit is exceeded, the least recently used
//! quarter of the entries is dropped.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::{RasterGlyph, ShapedGlyph, TextLayout, TextWrap};

/// Default entry limit: a few thousand distinct strings, each at a few widths.
pub(crate) const MAX_ENTRIES: usize = 4096;
/// Default limit on the estimated bytes held by cached layouts.
pub(crate) const MAX_BYTES: usize = 8 * 1024 * 1024;

/// Every input of one shaping run, borrowed for lookup.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShapeKey<'a> {
    pub text: &'a str,
    pub family: &'a str,
    pub font_size: f32,
    pub line_height: f32,
    pub bold: bool,
    pub italic: bool,
    pub max_width: Option<f32>,
    pub wrap: TextWrap,
    pub scale: f32,
}

/// The owned form of [`ShapeKey`], kept in an entry to rule out hash collisions.
#[derive(Clone, Debug, PartialEq, Eq)]
struct OwnedKey {
    text: String,
    family: String,
    numbers: KeyNumbers,
}

/// The non-string fields, compared by bit pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct KeyNumbers {
    font_size: u32,
    line_height: u32,
    bold: bool,
    italic: bool,
    max_width: Option<u32>,
    wrap: u8,
    scale: u32,
}

impl ShapeKey<'_> {
    fn numbers(&self) -> KeyNumbers {
        KeyNumbers {
            font_size: self.font_size.to_bits(),
            line_height: self.line_height.to_bits(),
            bold: self.bold,
            italic: self.italic,
            max_width: self.max_width.map(f32::to_bits),
            wrap: match self.wrap {
                TextWrap::None => 0,
                TextWrap::Word => 1,
                TextWrap::Glyph => 2,
                TextWrap::WordOrGlyph => 3,
            },
            scale: self.scale.to_bits(),
        }
    }

    pub(crate) fn hash64(&self) -> u64 {
        // A fixed-key hasher: the same key always lands in the same slot.
        let mut hasher = DefaultHasher::new();
        self.text.hash(&mut hasher);
        self.family.hash(&mut hasher);
        self.numbers().hash(&mut hasher);
        hasher.finish()
    }

    fn matches(&self, owned: &OwnedKey) -> bool {
        owned.text == self.text && owned.family == self.family && owned.numbers == self.numbers()
    }

    fn to_owned(self) -> OwnedKey {
        OwnedKey {
            text: self.text.to_owned(),
            family: self.family.to_owned(),
            numbers: self.numbers(),
        }
    }
}

struct Entry {
    key: OwnedKey,
    layout: TextLayout,
    /// Distinct fonts the run used, restored into the diagnostics on a hit.
    fonts_used: usize,
    bytes: usize,
    last_used: u64,
}

pub(crate) struct ShapeCache {
    entries: HashMap<u64, Entry>,
    bytes: usize,
    tick: u64,
    hits: u64,
    max_entries: usize,
    max_bytes: usize,
}

impl Default for ShapeCache {
    fn default() -> Self {
        Self::with_limits(MAX_ENTRIES, MAX_BYTES)
    }
}

impl ShapeCache {
    pub(crate) fn with_limits(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            entries: HashMap::new(),
            bytes: 0,
            tick: 0,
            hits: 0,
            max_entries,
            max_bytes,
        }
    }

    /// Look the key up and mark it used. Returns the fonts-used count on a hit.
    pub(crate) fn touch(&mut self, key: &ShapeKey<'_>, hash: u64) -> Option<usize> {
        let entry = self.entries.get_mut(&hash)?;
        if !key.matches(&entry.key) {
            return None;
        }
        self.tick += 1;
        self.hits += 1;
        entry.last_used = self.tick;
        Some(entry.fonts_used)
    }

    /// The layout stored under `hash`; call after a successful `touch` or `insert`.
    pub(crate) fn layout(&self, hash: u64) -> Option<&TextLayout> {
        self.entries.get(&hash).map(|entry| &entry.layout)
    }

    /// Store a freshly shaped layout. Returns false when it is too large to keep.
    pub(crate) fn insert(
        &mut self,
        key: ShapeKey<'_>,
        hash: u64,
        layout: TextLayout,
        fonts_used: usize,
    ) -> Result<(), TextLayout> {
        let bytes = estimate_bytes(&key, &layout);
        if self.max_entries == 0 || bytes > self.max_bytes {
            return Err(layout);
        }
        self.tick += 1;
        let entry = Entry {
            key: key.to_owned(),
            layout,
            fonts_used,
            bytes,
            last_used: self.tick,
        };
        self.bytes += bytes;
        if let Some(replaced) = self.entries.insert(hash, entry) {
            // A hash collision: the slot now belongs to the newer key.
            self.bytes -= replaced.bytes;
        }
        if self.entries.len() > self.max_entries || self.bytes > self.max_bytes {
            self.evict(hash);
        }
        Ok(())
    }

    /// Drop the least recently used quarter (at least one entry), then keep
    /// dropping until both limits hold. Never drops `keep`.
    fn evict(&mut self, keep: u64) {
        let mut ticks: Vec<u64> = self.entries.values().map(|e| e.last_used).collect();
        let count = (ticks.len() / 4).max(1);
        let (_, threshold, _) = ticks.select_nth_unstable(count - 1);
        let threshold = *threshold;
        self.entries
            .retain(|hash, entry| *hash == keep || entry.last_used > threshold);
        self.bytes = self.entries.values().map(|e| e.bytes).sum();
        while self.entries.len() > self.max_entries || self.bytes > self.max_bytes {
            let Some(oldest) = self
                .entries
                .iter()
                .filter(|(hash, _)| **hash != keep)
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(hash, _)| *hash)
            else {
                break;
            };
            if let Some(entry) = self.entries.remove(&oldest) {
                self.bytes -= entry.bytes;
            }
        }
    }

    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.bytes = 0;
    }

    pub(crate) fn hits(&self) -> u64 {
        self.hits
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    #[cfg(test)]
    pub(crate) fn bytes(&self) -> usize {
        self.bytes
    }
}

/// Approximate heap and inline size of one entry.
fn estimate_bytes(key: &ShapeKey<'_>, layout: &TextLayout) -> usize {
    std::mem::size_of::<Entry>()
        + key.text.len()
        + key.family.len()
        + layout.glyphs.len() * std::mem::size_of::<ShapedGlyph>()
        + layout.raster_glyphs.len() * std::mem::size_of::<RasterGlyph>()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &str) -> ShapeKey<'_> {
        ShapeKey {
            text,
            family: "sans-serif",
            font_size: 16.0,
            line_height: 20.0,
            bold: false,
            italic: false,
            max_width: Some(80.0),
            wrap: TextWrap::Word,
            scale: 1.0,
        }
    }

    fn layout(glyphs: usize) -> TextLayout {
        TextLayout {
            width: glyphs as f32,
            height: 20.0,
            line_count: 1,
            baseline: 16.0,
            glyphs: (0..glyphs)
                .map(|i| ShapedGlyph {
                    line: 0,
                    byte_range: i..i + 1,
                    x: i as f32,
                    y: 16.0,
                    advance: 1.0,
                })
                .collect(),
            raster_glyphs: Vec::new(),
        }
    }

    fn insert(cache: &mut ShapeCache, key: ShapeKey<'_>, glyphs: usize) {
        let hash = key.hash64();
        assert!(cache.insert(key, hash, layout(glyphs), 1).is_ok());
    }

    #[test]
    fn every_key_field_separates_entries() {
        let base = key("Label");
        let owned = base.to_owned();
        assert!(base.matches(&owned));
        let variants = [
            ShapeKey {
                text: "Label!",
                ..base
            },
            ShapeKey {
                family: "serif",
                ..base
            },
            ShapeKey {
                font_size: 16.5,
                ..base
            },
            ShapeKey {
                line_height: 24.0,
                ..base
            },
            ShapeKey { bold: true, ..base },
            ShapeKey {
                italic: true,
                ..base
            },
            ShapeKey {
                max_width: Some(80.5),
                ..base
            },
            ShapeKey {
                max_width: None,
                ..base
            },
            ShapeKey {
                wrap: TextWrap::Glyph,
                ..base
            },
            ShapeKey {
                wrap: TextWrap::None,
                ..base
            },
            ShapeKey {
                wrap: TextWrap::WordOrGlyph,
                ..base
            },
            ShapeKey {
                scale: 1.25,
                ..base
            },
        ];
        for variant in variants {
            assert!(!variant.matches(&owned), "{variant:?} reads {base:?}");
            let mut cache = ShapeCache::default();
            insert(&mut cache, base, 3);
            assert_eq!(cache.touch(&variant, variant.hash64()), None, "{variant:?}");
            assert_eq!(cache.touch(&base, base.hash64()), Some(1));
        }
    }

    #[test]
    fn a_colliding_hash_is_a_miss_not_a_stale_hit() {
        let mut cache = ShapeCache::default();
        let stored = key("one");
        let hash = stored.hash64();
        assert!(cache.insert(stored, hash, layout(2), 1).is_ok());
        // Same slot, different key: must not return the stored layout.
        assert_eq!(cache.touch(&key("two"), hash), None);
        assert_eq!(cache.hits(), 0);
    }

    #[test]
    fn entry_limit_drops_least_recently_used() {
        let mut cache = ShapeCache::with_limits(4, usize::MAX);
        let texts = ["a", "b", "c", "d"];
        for text in texts {
            insert(&mut cache, key(text), 1);
        }
        // Use "a" so that "b" is now the oldest.
        assert!(cache.touch(&key("a"), key("a").hash64()).is_some());
        insert(&mut cache, key("e"), 1);
        assert!(cache.len() <= 4);
        assert!(
            cache.touch(&key("b"), key("b").hash64()).is_none(),
            "oldest dropped"
        );
        for text in ["a", "e"] {
            assert!(
                cache.touch(&key(text), key(text).hash64()).is_some(),
                "{text} kept"
            );
        }
    }

    #[test]
    fn byte_limit_holds_and_oversized_layouts_are_not_kept() {
        let one = estimate_bytes(&key("x"), &layout(10));
        let mut cache = ShapeCache::with_limits(usize::MAX, one * 3);
        for text in ["p", "q", "r", "s", "t", "u"] {
            insert(&mut cache, key(text), 10);
            assert!(cache.bytes() <= one * 3, "{} > {}", cache.bytes(), one * 3);
            let sum: usize = cache.entries.values().map(|e| e.bytes).sum();
            assert_eq!(cache.bytes(), sum);
        }
        assert!(cache.touch(&key("u"), key("u").hash64()).is_some());
        let huge = key("huge");
        assert!(
            cache
                .insert(huge, huge.hash64(), layout(10_000), 1)
                .is_err()
        );
        assert!(
            ShapeCache::with_limits(0, usize::MAX)
                .insert(huge, huge.hash64(), layout(1), 1)
                .is_err()
        );
    }
}
