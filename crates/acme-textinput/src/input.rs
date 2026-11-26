//! Keyboard, shortcut and text-commit handling.

use super::*;

/// Process a keyboard event into TextInputState changes.
///
/// # Keyboard map
///
/// | Key                     | Action                        |
/// |-------------------------|-------------------------------|
/// | `ArrowLeft`             | `cursor_prev()`               |
/// | `ArrowRight`            | `cursor_next()`               |
/// | `Shift`+`ArrowLeft`     | Extend selection left         |
/// | `Shift`+`ArrowRight`    | Extend selection right        |
/// | `Shift`+`Home`          | Extend selection to start     |
/// | `Shift`+`End`           | Extend selection to end       |
/// | `Ctrl`+`ArrowLeft`      | Jump to previous word boundary |
/// | `Ctrl`+`ArrowRight`     | Jump to next word boundary    |
/// | `Backspace`             | `delete_before_cursor()`      |
/// | `Delete`                | `delete_after_cursor()`       |
/// | `Ctrl`+`Backspace`      | Delete previous word          |
/// | `Ctrl`+`Delete`         | Delete next word              |
/// | `Home`                  | `cursor_home()`               |
/// | `End`                   | `cursor_end()`                |
/// | `Escape`                | Cancel preedit, else blur     |
/// | `Tab`                   | (handled by focus manager — no-op here) |
/// | `Enter`                 | (submitted — no-op here)      |
///
/// Clipboard and history shortcuts (Ctrl+A/C/V/X/Z/Y) are not handled here;
/// route them through [`handle_keyboard_shortcut`].
///
/// # During IME composition
///
/// While `state.preedit` is non-empty the IME owns the keyboard. Every key
/// except `Escape` returns `false` and leaves the committed text, cursor,
/// selection, undo/redo history, focus and scroll offset untouched, with any
/// combination of `ctrl` and `shift`:
///
/// | Key while composing                                   | Result |
/// |-------------------------------------------------------|--------|
/// | `ArrowLeft`, `ArrowRight`, `ArrowUp`, `ArrowDown`     | ignored (`false`) |
/// | `Home`, `End`, `PageUp`, `PageDown`                   | ignored (`false`) |
/// | `Backspace`, `Delete`, `Insert`                       | ignored (`false`) |
/// | `Enter`, `Tab`, `Space`, `Function(_)`, `Other`       | ignored (`false`) |
/// | `Escape`                                              | cancels the preedit, keeps focus (`true`) |
///
/// The composition ends through [`TextInputState::commit_preedit`],
/// [`TextInputState::cancel_preedit`] or [`handle_text`] (IME commit); after
/// that the keys above edit and navigate again. This matches the
/// "the IME owns editing/navigation keys" guard in the `acme-gallery` search
/// host, so hosts no longer need their own guard for this function.
///
/// Hosts must still clear the preedit (`cancel_preedit`) when the platform
/// disables the IME or the field or window loses focus: a composition can end
/// without a final empty preedit, and a stale one would keep these keys
/// ignored. A read-only field is never guarded, because it cannot commit a
/// preedit and must stay navigable.
///
/// Returns `true` if the state was modified.
pub fn handle_key(
    state: &mut TextInputState,
    key: &PlatformKey,
    pressed: bool,
    _clipboard: Option<&Clipboard>,
    ctrl: bool,
    shift: bool,
) -> bool {
    if !pressed {
        return false;
    }
    // During composition the IME owns editing/navigation keys; only Escape
    // (cancel the composition) is ours. Editing underneath the preedit would
    // change the committed text the IME is composing against.
    // A read-only field can never commit a preedit, so it is not guarded:
    // navigation must keep working there.
    if !state.preedit.is_empty() && !state.readonly && *key != PlatformKey::Escape {
        return false;
    }
    match key {
        PlatformKey::Tab => {
            // Handled by the focus manager — no state change here.
            false
        }
        PlatformKey::Enter => {
            // Typically signals submission — no state change here.
            false
        }
        PlatformKey::Escape => {
            if state.focused && !state.preedit.is_empty() {
                // First Escape cancels the IME composition and keeps focus.
                state.cancel_preedit();
                true
            } else if state.focused {
                state.focused = false;
                true
            } else {
                false
            }
        }
        PlatformKey::ArrowLeft => {
            if !state.focused {
                return false;
            }
            if ctrl {
                state.jump_word_left();
                true
            } else if shift {
                state.extend_selection_left();
                true
            } else {
                state.cursor_prev();
                true
            }
        }
        PlatformKey::ArrowRight => {
            if !state.focused {
                return false;
            }
            if ctrl {
                state.jump_word_right();
                true
            } else if shift {
                state.extend_selection_right();
                true
            } else {
                state.cursor_next();
                true
            }
        }
        PlatformKey::Backspace => {
            if !state.focused {
                return false;
            }
            if ctrl {
                state.delete_prev_word()
            } else {
                state.delete_before_cursor()
            }
        }
        PlatformKey::Delete => {
            if !state.focused {
                return false;
            }
            if ctrl {
                state.delete_next_word()
            } else {
                state.delete_after_cursor()
            }
        }
        PlatformKey::Home => {
            if !state.focused {
                return false;
            }
            if shift {
                state.extend_selection_to_start();
            } else {
                state.cursor_home();
            }
            true
        }
        PlatformKey::End => {
            if !state.focused {
                return false;
            }
            if shift {
                state.extend_selection_to_end();
            } else {
                state.cursor_end();
            }
            true
        }
        PlatformKey::Space
        | PlatformKey::ArrowUp
        | PlatformKey::ArrowDown
        | PlatformKey::PageUp
        | PlatformKey::PageDown
        | PlatformKey::Insert
        | PlatformKey::Function(_)
        | PlatformKey::Other => {
            if !state.focused {
                return false;
            }
            if ctrl {
                // Cannot distinguish Ctrl+A/C/V/X without key_text;
                // the caller should route those through clipboard API before
                // calling handle_key.  For now this arm returns false so
                // ctrl+letter events don't accidentally match Space/Other.
                false
            } else {
                false
            }
        }
    }
}

/// Handle clipboard and edit-history shortcuts for a text input.
///
/// Call this from the application event loop when `PlatformEvent::Key` has
/// `ctrl: true` and `text` is `Some("a")`, `Some("c")`, `Some("v")`, or
/// `Some("x")`, `Some("z")` (undo), or `Some("y")` (redo).
/// Callers should invoke this only on key press, and map Ctrl+Shift+Z to `"y"`.
///
/// | Shortcut | Action                          | Returns `true` only when             |
/// |----------|---------------------------------|--------------------------------------|
/// | `"a"`    | `select_all()`                  | the selection changed                |
/// | `"c"`    | Copy selection to clipboard     | a selection was written to a clipboard |
/// | `"x"`    | Cut selection (to clipboard if any) | the selection was removed        |
/// | `"v"`    | Paste clipboard text            | text was inserted                    |
/// | `"z"`    | `undo()`                        | a transaction was reverted           |
/// | `"y"`    | `redo()`                        | a transaction was re-applied         |
///
/// Unfocused states, unknown `key_text`, and every shortcut while an IME
/// composition is active (`state.preedit` non-empty) return `false` and change
/// nothing, matching [`handle_key`]: the IME owns the keyboard until the
/// composition is committed or cancelled.
///
/// Returns `true` if the state or clipboard was modified.
pub fn handle_keyboard_shortcut(
    state: &mut TextInputState,
    key_text: &str,
    clipboard: Option<&Clipboard>,
) -> bool {
    if !state.focused || (!state.preedit.is_empty() && !state.readonly) {
        return false;
    }
    match key_text {
        "z" => state.undo(),
        "y" => state.redo(),
        "a" => {
            let before = state.selection;
            state.select_all();
            state.selection != before
        }
        "c" => {
            if let Some((start, end)) = state.selection
                && start < state.text.len()
                && end <= state.text.len()
                && start < end
                && let Some(clip) = clipboard
            {
                clip.set_text(&state.text[start..end]).is_ok()
            } else {
                false
            }
        }
        "x" => {
            if state.readonly {
                return false;
            }
            if let Some((start, end)) = state.selection
                && start < state.text.len()
                && end <= state.text.len()
                && start < end
            {
                let old_text = state.text.clone();
                let old_cursor = state.cursor;
                let old_selection = state.selection;

                let cut = state.text[start..end].to_string();
                if let Some(clip) = clipboard {
                    let _ = clip.set_text(&cut);
                }
                state.text.drain(start..end);
                state.cursor = start;
                state.selection = None;

                state.push_undo_with_state(old_text, old_cursor, old_selection);
                true
            } else {
                false
            }
        }
        "v" => {
            if state.readonly {
                return false;
            }
            if let Some(clip) = clipboard
                && let Ok(text) = clip.get_text()
            {
                handle_text(state, &text)
            } else {
                false
            }
        }
        _ => false,
    }
}

/// Handle text input (characters and IME committed text).
///
/// Inserts `text` at the cursor position, replacing any active selection.
/// Returns `true` if the state was modified.
pub fn handle_text(state: &mut TextInputState, text: &str) -> bool {
    if text.is_empty() || state.readonly {
        return false;
    }
    debug_assert!(
        state.cursor <= state.text.len(),
        "cursor {} exceeds text length {}",
        state.cursor,
        state.text.len()
    );
    let old_text = state.text.clone();
    let old_cursor = state.cursor;
    let old_selection = state.selection;

    state.replace_selection();
    if state.cursor > state.text.len() {
        state.cursor = state.text.len();
    }
    state.text.insert_str(state.cursor, text);
    state.cursor += text.len();
    state.selection = None;
    // Committed text ends any IME composition; never leave a stale preedit drawn.
    state.cancel_preedit();

    state.push_undo_with_state(old_text, old_cursor, old_selection);
    true
}
