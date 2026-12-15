//! ROADMAP 065 / T2: while an IME composition (preedit) is active, the keys the
//! IME owns must not edit the committed text underneath it, and the shortcut
//! handler must report only changes that actually happened.
//!
//! Uses only the public API of `acmeui-textinput`. Cursor positions are moved
//! with the grapheme-based cursor methods and compared as `cursor()` /
//! `selection()` snapshots; no byte offsets are written here.
//!
//! Limits:
//! - Only the `None` clipboard paths are exercised. A real `Clipboard` would
//!   touch the user's system clipboard and race other tests, so copy/cut/paste
//!   with a live clipboard (success, `set_text`/`get_text` failure, paste of an
//!   empty clipboard string) are NOT covered here.
//! - This is library behaviour only. Real 注音 composition under a Windows IME
//!   is NOT covered; manual IME validation remains NOT_RUN.

use acmeui_core::PreeditCursor;
use acmeui_platform::PlatformKey;
use acmeui_textinput::{TextInputState, handle_key, handle_keyboard_shortcut, handle_text};

/// Bopomofo preedit for the first syllable of 注.
const PREEDIT: &str = "ㄓ";

/// Press `key` with no modifiers.
fn press(s: &mut TextInputState, key: PlatformKey) -> bool {
    handle_key(s, &key, true, None, false, false)
}

/// Press `key` with Shift held.
fn press_shift(s: &mut TextInputState, key: PlatformKey) -> bool {
    handle_key(s, &key, true, None, false, true)
}

/// Release `key` with no modifiers.
fn release(s: &mut TextInputState, key: PlatformKey) -> bool {
    handle_key(s, &key, false, None, false, false)
}

/// Every `(key, ctrl, shift)` combination `handle_key` must ignore while a
/// preedit is active.
fn guarded_keys() -> Vec<(PlatformKey, bool, bool)> {
    let mut keys = Vec::new();
    for key in [
        PlatformKey::ArrowLeft,
        PlatformKey::ArrowRight,
        PlatformKey::ArrowUp,
        PlatformKey::ArrowDown,
        PlatformKey::Home,
        PlatformKey::End,
        PlatformKey::PageUp,
        PlatformKey::PageDown,
        PlatformKey::Backspace,
        PlatformKey::Delete,
        PlatformKey::Insert,
        PlatformKey::Enter,
        PlatformKey::Tab,
        PlatformKey::Space,
        PlatformKey::Function(5),
        PlatformKey::Other,
    ] {
        for (ctrl, shift) in [(false, false), (true, false), (false, true), (true, true)] {
            keys.push((key, ctrl, shift));
        }
    }
    keys
}

/// Focused field holding committed "ab" with the caret between `a` and `b`,
/// one undo entry, and an active preedit set through the public API.
fn composing_mid() -> TextInputState {
    let mut s = TextInputState::new();
    s.focused = true;
    assert!(handle_text(&mut s, "ab"));
    s.cursor_prev();
    s.set_preedit(PREEDIT, PreeditCursor::Hidden);
    s
}

/// Same as [`composing_mid`] but with all committed text selected, so
/// Backspace/Delete/Cut would remove the selection.
fn composing_selected() -> TextInputState {
    let mut s = TextInputState::new();
    s.focused = true;
    assert!(handle_text(&mut s, "ab"));
    s.select_all();
    s.set_preedit(PREEDIT, PreeditCursor::Hidden);
    s
}

/// Assert that `after` equals `before` in every observable field, including
/// the undo history (probed by undoing a clone of each).
fn assert_untouched(before: &TextInputState, after: &TextInputState, what: &str) {
    assert_eq!(after.text, before.text, "{what}: committed text changed");
    assert_eq!(after.cursor(), before.cursor(), "{what}: cursor moved");
    assert_eq!(
        after.selection(),
        before.selection(),
        "{what}: selection changed"
    );
    assert_eq!(after.preedit, before.preedit, "{what}: preedit changed");
    assert_eq!(
        after.preedit_cursor, before.preedit_cursor,
        "{what}: preedit cursor changed"
    );
    assert_eq!(after.focused, before.focused, "{what}: focus changed");
    assert_eq!(
        after.scroll_offset, before.scroll_offset,
        "{what}: scroll changed"
    );
    let (mut a, mut b) = (after.clone(), before.clone());
    assert_eq!(a.undo(), b.undo(), "{what}: undo availability changed");
    assert_eq!(a.text, b.text, "{what}: undo history changed");
    assert_eq!(a.cursor(), b.cursor(), "{what}: undo history changed");
    let (mut a, mut b) = (after.clone(), before.clone());
    assert_eq!(a.redo(), b.redo(), "{what}: redo history changed");
}

#[test]
fn editing_keys_do_not_touch_committed_text_during_preedit() {
    for fixture in [composing_mid as fn() -> TextInputState, composing_selected] {
        for (key, ctrl, shift) in guarded_keys() {
            let mut s = fixture();
            let before = s.clone();
            let what = format!(
                "{key:?} ctrl={ctrl} shift={shift} selection={:?}",
                before.selection()
            );
            let changed = handle_key(&mut s, &key, true, None, ctrl, shift);
            assert_eq!(s.preedit, PREEDIT, "{what}: preedit must survive");
            assert_untouched(&before, &s, &what);
            assert!(!changed, "{what}: must report no change while composing");
        }
    }
}

#[test]
fn escape_still_cancels_preedit() {
    let mut s = composing_mid();
    let before = s.clone();
    assert!(press(&mut s, PlatformKey::Escape));
    assert!(s.preedit.is_empty(), "Escape must cancel the composition");
    assert_eq!(s.preedit_cursor, PreeditCursor::Hidden);
    assert!(s.focused, "the first Escape keeps focus");
    assert_eq!(s.text, before.text, "cancelling must not commit");
    assert_eq!(s.cursor(), before.cursor());
    // A second Escape (no composition left) blurs as before.
    assert!(press(&mut s, PlatformKey::Escape));
    assert!(!s.focused);
}

#[test]
fn key_release_during_preedit_is_ignored() {
    let mut s = composing_mid();
    let before = s.clone();
    assert!(!release(&mut s, PlatformKey::Escape));
    assert!(!release(&mut s, PlatformKey::Backspace));
    assert_untouched(&before, &s, "key release");
}

#[test]
fn editing_keys_work_again_after_commit_or_cancel() {
    // After commit: Backspace removes the committed composition.
    let mut s = composing_mid();
    s.commit_preedit();
    assert!(s.preedit.is_empty());
    assert_eq!(s.text, "aㄓb");
    assert!(press(&mut s, PlatformKey::Backspace));
    assert_eq!(s.text, "ab");
    assert!(press(&mut s, PlatformKey::Delete));
    assert_eq!(s.text, "a");

    // After cancel_preedit: Backspace edits the committed text again.
    let mut s = composing_mid();
    s.cancel_preedit();
    assert!(press(&mut s, PlatformKey::Backspace));
    assert_eq!(s.text, "b");

    // After Escape: arrows and Home/End move the caret again.
    let mut s = composing_mid();
    assert!(press(&mut s, PlatformKey::Escape));
    let mid = s.cursor();
    assert!(press(&mut s, PlatformKey::End));
    assert_ne!(s.cursor(), mid, "End must move the caret after cancel");
    assert!(press(&mut s, PlatformKey::ArrowLeft));
    assert_eq!(s.cursor(), mid);
    assert!(press_shift(&mut s, PlatformKey::Home));
    assert!(s.has_selection(), "Shift+Home must select after cancel");

    // After an ImeCommit delivered as handle_text the preedit is gone too.
    let mut s = composing_mid();
    assert!(handle_text(&mut s, "注"));
    assert!(s.preedit.is_empty());
    assert!(press(&mut s, PlatformKey::Backspace));
    assert_eq!(s.text, "ab");
}

#[test]
fn shortcuts_do_not_touch_committed_text_during_preedit() {
    for fixture in [composing_mid as fn() -> TextInputState, composing_selected] {
        for command in ["a", "c", "v", "x", "z", "y"] {
            let mut s = fixture();
            let before = s.clone();
            let what = format!("Ctrl+{command} selection={:?}", before.selection());
            let changed = handle_keyboard_shortcut(&mut s, command, None);
            assert_eq!(s.preedit, PREEDIT, "{what}: preedit must survive");
            assert_untouched(&before, &s, &what);
            assert!(!changed, "{what}: must report no change while composing");
        }
    }
    // Redo with an entry available must also wait for the composition.
    let mut s = TextInputState::new();
    s.focused = true;
    assert!(handle_text(&mut s, "ab"));
    assert!(s.undo());
    s.set_preedit(PREEDIT, PreeditCursor::Hidden);
    let before = s.clone();
    assert!(!handle_keyboard_shortcut(&mut s, "y", None));
    assert_untouched(&before, &s, "Ctrl+Y with redo entry");
}

#[test]
fn shortcuts_work_again_after_cancel() {
    let mut s = composing_selected();
    s.cancel_preedit();
    assert!(!handle_keyboard_shortcut(&mut s, "x", None));
    assert!(handle_keyboard_shortcut(&mut s, "z", None));
    assert!(s.text.is_empty());
    assert!(handle_keyboard_shortcut(&mut s, "y", None));
    assert_eq!(s.text, "ab");
}

#[test]
fn copy_without_selection_reports_no_change() {
    let mut s = TextInputState::new();
    s.focused = true;
    assert!(handle_text(&mut s, "ab"));
    let before = s.clone();
    assert!(!handle_keyboard_shortcut(&mut s, "c", None));
    assert_untouched(&before, &s, "Ctrl+C without selection");
}

#[test]
fn copy_without_clipboard_reports_no_change() {
    let mut s = TextInputState::new();
    s.focused = true;
    assert!(handle_text(&mut s, "ab"));
    s.select_all();
    let before = s.clone();
    assert!(!handle_keyboard_shortcut(&mut s, "c", None));
    assert_untouched(&before, &s, "Ctrl+C without clipboard");
}

#[test]
fn cut_without_selection_reports_no_change() {
    let mut s = TextInputState::new();
    s.focused = true;
    assert!(handle_text(&mut s, "ab"));
    let before = s.clone();
    assert!(!handle_keyboard_shortcut(&mut s, "x", None));
    assert_untouched(&before, &s, "Ctrl+X without selection");
}

#[test]
fn paste_into_readonly_reports_no_change() {
    let mut s = TextInputState::new();
    s.focused = true;
    assert!(handle_text(&mut s, "ab"));
    s.readonly = true;
    let before = s.clone();
    assert!(!handle_keyboard_shortcut(&mut s, "v", None));
    assert_untouched(&before, &s, "Ctrl+V into readonly");
}

#[test]
fn readonly_field_with_a_preedit_stays_navigable() {
    let mut s = TextInputState::new();
    s.focused = true;
    assert!(handle_text(&mut s, "ab"));
    s.readonly = true;
    s.set_preedit(PREEDIT, PreeditCursor::Hidden);
    let cursor = s.cursor();
    // A read-only field can never commit the preedit, so the guard must not
    // lock navigation and selection until Escape.
    assert!(press(&mut s, PlatformKey::ArrowLeft));
    assert_ne!(s.cursor(), cursor);
    assert!(handle_keyboard_shortcut(&mut s, "a", None));
    assert_eq!(s.text, "ab");
}

#[test]
fn paste_without_clipboard_reports_no_change() {
    let mut s = TextInputState::new();
    s.focused = true;
    assert!(handle_text(&mut s, "ab"));
    let before = s.clone();
    assert!(!handle_keyboard_shortcut(&mut s, "v", None));
    assert_untouched(&before, &s, "Ctrl+V without clipboard");
}

#[test]
fn select_all_reports_only_a_real_selection_change() {
    let mut s = TextInputState::new();
    s.focused = true;
    // Empty field: nothing to select.
    assert!(!handle_keyboard_shortcut(&mut s, "a", None));
    assert!(!s.has_selection());
    assert!(handle_text(&mut s, "ab"));
    assert!(handle_keyboard_shortcut(&mut s, "a", None));
    assert!(s.has_selection());
    // Already fully selected: a second Ctrl+A changes nothing.
    let before = s.clone();
    assert!(!handle_keyboard_shortcut(&mut s, "a", None));
    assert_untouched(&before, &s, "second Ctrl+A");
}
