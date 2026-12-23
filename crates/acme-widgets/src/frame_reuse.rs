//! Keep a frame's layout for the next one when only its paint can differ.

/// What the host reported since the last frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Pending {
    /// Nothing: anything may have changed.
    #[default]
    Unknown,
    /// Only changes that the widget tree and layout do not read.
    PaintOnly,
    /// Something they may read.
    Layout,
}

/// Decides whether a frame may use the last frame's layout again.
///
/// Hover, a press highlight or a scroll offset change what is painted, but
/// usually neither the widget tree nor its layout. A host that says so with
/// [`paint_only`](Self::paint_only) can skip building both.
///
/// - `K` is what the layout was built from that no event reports: the window
///   size, the scale factor, the theme. Use one `FrameReuse` per window, or
///   put the `WindowId` in the key.
/// - `L` is whatever later phases need, such as the widget tree, its
///   `LayoutNode` and `LayoutSnapshot`.
///
/// Reuse is opt-in. A frame rebuilds when the host reported nothing, when it
/// reported [`invalidate`](Self::invalidate) in any order with `paint_only`,
/// or when the key differs.
///
/// **Report every change the widget tree or layout may read.** An unreported
/// one followed by `paint_only` paints the old layout, and keeps doing so until
/// the next `invalidate`. Besides events that means timers and background
/// ticks, asynchronous results, accessibility actions, state the frame itself
/// writes back, and `FontSystem::set_default_family`. A hover that adds or
/// changes a widget, such as an opening tooltip, needs `invalidate` too. The
/// safe pattern is to call `invalidate` in every handler and `paint_only` only
/// in the few that are known to be plain.
///
/// ```
/// use acmeui_widgets::FrameReuse;
///
/// let mut reuse = FrameReuse::new();
/// let mut builds = 0;
/// let mut frame = |reuse: &mut FrameReuse<(u32, u32), String>, size| {
///     let layout = reuse.take(&size).unwrap_or_else(|| {
///         builds += 1;
///         "tree, layout and snapshot".to_string()
///     });
///     // ... paint from `layout` ...
///     reuse.keep(size, layout);
///     builds
/// };
///
/// assert_eq!(frame(&mut reuse, (800, 600)), 1);
/// reuse.paint_only(); // the pointer moved to another button
/// assert_eq!(frame(&mut reuse, (800, 600)), 1);
/// reuse.invalidate(); // a click changed the application
/// assert_eq!(frame(&mut reuse, (800, 600)), 2);
/// ```
#[derive(Clone, Debug)]
pub struct FrameReuse<K, L> {
    pending: Pending,
    last: Option<(K, L)>,
}

impl<K, L> Default for FrameReuse<K, L> {
    fn default() -> Self {
        Self {
            pending: Pending::Unknown,
            last: None,
        }
    }
}

impl<K: PartialEq, L> FrameReuse<K, L> {
    /// With no layout to reuse.
    pub fn new() -> Self {
        Self::default()
    }

    /// Something changed that only painting reads.
    pub fn paint_only(&mut self) {
        if self.pending == Pending::Unknown {
            self.pending = Pending::PaintOnly;
        }
    }

    /// Something changed that the widget tree or its layout may read. It
    /// outweighs every `paint_only` before the next frame.
    pub fn invalidate(&mut self) {
        self.pending = Pending::Layout;
    }

    /// Start a frame: the last layout, if this frame may use it. Without one,
    /// build it. Either way hand it back with [`keep`](Self::keep).
    pub fn take(&mut self, key: &K) -> Option<L> {
        let pending = std::mem::take(&mut self.pending);
        let (built_from, layout) = self.last.take()?;
        (pending == Pending::PaintOnly && built_from == *key).then_some(layout)
    }

    /// End a frame: keep the layout it was painted from.
    pub fn keep(&mut self, key: K, layout: L) {
        self.last = Some((key, layout));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Report `events` (`true` is `paint_only`), then ask with `key`.
    fn reused(events: &[bool], key: u32) -> bool {
        let mut reuse = FrameReuse::new();
        assert_eq!(reuse.take(&1), None, "first frame");
        reuse.keep(1, "layout");
        for &paint_only in events {
            if paint_only {
                reuse.paint_only();
            } else {
                reuse.invalidate();
            }
        }
        reuse.take(&key).is_some()
    }

    #[test]
    fn only_reported_paint_changes_with_the_same_key_reuse() {
        assert!(reused(&[true], 1));
        assert!(reused(&[true, true], 1));
        assert!(!reused(&[], 1), "nothing reported");
        assert!(!reused(&[true], 2), "another key");
        assert!(!reused(&[false], 1));
        assert!(!reused(&[true, false], 1));
        assert!(!reused(&[false, true], 1), "a later hover hides nothing");
    }

    #[test]
    fn a_report_counts_for_one_frame_and_a_lost_layout_is_not_reused() {
        let mut reuse = FrameReuse::new();
        reuse.keep((), 7);
        reuse.paint_only();
        assert_eq!(reuse.take(&()), Some(7));
        reuse.keep((), 7);
        assert_eq!(reuse.take(&()), None, "nothing reported since");
        // A frame that failed before `keep` leaves nothing behind.
        reuse.paint_only();
        assert_eq!(reuse.take(&()), None);
        // Neither does an old report made before the first frame.
        reuse.invalidate();
        assert_eq!(reuse.take(&()), None);
        reuse.keep((), 8);
        reuse.paint_only();
        assert_eq!(reuse.take(&()), Some(8));
    }
}
