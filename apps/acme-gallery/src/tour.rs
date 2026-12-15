//! A host-controlled inline tour. Each step names a target by its widget key;
//! the Gallery outlines the current step's target (ROADMAP 108) and dims
//! the rest of the target row with the scrim token (ROADMAP 156).
use super::*;
use acmeui_ui::overlay::{TourStep, tour};

/// The widget each tour step points at: (key, painted text).
pub(super) const TOUR_TARGETS: [(&str, &str); 3] = [
    ("gallery_tour_target_search", "Search · 搜尋"),
    ("gallery_tour_target_filters", "Filters · 篩選"),
    ("gallery_tour_target_export", "Export · 匯出"),
];

#[derive(Default)]
pub(super) struct TourDemo {
    pub current: usize,
    pub finished: bool,
    /// A step change asks the next frame to scroll its target into view.
    pub reveal: bool,
}

impl TourDemo {
    /// Key of the current step's target, while the tour runs.
    pub fn target(&self) -> Option<&'static str> {
        (!self.finished).then(|| TOUR_TARGETS.get(self.current).map(|(key, _)| *key))?
    }

    pub fn apply(&mut self, message: GalleryMessage) -> bool {
        match message {
            GalleryMessage::TourPrevious
                if !self.finished && self.current > 0 && self.current < 3 =>
            {
                self.current -= 1
            }
            GalleryMessage::TourNext if !self.finished && self.current < 2 => self.current += 1,
            GalleryMessage::TourFinish if !self.finished && self.current == 2 => {
                self.finished = true
            }
            GalleryMessage::TourRestart if self.finished => {
                self.current = 0;
                self.finished = false;
            }
            _ => return false,
        }
        // A finished tour has no target, so its reveal scrolls nothing.
        self.reveal = true;
        true
    }
}

impl Gallery {
    pub(super) fn tour_examples(&self) -> WidgetNode<GalleryMessage> {
        let mut examples = column().key("gallery_tour").gap(8.0);
        if self.tour.finished {
            examples = examples.child(label("Tour finished")).child(
                button("gallery_tour_restart", "Restart tour")
                    .on_click(GalleryMessage::TourRestart),
            );
        } else {
            let mut targets = row().key("gallery_tour_targets").gap(12.0);
            for (key, text) in TOUR_TARGETS {
                targets = targets.child(
                    card()
                        .key(key)
                        .variant(CardVariant::Outlined)
                        .padding(8.0)
                        .child(label(text))
                        .build(),
                );
            }
            let [search, filters, export] = TOUR_TARGETS.map(|(key, _)| key);
            examples = examples
                .child(label("Follow the inline steps; the host owns progress."))
                .child(targets.build())
                .child(
                    tour()
                        .key("gallery_tour_control")
                        .step(
                            TourStep::new("Welcome")
                                .description("Search finds anything on the page.")
                                .target(search),
                        )
                        .step(
                            TourStep::new("Actions")
                                .description("Filters narrow the results.")
                                .target(filters),
                        )
                        .step(
                            TourStep::new("Ready")
                                .description("Export what you found, then finish.")
                                .target(export),
                        )
                        .current(self.tour.current)
                        .on_prev(GalleryMessage::TourPrevious)
                        .on_next(GalleryMessage::TourNext)
                        .on_finish(GalleryMessage::TourFinish),
                );
        }
        examples.build()
    }
}

impl Gallery {
    /// Where the current tour step's target is painted, in page coordinates.
    pub(super) fn update_tour_spotlight(
        &mut self,
        description: &WidgetNode<GalleryMessage>,
        root: &LayoutNode,
        snapshot: &acmeui_layout::LayoutSnapshot,
    ) {
        self.tour_spotlight = (self.selected_category == 4)
            .then(|| self.tour.target())
            .flatten()
            .and_then(|key| {
                let (_, node) = overlay_preview::find_preview_node(description, root, key)?;
                let rect = snapshot.get(node.id)?;
                Some([rect.x, rect.y, rect.width, rect.height])
            });
        // The dimmed area spans every tour target, padded past the ring.
        self.tour_area = self.tour_spotlight.and_then(|_| {
            let mut bounds: Option<[f32; 4]> = None;
            for (key, _) in TOUR_TARGETS {
                let (_, node) = overlay_preview::find_preview_node(description, root, key)?;
                let r = snapshot.get(node.id)?;
                let [l, t, rr, bb] = bounds.unwrap_or([r.x, r.y, r.x + r.width, r.y + r.height]);
                bounds = Some([
                    l.min(r.x),
                    t.min(r.y),
                    rr.max(r.x + r.width),
                    bb.max(r.y + r.height),
                ]);
            }
            let [l, t, r, b] = bounds?;
            let pad = 2.0 * SPOTLIGHT_GAP;
            Some([l - pad, t - pad, r - l + 2.0 * pad, b - t + 2.0 * pad])
        });
        if std::mem::take(&mut self.tour.reveal)
            && let Some([_, y, _, h]) = self.tour_spotlight
        {
            self.scroll = reveal_scroll(self.scroll, y, h, self.viewport_clip, self.max_scroll);
        }
    }

    /// Dim the target row around the tour target with the scrim token, then
    /// outline the target with the ring colour, scrolled with the page.
    pub(super) fn paint_tour_spotlight(&self, painter: &mut Painter<'_>, theme: &Theme) {
        let Some([x, y, w, h]) = self.tour_spotlight else {
            return;
        };
        let gap = SPOTLIGHT_GAP;
        let hole = [x - gap, y - gap, w + 2.0 * gap, h + 2.0 * gap];
        let scrim = theme_color(theme.colors.scrim);
        let style = acmeui_core::RectStyle {
            fill: acmeui_core::Color::TRANSPARENT,
            radius: theme.radii.md + gap,
            border_width: 2.0,
            border_color: theme_color(theme.colors.ring),
        };
        let [cx, cy, cw, ch] = self.viewport_clip;
        let scroll = self.scroll;
        painter.with_clip(Rect::new(cx, cy, cw, ch), |painter| {
            painter.with_offset(0.0, -scroll, |painter| {
                if let Some(area) = self.tour_area {
                    for [px, py, pw, ph] in scrim_pieces(area, hole) {
                        painter.fill_rect(Rect::new(px, py, pw, ph), scrim);
                    }
                }
                painter.rect(
                    Rect::new(x - gap, y - gap, w + 2.0 * gap, h + 2.0 * gap),
                    style,
                );
            });
        });
    }
}

/// Space between the tour target and its ring outline.
const SPOTLIGHT_GAP: f32 = 3.0;

/// `area` minus `hole` as up to four rectangles: the bands above and below
/// the hole, then the parts left and right of it. `hole` is clipped to
/// `area` first; a hole outside it leaves `area` whole.
pub(super) fn scrim_pieces(area: [f32; 4], hole: [f32; 4]) -> Vec<[f32; 4]> {
    let [ax, ay, aw, ah] = area;
    let (ar, ab) = (ax + aw, ay + ah);
    let left = hole[0].clamp(ax, ar);
    let right = (hole[0] + hole[2]).clamp(ax, ar);
    let top = hole[1].clamp(ay, ab);
    let bottom = (hole[1] + hole[3]).clamp(ay, ab);
    if left >= right || top >= bottom {
        return vec![area];
    }
    [
        [ax, ay, aw, top - ay],
        [ax, bottom, aw, ab - bottom],
        [ax, top, left - ax, bottom - top],
        [right, top, ar - right, bottom - top],
    ]
    .into_iter()
    .filter(|[_, _, w, h]| *w > 0.0 && *h > 0.0)
    .collect()
}

/// Space kept between a revealed target and the viewport edge.
const REVEAL_MARGIN: f32 = 16.0;

/// The smallest scroll change that shows `[y, y + h]` (page coordinates)
/// inside the viewport with a margin; an already visible target keeps
/// `scroll`.
pub(super) fn reveal_scroll(scroll: f32, y: f32, h: f32, clip: [f32; 4], max: f32) -> f32 {
    let [_, top, _, height] = clip;
    let wanted = if y - scroll < top + REVEAL_MARGIN {
        y - top - REVEAL_MARGIN
    } else if y + h - scroll > top + height - REVEAL_MARGIN {
        y + h + REVEAL_MARGIN - top - height
    } else {
        scroll
    };
    wanted.clamp(0.0, max)
}
