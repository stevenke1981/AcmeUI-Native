//! What changed since the previous frame (ROADMAP 235, W1).
//!
//! Every command of a scene gets a [`Record`]: a fingerprint of everything that
//! decides the pixels it paints, and the pixel rectangle that holds them. The
//! rectangles of records that differ from the previous frame's are all that must
//! be redrawn. Anything a record cannot describe forces a full redraw.

use acmeui_core::{
    AtlasUpload, Color, DrawCommand, GlyphDraw, ImagePrimitive, Logical, QuadPrimitive, Rect,
    Rgba8Image, Scene, TextPrimitive,
};

use super::{
    Bounds,
    layer::{Damage, command_damage},
    pack,
};

/// Most rectangles redrawn in one frame.
pub(super) const MAX_RECTS: usize = 8;

/// The rectangles to redraw. They never overlap.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DamageList {
    rects: [Damage; MAX_RECTS],
    len: usize,
}

impl DamageList {
    /// One rectangle over the whole frame, even an empty one: a full redraw
    /// must still run so that atlas uploads are applied.
    fn full(width: u32, height: u32) -> Self {
        let mut list = Self::default();
        list.rects[0] = Damage::full(width, height);
        list.len = 1;
        list
    }

    pub(super) fn as_slice(&self) -> &[Damage] {
        &self.rects[..self.len]
    }

    pub(super) fn area(&self) -> usize {
        self.as_slice().iter().map(|rect| rect.area()).sum()
    }

    fn remove(&mut self, index: usize) -> Damage {
        let rect = self.rects[index];
        self.len -= 1;
        self.rects[index] = self.rects[self.len];
        rect
    }

    /// Add a rectangle, absorbing every one it overlaps. When the list is full,
    /// merge it with the one that grows least.
    pub(super) fn add(&mut self, rect: Option<Damage>) {
        let Some(mut rect) = rect else { return };
        loop {
            let overlapping = self
                .as_slice()
                .iter()
                .position(|other| other.intersect(rect).is_some());
            let index = match overlapping {
                Some(index) => index,
                None if self.len < MAX_RECTS => break,
                None => (0..self.len)
                    .min_by_key(|&i| rect.union(self.rects[i]).area() - self.rects[i].area())
                    .unwrap_or(0),
            };
            rect = rect.union(self.remove(index));
        }
        self.rects[self.len] = rect;
        self.len += 1;
    }
}

/// What one command paints.
#[derive(Clone, Copy)]
pub(super) struct Record {
    fingerprint: u64,
    /// Conservative pixel bounds; `None` when the command paints nothing.
    pub(super) bounds: Option<Damage>,
    /// The intersection of the clips open at this command.
    pub(super) clip: Option<Bounds>,
    /// `BeginLayer` or `EndLayer`.
    layer: bool,
}

#[derive(Default)]
struct Snapshot {
    records: Vec<Record>,
    /// The images drawn, in command order. While their pixel buffers are alive
    /// no other buffer can take the address that is part of a fingerprint, and
    /// the buffers are immutable, so an equal address means equal pixels.
    images: Vec<Rgba8Image>,
    clear: u32,
}

/// Record storage for two frames; both keep their capacity.
#[derive(Default)]
pub(super) struct FrameDiff {
    previous: Snapshot,
    current: Snapshot,
    clips: Vec<Bounds>,
    /// The framebuffer holds exactly what `previous` describes.
    valid: bool,
    /// The frame being drawn leaves something that records cannot show.
    stale: bool,
}

impl FrameDiff {
    /// Redraw everything next time.
    pub(super) fn invalidate(&mut self) {
        self.valid = false;
    }

    /// Record a validated scene and return what must be redrawn. Until
    /// [`commit`](Self::commit) the framebuffer counts as unknown, so a frame
    /// that fails part way is redrawn in full.
    pub(super) fn plan(
        &mut self,
        scene: &Scene,
        scale: f32,
        width: u32,
        height: u32,
    ) -> DamageList {
        let mut full = !self.valid;
        self.valid = false;
        let mut uploads = false;
        let snapshot = &mut self.current;
        snapshot.records.clear();
        snapshot.images.clear();
        snapshot.clear = pack(scene.clear_color());
        self.clips.clear();
        for command in scene.commands() {
            let clip = self.clips.last().copied();
            let mut buffer = std::ptr::null();
            match command {
                DrawCommand::PushClip(rect) => {
                    let next = Bounds::from_rect(*rect, scale);
                    self.clips
                        .push(clip.map_or(next, |existing| existing.intersect(next)));
                }
                DrawCommand::PopClip => {
                    self.clips.pop();
                }
                DrawCommand::Text(text) => uploads |= !text.uploads.is_empty(),
                DrawCommand::Image(image) => {
                    // An app may build equal pixels anew every frame. The
                    // buffer the shown frame already holds for them stands in,
                    // so their address, and the fingerprint, stay the same.
                    let shown = &self.previous.images;
                    let known = shown
                        .get(snapshot.images.len())
                        .filter(|old| same_pixels(old, &image.image))
                        .or_else(|| shown.iter().find(|old| same_pixels(old, &image.image)))
                        .unwrap_or(&image.image);
                    buffer = known.pixels().as_ptr();
                    snapshot.images.push(known.clone());
                }
                // `blend` turns a NaN opacity into writes over the layer's
                // whole bounding box, which no single command covers.
                DrawCommand::BeginLayer(params) => full |= params.opacity.is_nan(),
                DrawCommand::EndLayer | DrawCommand::Quad(_) | DrawCommand::Mesh { .. } => {}
            }
            snapshot.records.push(Record {
                fingerprint: fingerprint(command, clip, buffer),
                bounds: command_damage(command, scale, clip, width, height),
                clip,
                layer: matches!(command, DrawCommand::BeginLayer(_) | DrawCommand::EndLayer),
            });
        }
        self.stale = uploads && rewrites_read_texels(scene.commands());
        if full || uploads || snapshot.clear != self.previous.clear {
            return DamageList::full(width, height);
        }
        let frame = Damage::full(width, height).area();
        match diff(&self.previous.records, &snapshot.records) {
            // Above three quarters of the frame, one full pass is cheaper.
            Some(damage) if damage.area() * 4 <= frame * 3 => damage,
            _ => DamageList::full(width, height),
        }
    }

    /// The records of the scene given to [`plan`](Self::plan).
    pub(super) fn records(&self) -> &[Record] {
        &self.current.records
    }

    /// The framebuffer now shows the recorded scene.
    pub(super) fn commit(&mut self) {
        std::mem::swap(&mut self.previous, &mut self.current);
        // Only the shown frame's pixel buffers stay alive.
        self.current.images.clear();
        self.valid = !self.stale;
    }
}

/// The rectangles where two frames can differ, or `None` when only a full
/// redraw is safe. Commands keep painter order, so a pixel outside every
/// changed record's bounds sees the same commands in both frames.
fn diff(old: &[Record], new: &[Record]) -> Option<DamageList> {
    let same = |a: &Record, b: &Record| a.fingerprint == b.fingerprint;
    let mut damage = DamageList::default();
    if old.len() == new.len() {
        for (a, b) in old.iter().zip(new) {
            if !same(a, b) {
                if a.layer || b.layer {
                    return None;
                }
                damage.add(a.bounds);
                damage.add(b.bounds);
            }
        }
    } else {
        let prefix = old.iter().zip(new).take_while(|(a, b)| same(a, b)).count();
        let suffix = old
            .iter()
            .rev()
            .zip(new.iter().rev())
            .take(old.len().min(new.len()) - prefix)
            .take_while(|(a, b)| same(a, b))
            .count();
        let changed = old[prefix..old.len() - suffix]
            .iter()
            .chain(&new[prefix..new.len() - suffix]);
        for record in changed {
            if record.layer {
                return None;
            }
            damage.add(record.bounds);
        }
    }
    Some(damage)
}

/// Whether two images draw alike. The buffers are compared only when all else
/// matches, and byte by byte only when they are not one.
fn same_pixels(a: &Rgba8Image, b: &Rgba8Image) -> bool {
    a.key() == b.key()
        && a.revision() == b.revision()
        && a.width() == b.width()
        && a.height() == b.height()
        && (std::ptr::eq(a.pixels(), b.pixels()) || a.pixels() == b.pixels())
}

/// Whether an upload replaces atlas texels that an earlier draw of the same
/// scene read. The next frame, without the upload, would read other texels.
fn rewrites_read_texels(commands: &[DrawCommand]) -> bool {
    commands.iter().enumerate().any(|(at, command)| {
        let DrawCommand::Text(text) = command else {
            return false;
        };
        text.uploads.iter().any(|upload| {
            commands[..at].iter().any(|earlier| {
                matches!(earlier, DrawCommand::Text(drawn)
                    if drawn.glyphs.iter().any(|glyph| reads(glyph, upload)))
            })
        })
    })
}

fn reads(glyph: &GlyphDraw, upload: &AtlasUpload) -> bool {
    let overlap = |from: u32, size: f32, origin: u32, len: u32| {
        // A glyph reads at most this many texels from its atlas origin.
        let read = (size.max(0.0).ceil() as u64).saturating_add(1);
        u64::from(from) < u64::from(origin) + u64::from(len)
            && u64::from(origin) < u64::from(from).saturating_add(read)
    };
    glyph.format == upload.format
        && glyph.atlas_page == upload.page
        && overlap(glyph.atlas_x, glyph.width, upload.origin[0], upload.size[0])
        && overlap(
            glyph.atlas_y,
            glyph.height,
            upload.origin[1],
            upload.size[1],
        )
}

/// A 64-bit hash fed one word at a time (the splitmix64 step). Each step is a
/// bijection, so changing any single word always changes the result.
#[derive(Default)]
struct Fingerprint(u64);

impl Fingerprint {
    fn word(&mut self, word: u64) {
        let mut z = (self.0 ^ word).wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        self.0 = z ^ (z >> 31);
    }
    fn pair(&mut self, a: u32, b: u32) {
        self.word(u64::from(a) << 32 | u64::from(b));
    }
    fn floats(&mut self, a: f32, b: f32) {
        self.pair(a.to_bits(), b.to_bits());
    }
    fn color(&mut self, color: Color) {
        let Color { r, g, b, a } = color;
        self.floats(r, g);
        self.floats(b, a);
    }
    fn rect(&mut self, rect: Rect<Logical>) {
        self.floats(rect.origin.x.get(), rect.origin.y.get());
        self.floats(rect.size.width.get(), rect.size.height.get());
    }
    fn clip(&mut self, clip: Option<Bounds>) {
        match clip {
            None => self.word(0),
            Some(c) => {
                self.word(1);
                self.floats(c.left, c.top);
                self.floats(c.right, c.bottom);
            }
        }
    }
}

/// Everything that decides what `command` paints under `clip`. Scale, frame
/// size, clear colour and atlas contents are watched by [`FrameDiff::plan`].
/// `buffer` is the address an image's pixels are known by, null otherwise.
/// The patterns name every field so that a new one cannot be missed.
fn fingerprint(command: &DrawCommand, clip: Option<Bounds>, buffer: *const u8) -> u64 {
    let mut hash = Fingerprint::default();
    match command {
        DrawCommand::Quad(quad) => {
            let QuadPrimitive {
                rect,
                color,
                radius,
                border_width,
                border_color,
            } = *quad;
            hash.word(1);
            hash.clip(clip);
            hash.rect(rect);
            hash.color(color);
            hash.floats(radius, border_width);
            hash.color(border_color);
        }
        DrawCommand::Mesh { triangles, color } => {
            hash.word(2);
            hash.clip(clip);
            hash.color(*color);
            hash.word(triangles.len() as u64);
            for point in triangles.iter().flatten() {
                hash.floats(point.x.get(), point.y.get());
            }
        }
        DrawCommand::Text(TextPrimitive {
            origin,
            color,
            glyphs,
            uploads: _, // any upload redraws the whole frame
        }) => {
            hash.word(3);
            hash.clip(clip);
            hash.floats(origin.x.get(), origin.y.get());
            hash.color(*color);
            hash.word(glyphs.len() as u64);
            for glyph in glyphs {
                let GlyphDraw {
                    x,
                    y,
                    width,
                    height,
                    atlas_x,
                    atlas_y,
                    atlas_page,
                    format,
                } = *glyph;
                hash.floats(x, y);
                hash.floats(width, height);
                hash.pair(atlas_x, atlas_y);
                hash.pair(atlas_page, format as u32);
            }
        }
        DrawCommand::Image(ImagePrimitive { image, rect, fit }) => {
            hash.word(4);
            hash.clip(clip);
            hash.rect(*rect);
            hash.word(*fit as u64);
            hash.word(image.key().get());
            hash.word(image.revision());
            hash.pair(image.width(), image.height());
            // The same key and revision may still carry other pixels.
            hash.word(buffer as usize as u64);
            hash.word(image.pixels().len() as u64);
        }
        // Layer compositing and the clip commands do not depend on the clip.
        DrawCommand::BeginLayer(params) => {
            hash.word(5);
            hash.word(u64::from(params.opacity.to_bits()));
        }
        DrawCommand::EndLayer => hash.word(6),
        DrawCommand::PushClip(rect) => {
            hash.word(7);
            hash.rect(*rect);
        }
        DrawCommand::PopClip => hash.word(8),
    }
    hash.0
}
