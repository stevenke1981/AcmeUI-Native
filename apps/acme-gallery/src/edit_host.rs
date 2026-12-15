//! Private Gallery host for one editable `TextInput` and its action buttons
//! (the Mobile search, the Inputs text field and input group). It finds the
//! widgets by key; editing and grapheme boundaries remain owned by
//! acmeui-textinput (ADR 0007).
use super::*;
use acmeui_core::{Color, DrawCommand, QuadPrimitive, Rect, Scene};
use acmeui_platform::{Clipboard, PlatformKey};
use acmeui_textinput::{
    TextInputState, handle_key, handle_keyboard_shortcut, handle_text, render_text_input,
    scroll_caret_into_view,
};

/// What an action button next to the input does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EditAction {
    Submit,
    Clear,
}

/// The focused part of a host: the input, or the action button at an index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Focus {
    Input,
    Action(usize),
}

pub(super) struct EditHost {
    pub input: TextInputState,
    pub submitted: String,
    /// Layout coordinates before the Gallery scroll offset.
    pub rect: Option<[f32; 4]>,
    pub caret: Option<[f32; 4]>,
    /// The painted input's layout node, which is its exported accessibility
    /// node: `SetValue` from assistive technology finds the host by it.
    pub input_node: Option<NodeId>,
    focus: Option<Focus>,
    input_key: &'static str,
    placeholder: &'static str,
    /// Action buttons in Tab order, found by key.
    actions: Vec<(&'static str, EditAction)>,
    action_rects: Vec<Option<[f32; 4]>>,
    clip: [f32; 4],
    clipboard: Option<Clipboard>,
}

impl EditHost {
    pub fn new(
        input_key: &'static str,
        placeholder: &'static str,
        actions: Vec<(&'static str, EditAction)>,
    ) -> Self {
        let action_rects = vec![None; actions.len()];
        Self {
            input: TextInputState::new(),
            submitted: "—".into(),
            rect: None,
            caret: None,
            input_node: None,
            focus: None,
            input_key,
            placeholder,
            actions,
            action_rects,
            clip: [0.0; 4],
            clipboard: None,
        }
    }

    /// The Mobile search: Enter or Search submits, Clear empties the query.
    pub fn mobile_search() -> Self {
        Self::new(
            "gallery_search__input",
            "Search · 搜尋",
            vec![
                ("gallery_search__submit", EditAction::Submit),
                ("gallery_search__clear", EditAction::Clear),
            ],
        )
    }

    fn focus(&mut self, focus: Option<Focus>) {
        if self.focus != focus {
            self.input.cancel_preedit();
        }
        self.focus = focus;
        self.input.focused = focus == Some(Focus::Input);
        self.caret = None;
    }

    pub fn blur(&mut self) {
        self.focus(None);
    }

    /// Whether the input or one of its actions has keyboard focus.
    pub fn is_focused(&self) -> bool {
        self.focus.is_some()
    }

    /// Forget the painted geometry, as when the page goes away.
    pub fn leave(&mut self) {
        self.blur();
        self.rect = None;
        self.input_node = None;
        self.action_rects.iter_mut().for_each(|rect| *rect = None);
    }

    fn focus_rect(&self, focus: Focus) -> Option<[f32; 4]> {
        match focus {
            Focus::Input => self.rect,
            Focus::Action(index) => self.action_rects.get(index).copied().flatten(),
        }
    }

    /// Tab order inside the host: the input, then each painted action.
    fn stops(&self) -> Vec<Focus> {
        std::iter::once(Focus::Input)
            .chain((0..self.actions.len()).map(Focus::Action))
            .filter(|focus| self.focus_rect(*focus).is_some())
            .collect()
    }

    /// Move focus one Tab stop. From outside the host, Tab enters at the
    /// input and Shift+Tab at the last action. Returns `false` when focus
    /// leaves the host (it is then blurred).
    pub fn tab(&mut self, shift: bool) -> bool {
        let stops = self.stops();
        let next = match self
            .focus
            .and_then(|focus| stops.iter().position(|s| *s == focus))
        {
            None if shift => stops.last().copied(),
            None => stops.first().copied(),
            Some(0) if shift => None,
            Some(index) if shift => Some(stops[index - 1]),
            Some(index) => stops.get(index + 1).copied(),
        };
        self.focus(next);
        next.is_some()
    }

    pub fn reveal_scroll(&self, scroll: f32) -> f32 {
        let Some(r) = self.focus.and_then(|focus| self.focus_rect(focus)) else {
            return scroll;
        };
        if r[1] - scroll < self.clip[1] {
            r[1] - self.clip[1]
        } else if r[1] + r[3] - scroll > self.clip[1] + self.clip[3] {
            r[1] + r[3] - self.clip[1] - self.clip[3]
        } else {
            scroll
        }
    }

    fn act(&mut self, action: EditAction) -> bool {
        match action {
            EditAction::Submit => self.submit(),
            EditAction::Clear => self.clear(),
        }
    }

    /// Replace the whole text, as assistive technology's `SetValue` asks,
    /// through the edit engine so the change is undoable. Composition is
    /// cancelled first; an empty value clears the field.
    pub fn set_value(&mut self, value: &str) -> bool {
        if self.input.readonly || self.input.text == value {
            return false;
        }
        self.input.cancel_preedit();
        self.input.select_all();
        if value.is_empty() {
            let focused = self.input.focused;
            self.input.focused = true;
            handle_key(
                &mut self.input,
                &PlatformKey::Backspace,
                true,
                None,
                false,
                false,
            );
            self.input.focused = focused;
        } else {
            handle_text(&mut self.input, value);
        }
        self.input.scroll_offset = 0.0;
        self.caret = None;
        true
    }

    pub fn submit(&mut self) -> bool {
        if !self.input.preedit.is_empty() {
            return false;
        }
        self.submitted.clone_from(&self.input.text);
        true
    }

    pub fn clear(&mut self) -> bool {
        // Use the edit engine so clearing is undoable and cancels composition.
        self.input.cancel_preedit();
        self.input.select_all();
        let focused = self.input.focused;
        self.input.focused = true;
        handle_key(
            &mut self.input,
            &PlatformKey::Backspace,
            true,
            None,
            false,
            false,
        );
        self.input.focused = focused;
        self.input.scroll_offset = 0.0;
        self.caret = None;
        true
    }

    /// Return Some only when this host consumes the event.
    pub fn event(&mut self, event: &PlatformEvent, scroll: f32) -> Option<bool> {
        match event {
            PlatformEvent::PointerButton {
                pressed: true,
                x,
                y,
                ..
            } => {
                let target = std::iter::once(Focus::Input)
                    .chain((0..self.actions.len()).map(Focus::Action))
                    .find(|focus| {
                        self.focus_rect(*focus).is_some_and(|r| {
                            contains([r[0], r[1] - scroll, r[2], r[3]], *x, *y)
                                && contains(self.clip, *x, *y)
                        })
                    });
                self.focus(target);
                // Gallery still owns pointer press/release activation.
                None
            }
            PlatformEvent::Key {
                key,
                pressed,
                ctrl,
                shift,
                alt,
                meta,
                text,
                ..
            } if self.focus.is_some() => {
                if !pressed {
                    return Some(false);
                }
                if *key == PlatformKey::Enter || (*key == PlatformKey::Space && !self.input.focused)
                {
                    return Some(match self.focus {
                        Some(Focus::Input) => self.submit(),
                        Some(Focus::Action(index)) => self.act(self.actions[index].1),
                        None => false,
                    });
                }
                if !self.input.focused {
                    return Some(false);
                }
                // During composition the IME owns editing/navigation keys.
                if !self.input.preedit.is_empty() && *key != PlatformKey::Escape {
                    return Some(false);
                }
                let shortcut = *ctrl || *meta;
                if shortcut {
                    if let Some(text) = text.as_deref() {
                        let command = if *shift && text.eq_ignore_ascii_case("z") {
                            "y".into()
                        } else {
                            text.to_lowercase()
                        };
                        if self.clipboard.is_none() && matches!(command.as_str(), "c" | "v" | "x") {
                            self.clipboard = Clipboard::new().ok();
                        }
                        if handle_keyboard_shortcut(
                            &mut self.input,
                            &command,
                            self.clipboard.as_ref(),
                        ) {
                            self.caret = None;
                            return Some(true);
                        }
                    }
                }
                let changed = handle_key(&mut self.input, key, true, None, shortcut, *shift);
                if !self.input.focused {
                    self.focus = None;
                }
                self.caret = None;
                if changed {
                    return Some(true);
                }
                if !shortcut && !alt && self.input.preedit.is_empty() {
                    if let Some(text) = text.as_deref().filter(|s| !s.chars().any(char::is_control))
                    {
                        return Some(handle_text(&mut self.input, text));
                    }
                }
                Some(false)
            }
            PlatformEvent::ImePreedit { text, cursor, .. } if self.input.focused => {
                self.input.set_preedit(text, *cursor);
                self.caret = None;
                Some(true)
            }
            PlatformEvent::ImeCommit { text, .. } if self.input.focused => {
                self.caret = None;
                Some(handle_text(&mut self.input, text))
            }
            PlatformEvent::ImeDisabled(_) => {
                self.input.cancel_preedit();
                self.caret = None;
                Some(true)
            }
            PlatformEvent::FocusChanged { gained: false, .. } => {
                self.blur();
                Some(true)
            }
            _ => None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &mut self,
        scene: &mut Scene,
        widget: &WidgetNode<GalleryMessage>,
        layout: &LayoutNode,
        snapshot: &acmeui_layout::LayoutSnapshot,
        theme: &Theme,
        scale: f32,
        scroll: f32,
        fonts: &mut FontSystem,
        atlas: &mut GlyphAtlas,
    ) {
        self.rect = find_rect(widget, layout, snapshot, self.input_key);
        self.input_node = find_node(widget, layout, self.input_key);
        for (rect, (key, _)) in self.action_rects.iter_mut().zip(&self.actions) {
            *rect = find_rect(widget, layout, snapshot, key);
        }
        let Some(rect) = self.rect else {
            self.blur();
            return;
        };
        let Some(clip) = find_rect(widget, layout, snapshot, "content_scroll") else {
            return;
        };
        self.clip = clip;
        let rect = [rect[0], rect[1] - scroll, rect[2], rect[3]];
        let style = TextStyle {
            font_size: theme.typography.body,
            line_height: theme.typography.body * theme.typography.line_height,
            ..TextStyle::default()
        };
        scroll_caret_into_view(
            &mut self.input,
            fonts,
            &style,
            scale,
            (rect[2] - 2.0 * theme.spacing.px2).max(0.0),
        );
        self.input.placeholder = self.placeholder.into();
        scene.push(DrawCommand::PushClip(Rect::new(
            clip[0], clip[1], clip[2], clip[3],
        )));
        render_text_input(
            scene,
            &mut self.input,
            fonts,
            atlas,
            rect,
            theme,
            scale,
            self.focus == Some(Focus::Input),
            Some(clip),
        );
        if let Some(action) = match self.focus {
            Some(focus @ Focus::Action(_)) => self.focus_rect(focus),
            _ => None,
        } {
            let c = theme.colors.ring;
            scene.push(DrawCommand::Quad(QuadPrimitive {
                rect: Rect::new(action[0], action[1] - scroll, action[2], action[3]),
                color: Color::TRANSPARENT,
                radius: theme.radii.md,
                border_width: 2.0,
                border_color: Color::rgba(c.red, c.green, c.blue, c.alpha),
            }));
        }
        scene.push(DrawCommand::PopClip);
        self.caret = if self.input.focused && intersects(rect, clip) {
            let [x, y, w, h] = self.input.ime_caret_area(fonts, &style, scale);
            let padding = theme.spacing.px2;
            Some([
                rect[0] + padding + x.clamp(0.0, (rect[2] - 2.0 * padding).max(0.0)),
                (rect[1] + padding + y).clamp(clip[1], (clip[1] + clip[3] - h).max(clip[1])),
                w,
                h,
            ])
        } else {
            None
        };
    }
}

fn contains(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]
}

fn intersects(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

fn find_node(
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
    key: &str,
) -> Option<NodeId> {
    if widget.key().is_some_and(|k| k.as_str() == key) {
        return Some(layout.id);
    }
    widget
        .children()
        .iter()
        .zip(&layout.children)
        .find_map(|(w, l)| find_node(w, l, key))
}

fn find_rect(
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
    snapshot: &acmeui_layout::LayoutSnapshot,
    key: &str,
) -> Option<[f32; 4]> {
    if widget.key().is_some_and(|k| k.as_str() == key) {
        return snapshot
            .get(layout.id)
            .map(|r| [r.x, r.y, r.width, r.height]);
    }
    widget
        .children()
        .iter()
        .zip(&layout.children)
        .find_map(|(w, l)| find_rect(w, l, snapshot, key))
}
