//! Frame rendering context and standalone render functions (Layer 4).
//!
//! All functions are pure with respect to `Gallery` — state is passed explicitly
//! via [`RenderCtx`] so that rendering logic is decoupled from app state.

use acmeui_core::{NodeId, Painter, Scene};
use acmeui_layout::{LayoutNode, LayoutSnapshot, WidgetLayoutContext};
use acmeui_text::{FontSystem, GlyphAtlas};
use acmeui_textinput::{TextInputState, render_text_input};
use acmeui_theme::Theme;
use acmeui_widgets::{ButtonState, WidgetNode, button};

use crate::events::scroll_text_input_to_caret;
use crate::render::layout::GalleryNodeIds;
use crate::render::{
    add_text, find_text_input_marker, rect_from_array, rect_style, render_content,
};
use crate::types::{CATEGORIES, Density, GalleryMessage};

// ── Render Context ──────────────────────────────────────────────────────────

/// Per-frame rendering context — bundles all parameters needed by render
/// functions so they never access `Gallery` directly (pure).
pub struct RenderCtx<'a> {
    // Output scene
    pub scene: &'a mut Scene,

    // Font / glyph systems (mutated by add_text / render_text_input)
    pub fonts: &'a mut FontSystem,
    pub atlas: &'a mut GlyphAtlas,

    // Per-frame computed pipeline data
    pub snapshot: &'a LayoutSnapshot,
    pub ids: &'a GalleryNodeIds,
    pub description: &'a WidgetNode<GalleryMessage>,
    pub root: &'a LayoutNode,
    pub theme: &'a Theme,
    pub scale: f32,

    // Gallery interaction state (immutable for this frame)
    pub hovered: Option<usize>,
    pub pressed: Option<usize>,
    pub focused: usize,
    pub show_focus_rings: bool,
    pub selected_category: usize,
    pub selected_page: usize,
    pub scroll: f32,

    // Toolbar labels (computed from Gallery state before rendering)
    pub toolbar_labels: &'a [&'a str; 3],

    // Mutable text‑input / IME state
    pub text_input_rect: &'a mut [f32; 4],
    pub text_input: &'a mut TextInputState,
    pub ime_caret_window_rect: &'a mut Option<[f32; 4]>,
    pub ime_text: &'a mut String,
}

// ── Layer 4 Render Functions ────────────────────────────────────────────────

/// Render sidebar: background → title → 8 category buttons.
pub fn render_sidebar(ctx: &mut RenderCtx) {
    let colors = ctx.theme.colors;
    let mut painter = Painter::on(ctx.scene);

    // Background
    if let Some(r) = ctx.snapshot.get(ctx.ids.sidebar) {
        painter.rect(
            rect_from_array([r.x, r.y, r.width, r.height]),
            rect_style(colors.surface, 0.0, 1.0, colors.border),
        );
    }

    // Title
    if let Some(r) = ctx.snapshot.get(ctx.ids.sidebar_label) {
        add_text(
            ctx.fonts,
            ctx.atlas,
            &mut painter,
            "AcmeUI",
            ([r.x + 4.0, r.y + 2.0], 18.0),
            colors.foreground,
            ctx.scale,
            None,
            ctx.theme.typography.line_height,
        );
    }

    // Category buttons
    for (i, &btn_id) in ctx.ids.sidebar_buttons.iter().enumerate() {
        let btn_idx = i;
        let Some(r) = ctx.snapshot.get(btn_id) else {
            continue;
        };
        let is_selected = i == ctx.selected_category;
        let st = ButtonState {
            hovered: ctx.hovered == Some(btn_idx),
            pressed: ctx.pressed == Some(btn_idx),
            focused: ctx.focused == btn_idx,
        };
        let (bg, fg) = if is_selected {
            ctx.theme.selected_item_colors()
        } else if st.hovered {
            (colors.ghost_hover, colors.foreground)
        } else {
            (colors.surface, colors.foreground)
        };
        painter.rect(
            rect_from_array([r.x, r.y, r.width, r.height]),
            rect_style(
                bg,
                ctx.theme.radii.md,
                if is_selected || (st.focused && ctx.show_focus_rings) {
                    2.0
                } else {
                    1.0
                },
                if st.focused {
                    colors.ring
                } else {
                    colors.border
                },
            ),
        );
        if is_selected {
            // Marker lives in a fixed left gutter so the label origin is
            // identical whether or not the category is selected.
            add_text(
                ctx.fonts,
                ctx.atlas,
                &mut painter,
                CATEGORY_MARKER,
                (
                    [r.x + CATEGORY_MARKER_GUTTER, r.y + 9.0],
                    ctx.theme.typography.label,
                ),
                fg,
                ctx.scale,
                None,
                ctx.theme.typography.line_height,
            );
        }
        add_text(
            ctx.fonts,
            ctx.atlas,
            &mut painter,
            CATEGORIES[i].name,
            (
                [r.x + CATEGORY_LABEL_INSET, r.y + 9.0],
                ctx.theme.typography.label,
            ),
            fg,
            ctx.scale,
            None,
            ctx.theme.typography.line_height,
        );
    }
    let _ = painter.finish();
}

/// Marker painted for the selected category so selection is not conveyed by
/// colour alone (WCAG 1.4.1). It sits in a fixed gutter left of the label; the
/// label origin is the same selected or not. Hit rects come from layout.
const CATEGORY_MARKER: &str = "\u{25B8}";
const CATEGORY_MARKER_GUTTER: f32 = 8.0;
const CATEGORY_LABEL_INSET: f32 = 24.0;

/// Render toolbar: background → 3 toggle buttons.
pub fn render_toolbar(ctx: &mut RenderCtx) {
    let colors = ctx.theme.colors;
    let mut painter = Painter::on(ctx.scene);

    // Background
    if let Some(r) = ctx.snapshot.get(ctx.ids.toolbar) {
        painter.rect(
            rect_from_array([r.x, r.y, r.width, r.height]),
            rect_style(colors.surface, 0.0, 1.0, colors.border),
        );
    }

    // Buttons
    for (i, (&btn_id, &label_text)) in ctx
        .ids
        .toolbar_buttons
        .iter()
        .zip(ctx.toolbar_labels.iter())
        .enumerate()
    {
        let btn_idx = 8 + i;
        let Some(r) = ctx.snapshot.get(btn_id) else {
            continue;
        };
        let st = ButtonState {
            hovered: ctx.hovered == Some(btn_idx),
            pressed: ctx.pressed == Some(btn_idx),
            focused: ctx.focused == btn_idx,
        };
        let btn = button::<GalleryMessage>("", "");
        let resolved = btn.resolve_style(ctx.theme, st);
        painter.rect(
            rect_from_array([r.x, r.y, r.width, r.height]),
            rect_style(
                resolved.background,
                ctx.theme.radii.md,
                if st.focused && ctx.show_focus_rings {
                    2.0
                } else {
                    1.0
                },
                if st.focused {
                    resolved.focus
                } else {
                    resolved.border
                },
            ),
        );
        add_text(
            ctx.fonts,
            ctx.atlas,
            &mut painter,
            label_text,
            ([r.x + 12.0, r.y + 7.0], 13.0),
            resolved.foreground,
            ctx.scale,
            None,
            ctx.theme.typography.line_height,
        );
    }
    let _ = painter.finish();
}

/// Render scroll‑view page content via DFS widget dispatch.
pub fn render_page_content(ctx: &mut RenderCtx) {
    if let Some(sv_rect) = ctx.snapshot.get(ctx.ids.scroll_view) {
        let clip = [sv_rect.x, sv_rect.y, sv_rect.width, sv_rect.height];
        let mut btn_idx = 11;
        // Chrome was already painted above. Start at the scroll subtree,
        // matching the first content hit slot, and clip every primitive.
        let scroll_widget = &ctx.description.children()[1].children()[1];
        let scroll_layout = &ctx.root.children[1].children[1];
        let mut painter = Painter::on(ctx.scene);
        painter.with_clip(rect_from_array(clip), |painter| {
            render_content(
                painter,
                scroll_widget,
                scroll_layout,
                ctx.snapshot,
                ctx.theme,
                ctx.scale,
                ctx.scroll,
                clip,
                &mut btn_idx,
                ctx.hovered,
                ctx.pressed,
                ctx.focused,
                ctx.fonts,
                ctx.atlas,
                ctx.show_focus_rings,
            );
        });
        let _ = painter.finish();
    }
}

/// Render the TextInput overlay on the Inputs / TextInput page.
pub fn render_text_input_overlay(ctx: &mut RenderCtx) {
    #[allow(clippy::collapsible_if)]
    if ctx.selected_category == 1 && ctx.selected_page == 1 {
        if let Some(ph_id) = find_text_input_marker(ctx.description, ctx.root) {
            if let Some(ph) = ctx.snapshot.get(ph_id) {
                let y = ph.y - ctx.scroll;
                let rect = [ph.x, y, ph.width, ph.height];
                *ctx.text_input_rect = rect;
                // Keep the caret inside the field before the text is drawn, so
                // the glyphs and the IME caret rect use the same scroll offset.
                scroll_text_input_to_caret(ctx.text_input, rect, ctx.theme, ctx.fonts, ctx.scale);
                let focused = ctx.text_input.focused;
                render_text_input(
                    ctx.scene,
                    ctx.text_input,
                    ctx.fonts,
                    ctx.atlas,
                    rect,
                    ctx.theme,
                    ctx.scale,
                    focused,
                    None,
                );
                // IME caret cache refresh is handled by the caller after this returns.

                if !ctx.ime_text.is_empty() {
                    let mut painter = Painter::on(ctx.scene);
                    add_text(
                        ctx.fonts,
                        ctx.atlas,
                        &mut painter,
                        &format!("Committed: {}", ctx.ime_text),
                        ([ph.x + 2.0, y + ph.height + 6.0], 14.0),
                        ctx.theme.colors.muted_foreground,
                        ctx.scale,
                        None,
                        ctx.theme.typography.line_height,
                    );
                    let _ = painter.finish();
                }
            }
        }
    } else {
        *ctx.text_input_rect = [0.0; 4];
        if ctx.ime_caret_window_rect.is_some() {
            *ctx.ime_caret_window_rect = None;
        }
    }
}

// ── Pipeline Helpers (pure computations extracted from frame()) ─────────────

/// Build a [`Theme`] from the `dark` flag.
pub fn build_theme(dark: bool) -> Theme {
    if dark { Theme::dark() } else { Theme::light() }
}

/// Build a [`WidgetLayoutContext`] from theme and scale factor.
pub fn build_layout_context(theme: &Theme, scale_factor: f32) -> WidgetLayoutContext {
    WidgetLayoutContext {
        body_font_size: theme.typography.body,
        body_line_height: theme.typography.body * theme.typography.line_height,
        label_font_size: theme.typography.label,
        // Theme `lg` control height (40 px); also the TextInput field height.
        control_height: theme.control_height(3),
        scale_factor,
    }
}

/// Compute toolbar button labels from gallery state.
pub fn compute_toolbar_labels(
    dark: bool,
    density: Density,
    show_focus_rings: bool,
) -> [&'static str; 3] {
    [
        if dark { "☀ Light" } else { "🌙 Dark" },
        density.label(),
        if show_focus_rings {
            "Focus ✓"
        } else {
            "Focus ✗"
        },
    ]
}

/// Compute scroll metrics: returns `(max_scroll, clamped_scroll, scroll_clip_rect)`.
pub fn compute_scroll_state(
    snapshot: &LayoutSnapshot,
    scroll_view_id: NodeId,
    current_scroll: f32,
) -> (f32, f32, [f32; 4]) {
    let max_scroll = snapshot
        .scroll_metrics(scroll_view_id)
        .map(|m| (m.content_height - m.viewport_height).max(0.0))
        .unwrap_or(0.0);
    let clamped = current_scroll.clamp(0.0, max_scroll);
    let clip = snapshot
        .get(scroll_view_id)
        .map(|r| [r.x, r.y, r.width, r.height])
        .unwrap_or([0.0; 4]);
    (max_scroll, clamped, clip)
}
