//! Per-event-type dispatch functions (Layer 3).
//!
//! Each handler takes explicit mutable/immutable references to the
//! specific `Gallery` fields it needs — enabling Rust field-level borrow
//! checking instead of a monolithic `&mut self`.
//!
//! Architecture:
//!
//!   ┌────────────────────────────────────────────┐
//!   │  main.rs — event() match on PlatformEvent  │  Layer 3
//!   ├────────────────────────────────────────────┤     Event Dispatch
//!   │  dispatch.rs — per-event-type handlers      │
//!   ├────────────────────────────────────────────┤
//!   │  activate.rs — ActivationCtx + handle_msg  │  Layer 2
//!   │  ime.rs — compute_ime_caret_rect           │     State Transition
//!   ├────────────────────────────────────────────┤
//!   │  hit.rs — hit_test (pure query)            │  Layer 1
//!   └────────────────────────────────────────────┘     Query

use acmeui_core::PreeditCursor;
use acmeui_core::{ClickDetector, HitTestLayer, Point, PointerOutcome};
use acmeui_platform::PlatformKey;
use acmeui_textinput::TextInputState;

use crate::events::{ActivationCtx, handle_message, refresh_ime_caret_rect};
use crate::focus::{FocusTarget, target_at};
use crate::render::{point_in_rect, scrolled_hit_rect};
use crate::types::*;

// ── Pointer ─────────────────────────────────────────────────────────────────

/// Handle `PointerMoved` — update cursor, [`ClickDetector`], and `hovered`.
pub fn handle_pointer_moved(
    cursor: &mut (f32, f32),
    hovered: &mut Option<usize>,
    x: f32,
    y: f32,
    hit_layer: &HitTestLayer,
    click_detector: &mut ClickDetector,
) -> bool {
    *cursor = (x, y);
    let pt = Point::new(x, y);
    let _ = click_detector.on_pointer_move(hit_layer, pt);
    let next = hit_layer.hit_test(pt).map(|hit| hit.tag as usize);
    let changed = next != *hovered;
    *hovered = next;
    changed
}

/// Handle `PointerButton { pressed: true }` — text-input focus + [`ClickDetector`] press.
#[allow(clippy::too_many_arguments)]
pub fn handle_pointer_pressed(
    pressed: &mut Option<usize>,
    text_input: &mut TextInputState,
    text_input_rect: [f32; 4],
    cursor: (f32, f32),
    hit_layer: &HitTestLayer,
    click_detector: &mut ClickDetector,
    button: u16,
    event_seq: &mut u64,
    dark: bool,
    fonts: &mut acmeui_text::FontSystem,
    last_scale_factor: f32,
    ime_caret_window_rect: &mut Option<[f32; 4]>,
) -> bool {
    let in_text = {
        let [tx, ty, tw, th] = text_input_rect;
        cursor.0 >= tx && cursor.0 <= tx + tw && cursor.1 >= ty && cursor.1 <= ty + th
    };
    text_input.focused = in_text;
    if !in_text {
        // Leaving the field ends any composition; see `drop_stale_preedit`.
        text_input.cancel_preedit();
    }
    *ime_caret_window_rect =
        refresh_ime_caret_rect(text_input, text_input_rect, dark, fonts, last_scale_factor);
    *event_seq = event_seq.saturating_add(1);
    let pt = Point::new(cursor.0, cursor.1);
    let _ = click_detector.on_pointer_button(hit_layer, button, true, pt, *event_seq as f64 * 0.25);
    *pressed = hit_layer.hit_test(pt).map(|hit| hit.tag as usize);
    true
}

/// Handle `PointerButton { pressed: false }` — [`ClickDetector`] activation dispatch.
#[allow(clippy::too_many_arguments)]
pub fn handle_pointer_released(
    pressed: &mut Option<usize>,
    cursor: (f32, f32),
    button_info: &[HitRegion],
    hit_layer: &HitTestLayer,
    click_detector: &mut ClickDetector,
    button: u16,
    event_seq: &mut u64,
    mut act_ctx: ActivationCtx,
) -> bool {
    let prev_pressed = pressed.take();
    *event_seq = event_seq.saturating_add(1);
    let pt = Point::new(cursor.0, cursor.1);
    let outcomes =
        click_detector.on_pointer_button(hit_layer, button, false, pt, *event_seq as f64 * 0.25);
    let mut activated_idx = None;
    for outcome in outcomes {
        if let PointerOutcome::Clicked { id, .. } = outcome
            && let Some(hit) = hit_layer.hit_test(pt).filter(|hit| hit.id == id)
        {
            let idx = hit.tag as usize;
            if prev_pressed == Some(idx) {
                activated_idx = Some(idx);
                break;
            }
        }
    }
    activated_idx.is_some_and(|index| {
        button_info
            .get(index)
            .is_some_and(|region| handle_message(&mut act_ctx, region.message))
    })
}

// ── Scroll ───────────────────────────────────────────────────────────────────

/// Handle `Scroll` — virtual-list or content scroll.
#[allow(clippy::too_many_arguments)]
pub fn handle_scroll_event(
    selected_category: usize,
    selected_page: usize,
    cursor: (f32, f32),
    vlist_viewport_rect: [f32; 4],
    scroll: f32,
    max_scroll: f32,
    vlist_scroll: &mut f32,
    gallery_scroll: &mut f32,
    delta_y: f32,
) -> bool {
    let vlist_screen = scrolled_hit_rect(vlist_viewport_rect, scroll);
    if selected_category == 4
        && selected_page == 3
        && vlist_viewport_rect[2] > 0.0
        && point_in_rect(cursor.0, cursor.1, vlist_screen)
    {
        *vlist_scroll = (*vlist_scroll - delta_y).clamp(0.0, crate::helpers::vlist_max_scroll());
        return true;
    }
    *gallery_scroll = (*gallery_scroll - delta_y).clamp(0.0, max_scroll);
    true
}

// ── Keys ─────────────────────────────────────────────────────────────────────

/// Handle `Tab` key — blur text-input / cycle focused button.
///
/// Updates both the index and its stable [`FocusTarget`].
#[allow(clippy::too_many_arguments)]
pub fn handle_tab_key(
    focused: &mut usize,
    focused_target: &mut Option<FocusTarget>,
    text_input: &mut TextInputState,
    text_input_rect: [f32; 4],
    dark: bool,
    fonts: &mut acmeui_text::FontSystem,
    last_scale_factor: f32,
    ime_caret_window_rect: &mut Option<[f32; 4]>,
    button_info: &[HitRegion],
    shift: bool,
) -> bool {
    if text_input.focused {
        text_input.focused = false;
        text_input.cancel_preedit();
        *ime_caret_window_rect =
            refresh_ime_caret_rect(text_input, text_input_rect, dark, fonts, last_scale_factor);
    }
    let count = button_info.len();
    if count > 0 {
        *focused = if shift {
            (*focused + count - 1) % count
        } else {
            (*focused + 1) % count
        };
    }
    *focused_target = target_at(button_info, *focused);
    true
}

/// Handle `Enter` / `Space` — activate focused button.
///
/// Does nothing when `focused` is outside `button_info` (for example after a
/// page change that has not yet been re-resolved).
pub fn handle_enter_space_key(
    text_input: &TextInputState,
    button_info: &[HitRegion],
    focused: usize,
    mut act_ctx: ActivationCtx,
) -> bool {
    if text_input.focused {
        return false;
    }
    let Some(region) = button_info.get(focused) else {
        return false;
    };
    handle_message(&mut act_ctx, region.message)
}

/// Handle tree-navigation arrow keys (Data > Tree page).
pub fn handle_tree_arrow_key(
    key: &PlatformKey,
    tree_selected: &mut Option<&'static str>,
    tree_expanded: &mut u32,
) -> bool {
    match key {
        PlatformKey::ArrowRight => {
            if let Some(sel) = *tree_selected {
                *tree_expanded = crate::helpers::tree_set_expanded(*tree_expanded, sel, true);
            }
            true
        }
        PlatformKey::ArrowLeft => {
            if let Some(sel) = *tree_selected {
                *tree_expanded = crate::helpers::tree_set_expanded(*tree_expanded, sel, false);
            }
            true
        }
        PlatformKey::Home => {
            *tree_selected = Some("docs");
            true
        }
        PlatformKey::End => {
            *tree_selected = if crate::helpers::tree_is_expanded(*tree_expanded, "code") {
                if crate::helpers::tree_is_expanded(*tree_expanded, "code_src") {
                    Some("code_lib")
                } else {
                    Some("code_toml")
                }
            } else {
                Some("code")
            };
            true
        }
        _ => false,
    }
}

/// Handle general key events for text input (Ctrl+C/V, navigation, etc.).
#[allow(clippy::too_many_arguments)]
pub fn handle_general_key(
    text_input: &mut TextInputState,
    key: &PlatformKey,
    pressed: bool,
    ctrl: bool,
    shift: bool,
    text: Option<&str>,
    clipboard: &Option<acmeui_platform::Clipboard>,
    text_input_rect: [f32; 4],
    dark: bool,
    fonts: &mut acmeui_text::FontSystem,
    last_scale_factor: f32,
    ime_caret_window_rect: &mut Option<[f32; 4]>,
) -> bool {
    if !text_input.focused || !pressed {
        return false;
    }
    let shortcut = text.map(str::to_ascii_lowercase);
    let changed = if ctrl
        && let Some(t) = shortcut.as_deref()
        && matches!(t, "a" | "c" | "v" | "x" | "z" | "y")
    {
        let t = if t == "z" && shift { "y" } else { t };
        acmeui_textinput::handle_keyboard_shortcut(text_input, t, clipboard.as_ref())
    } else {
        acmeui_textinput::handle_key(text_input, key, pressed, clipboard.as_ref(), ctrl, shift)
    };
    if changed {
        *ime_caret_window_rect =
            refresh_ime_caret_rect(text_input, text_input_rect, dark, fonts, last_scale_factor);
    }
    changed
}

// ── IME ──────────────────────────────────────────────────────────────────────

/// Drop a preedit left behind when a composition ends without a final empty
/// preedit (IME disabled, window focus lost). Returns `true` if one was dropped.
///
/// `acmeui_textinput::handle_key` ignores editing keys while a preedit is
/// present, so a stale preedit would leave the field unresponsive.
pub fn drop_stale_preedit(
    text_input: &mut TextInputState,
    text_input_rect: [f32; 4],
    dark: bool,
    fonts: &mut acmeui_text::FontSystem,
    last_scale_factor: f32,
    ime_caret_window_rect: &mut Option<[f32; 4]>,
) -> bool {
    if text_input.preedit.is_empty() {
        return false;
    }
    text_input.cancel_preedit();
    *ime_caret_window_rect =
        refresh_ime_caret_rect(text_input, text_input_rect, dark, fonts, last_scale_factor);
    true
}

/// Handle `ImePreedit` — set preedit string and cursor, then refresh the caret.
///
/// Forward the grapheme range or hidden cursor unchanged to the field.
#[allow(clippy::too_many_arguments)]
pub fn handle_ime_preedit(
    text: &str,
    cursor: PreeditCursor,
    text_input: &mut TextInputState,
    text_input_rect: [f32; 4],
    dark: bool,
    fonts: &mut acmeui_text::FontSystem,
    last_scale_factor: f32,
    ime_caret_window_rect: &mut Option<[f32; 4]>,
) -> bool {
    text_input.set_preedit(text, cursor);
    *ime_caret_window_rect =
        refresh_ime_caret_rect(text_input, text_input_rect, dark, fonts, last_scale_factor);
    true
}

/// Handle `ImeCommit` — commit text and refresh caret.
#[allow(clippy::too_many_arguments)]
pub fn handle_ime_commit(
    text: &str,
    text_input: &mut TextInputState,
    ime_text: &mut String,
    text_input_rect: [f32; 4],
    dark: bool,
    fonts: &mut acmeui_text::FontSystem,
    last_scale_factor: f32,
    ime_caret_window_rect: &mut Option<[f32; 4]>,
) -> bool {
    acmeui_textinput::handle_text(text_input, text);
    *ime_text = text_input.text.clone();
    *ime_caret_window_rect =
        refresh_ime_caret_rect(text_input, text_input_rect, dark, fonts, last_scale_factor);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_edit_history_flows_through_gallery_key_dispatch() {
        let mut input = TextInputState::new();
        let mut fonts = acmeui_text::FontSystem::new();
        let mut caret = None;
        input.focused = true;
        acmeui_textinput::handle_text(&mut input, "hello world");
        let mut send = |input: &mut TextInputState, key, text, pressed, shift| {
            handle_general_key(
                input, &key, pressed, true, shift, text, &None, [0.0; 4], false, &mut fonts, 1.0,
                &mut caret,
            )
        };
        assert!(send(&mut input, PlatformKey::Other, Some("a"), true, false));
        assert!(send(&mut input, PlatformKey::Backspace, None, true, false));
        assert_eq!(input.text, "");
        assert!(send(&mut input, PlatformKey::Other, Some("z"), true, false));
        assert_eq!(input.text, "hello world");
        assert!(!send(
            &mut input,
            PlatformKey::Other,
            Some("z"),
            false,
            false
        ));
        assert_eq!(input.text, "hello world");
        assert!(send(&mut input, PlatformKey::Other, Some("Z"), true, true));
        assert_eq!(input.text, "");
        assert!(send(&mut input, PlatformKey::Other, Some("z"), true, false));
        assert!(send(&mut input, PlatformKey::Other, Some("y"), true, false));
        assert_eq!(input.text, "");
        input.readonly = true;
        assert!(!send(
            &mut input,
            PlatformKey::Other,
            Some("z"),
            true,
            false
        ));
        input.readonly = false;
        input.focused = false;
        assert!(!send(
            &mut input,
            PlatformKey::Other,
            Some("z"),
            true,
            false
        ));
        input.focused = true;
        assert!(send(&mut input, PlatformKey::Other, Some("z"), true, false));
        assert_eq!(input.text, "hello world");
    }

    #[test]
    fn stale_preedit_is_dropped_so_editing_keys_work_again() {
        let mut input = TextInputState::new();
        let mut fonts = acmeui_text::FontSystem::new();
        let mut caret = None;
        input.focused = true;
        let rect = [0.0, 0.0, 240.0, 40.0];
        assert!(acmeui_textinput::handle_text(&mut input, "ab"));
        assert!(handle_ime_preedit(
            "ㄓ",
            PreeditCursor::Hidden,
            &mut input,
            rect,
            false,
            &mut fonts,
            1.0,
            &mut caret,
        ));
        let backspace = |input: &mut TextInputState, fonts: &mut acmeui_text::FontSystem| {
            let mut caret = None;
            handle_general_key(
                input,
                &PlatformKey::Backspace,
                true,
                false,
                false,
                None,
                &None,
                rect,
                false,
                fonts,
                1.0,
                &mut caret,
            )
        };
        // While composing, the key guard leaves committed text alone.
        assert!(!backspace(&mut input, &mut fonts));
        assert_eq!(input.text, "ab");
        // The composition ends without a final empty preedit (IME disabled or
        // window focus lost): the host must drop it or the field stays locked.
        assert!(drop_stale_preedit(
            &mut input, rect, false, &mut fonts, 1.0, &mut caret
        ));
        assert!(input.preedit.is_empty());
        assert!(!drop_stale_preedit(
            &mut input, rect, false, &mut fonts, 1.0, &mut caret
        ));
        assert!(backspace(&mut input, &mut fonts));
        assert_eq!(input.text, "a");
    }

    #[test]
    fn gallery_forwards_the_platform_preedit_cursor() {
        let mut input = TextInputState::new();
        let mut fonts = acmeui_text::FontSystem::new();
        let mut caret = None;
        input.focused = true;
        let rect = [0.0, 0.0, 240.0, 40.0];
        assert!(handle_ime_preedit(
            "ㄓㄨˋ",
            PreeditCursor::Range { start: 1, end: 2 },
            &mut input,
            rect,
            false,
            &mut fonts,
            1.0,
            &mut caret,
        ));
        assert_eq!(input.preedit, "ㄓㄨˋ");
        assert_eq!(
            input.preedit_cursor,
            PreeditCursor::Range { start: 1, end: 2 },
            "the platform composition cursor must reach the text input state"
        );
        // A hidden composition cursor must stay hidden.
        assert!(handle_ime_preedit(
            "ㄓ",
            PreeditCursor::Hidden,
            &mut input,
            rect,
            false,
            &mut fonts,
            1.0,
            &mut caret,
        ));
        assert_eq!(input.preedit_cursor, PreeditCursor::Hidden);
    }
}
