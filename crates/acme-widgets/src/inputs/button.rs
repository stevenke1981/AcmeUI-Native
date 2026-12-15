use crate::{IconName, WidgetNode, icon_size_for};
use acmeui_core::WidgetKey;
use acmeui_style::prelude::*;
use acmeui_style::{Style, TextAlign};
use acmeui_theme::{Theme, ThemeColor};

/// Horizontal label inset (logical px) used by [`Button::label_x`] for
/// `TextAlign::Left` / `TextAlign::Right` when `style.padding` is unset.
pub(crate) const DEFAULT_LABEL_PAD: f32 = 12.0;

/// Space (logical px) between a button icon and its label.
pub const BUTTON_ICON_GAP: f32 = 6.0;

/// Where a button's icons and label go inside its rect (ROADMAP 131), from
/// [`Button::content_layout`]. Icon rects are `[x, y, width, height]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonContent {
    /// The x position of the label's first glyph.
    pub label_x: f32,
    /// The leading icon's square, when the button has one.
    pub leading: Option<[f32; 4]>,
    /// The trailing icon's square, when the button has one.
    pub trailing: Option<[f32; 4]>,
}

/// Button style variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    /// Minimal chrome with a transparent rest fill and no default border.
    Subtle,
    Danger,
}

/// Button size matching AcmeUIKit design tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonSize {
    XS,    // 24px
    Small, // 30px
    #[default]
    Medium, // 36px
    Large, // 42px
}

impl ButtonSize {
    pub fn px(&self) -> f32 {
        match self {
            Self::XS => 24.0,
            Self::Small => 30.0,
            Self::Medium => 36.0,
            Self::Large => 42.0,
        }
    }
}

/// Interactive state for button hit-testing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonState {
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
}

/// Resolved button colors computed from theme and state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedButtonStyle {
    pub background: ThemeColor,
    pub foreground: ThemeColor,
    pub border: ThemeColor,
    pub focus: ThemeColor,
}

/// A button widget.
#[derive(Clone, Debug, PartialEq)]
pub struct Button<M> {
    pub key: WidgetKey,
    pub label: String,
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub disabled: bool,
    pub loading: bool,
    pub full_width: bool,
    /// A vector icon drawn before the label (ROADMAP 131).
    pub leading_icon: Option<IconName>,
    /// A vector icon drawn after the label (ROADMAP 131).
    pub trailing_icon: Option<IconName>,
    message: Option<M>,
    accessibility_toggled: Option<bool>,
    navigation_item: Option<(String, bool)>,
    selected: Option<bool>,
    accessible_name: Option<String>,
    /// Accumulated GPUI‑inspired style (background, border, rounding, etc.).
    pub style: Style,
}

/// Create a button builder.
pub fn button<M>(key: impl Into<WidgetKey>, label: impl Into<String>) -> Button<M> {
    Button {
        key: key.into(),
        label: label.into(),
        variant: ButtonVariant::Secondary,
        size: ButtonSize::Medium,
        disabled: false,
        loading: false,
        full_width: false,
        leading_icon: None,
        trailing_icon: None,
        message: None,
        accessibility_toggled: None,
        navigation_item: None,
        selected: None,
        accessible_name: None,
        style: Style::new(),
    }
}

impl<M> Button<M> {
    pub fn primary(mut self) -> Self {
        self.variant = ButtonVariant::Primary;
        self
    }
    pub fn variant(mut self, value: ButtonVariant) -> Self {
        self.variant = value;
        self
    }
    pub fn size(mut self, value: ButtonSize) -> Self {
        self.size = value;
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
    pub fn loading(mut self, value: bool) -> Self {
        self.loading = value;
        self
    }
    pub fn full_width(mut self, value: bool) -> Self {
        self.full_width = value;
        self
    }
    /// Draw `icon` before the label. A button with an empty label shows only
    /// the icon, and assistive technology names it after the icon unless
    /// [`Button::with_accessible_name`] names it.
    pub fn leading_icon(mut self, icon: IconName) -> Self {
        self.leading_icon = Some(icon);
        self
    }
    /// Draw `icon` after the label.
    pub fn trailing_icon(mut self, icon: IconName) -> Self {
        self.trailing_icon = Some(icon);
        self
    }
    /// The horizontal room the icons take beside the label, for a label of
    /// `font_size`: `(leading, trailing)`.
    pub fn icon_extents(&self, font_size: f32) -> (f32, f32) {
        let icon = icon_size_for(font_size);
        let gap = if self.label.is_empty() {
            0.0
        } else {
            BUTTON_ICON_GAP
        };
        let extent = |slot: Option<IconName>| slot.map_or(0.0, |_| icon + gap);
        (extent(self.leading_icon), extent(self.trailing_icon))
    }
    /// Place the icons and the label in a rect: the icons and the label form
    /// one group aligned like the label alone ([`Button::label_x`]), and the
    /// icons are centred vertically.
    pub fn content_layout(&self, rect: [f32; 4], text_width: f32, font_size: f32) -> ButtonContent {
        let [x, y, width, height] = rect;
        let icon = icon_size_for(font_size);
        let (lead, trail) = self.icon_extents(font_size);
        let start = self.label_x(x, width, lead + text_width + trail);
        let top = y + (height - icon) * 0.5;
        let label_x = start + lead;
        ButtonContent {
            label_x,
            leading: self.leading_icon.map(|_| [start, top, icon, icon]),
            trailing: self
                .trailing_icon
                .map(|_| [label_x + text_width + trail - icon, top, icon, icon]),
        }
    }
    /// Expose the current state of a toggle button to assistive technology.
    /// This does not change the button's appearance or activation behavior.
    pub fn with_accessibility_toggled(mut self, toggled: bool) -> Self {
        self.accessibility_toggled = Some(toggled);
        self
    }

    /// Current toggle state, or `None` for an ordinary button.
    pub fn accessibility_toggled(&self) -> Option<bool> {
        self.accessibility_toggled
    }

    /// Name the button for assistive technology without changing what it
    /// paints. Icon-only buttons such as "✕" need one: a screen reader would
    /// otherwise read the glyph.
    pub fn with_accessible_name(mut self, name: impl Into<String>) -> Self {
        self.accessible_name = Some(name.into());
        self
    }

    /// The name set with [`Button::with_accessible_name`], if any.
    pub fn accessible_name(&self) -> Option<&str> {
        self.accessible_name.as_deref()
    }

    /// Describe a navigation button independently of its painted decoration.
    /// Its current state does not change its button role or visual style.
    pub fn with_navigation_item(mut self, label: impl Into<String>, current: bool) -> Self {
        self.navigation_item = Some((label.into(), current));
        self
    }

    /// Undecorated navigation label, when this button represents a destination.
    pub fn navigation_label(&self) -> Option<&str> {
        self.navigation_item
            .as_ref()
            .map(|(label, _)| label.as_str())
    }

    /// Set the visual selection state of a navigation or page choice.
    /// The accessibility bridge exposes a tab with this selected state. An
    /// explicit `with_accessibility_toggled()` keeps the toggle-button role.
    pub fn selected(mut self, value: bool) -> Self {
        self.selected = Some(value);
        self
    }

    /// Explicit selection state for accessibility. An ordinary button has no selection state.
    pub fn accessibility_selected(&self) -> Option<bool> {
        self.navigation_item
            .as_ref()
            .map(|(_, current)| *current)
            .or(self.selected)
    }

    /// Whether the button uses the theme's selected colors.
    pub fn is_selected(&self) -> bool {
        self.selected.unwrap_or(false)
    }

    /// Resolve the resting border width, excluding the focus ring.
    pub fn resolved_border_width(&self) -> f32 {
        self.style.border_width.unwrap_or(match self.variant {
            ButtonVariant::Subtle => 0.0,
            _ => 1.0,
        })
    }

    pub fn on_click(mut self, message: M) -> WidgetNode<M> {
        self.message = Some(message);
        WidgetNode::Button(self)
    }
    pub fn activate(&self) -> Option<&M> {
        if self.disabled {
            None
        } else {
            self.message.as_ref()
        }
    }
    /// Left x of the label for a button painted in `rect_x..rect_x + rect_width`
    /// with a shaped label `text_width` wide.
    ///
    /// - `style.text_align` unset or `Center`: centred, overflow pinned at the
    ///   left edge (`rect_x + max(0, rect_width - text_width) / 2`).
    /// - `Left`: `rect_x + pad`, where `pad` is `style.padding.left` when padding
    ///   is set, else 12.0 logical px.
    /// - `Right`: mirrors `Left` (`rect_x + rect_width - pad - text_width`, `pad`
    ///   from `style.padding.right`); text too wide for the rect clamps to
    ///   `rect_x + pad.left` so it starts where `Left` would.
    ///
    /// Padding is read as a whole: a partial setter such as `.pr(3.0)` sets
    /// every other side to 0. Left/Right alignment is intended for full-width
    /// or explicitly padded buttons; on an auto-width button (laid out with
    /// 10px side padding) the 12.0 default leaves `Right` clamped to `Left`.
    pub fn label_x(&self, rect_x: f32, rect_width: f32, text_width: f32) -> f32 {
        let pad = |side: fn(&acmeui_layout::Edges) -> f32| {
            self.style.padding.as_ref().map_or(DEFAULT_LABEL_PAD, side)
        };
        match self.style.text_align {
            None | Some(TextAlign::Center) => {
                rect_x + crate::label_align_offset(TextAlign::Center, rect_width, text_width)
            }
            Some(TextAlign::Left) => rect_x + pad(|e| e.left),
            Some(TextAlign::Right) => {
                let start = rect_x + pad(|e| e.left);
                (rect_x + rect_width - pad(|e| e.right) - text_width).max(start)
            }
        }
    }
    /// Resolve visual style from theme and state.
    /// Disabled colors take priority over explicit background and text colors.
    /// A custom background is tinted toward a contrasting theme color on hover and press.
    pub fn resolve_style(&self, theme: &Theme, state: ButtonState) -> ResolvedButtonStyle {
        let c = theme.colors;
        let selected = !self.disabled && self.is_selected();
        let background = if self.disabled {
            c.disabled_bg
        } else if let Some(bg) = self.style.background {
            let bg = bg.resolve(theme);
            if state.pressed || state.hovered {
                let tint = if theme.contrast(bg, c.foreground) > theme.contrast(bg, c.background) {
                    c.foreground
                } else {
                    c.background
                };
                bg.lerp(tint, if state.pressed { 0.16 } else { 0.08 })
            } else {
                bg
            }
        } else if selected {
            c.accent
        } else if state.pressed {
            match self.variant {
                ButtonVariant::Primary => c.primary_pressed,
                ButtonVariant::Danger => c.danger_pressed,
                ButtonVariant::Secondary | ButtonVariant::Ghost | ButtonVariant::Subtle => {
                    c.ghost_pressed
                }
            }
        } else if state.hovered {
            match self.variant {
                ButtonVariant::Primary => c.primary_hover,
                ButtonVariant::Danger => c.danger_hover,
                ButtonVariant::Secondary | ButtonVariant::Ghost | ButtonVariant::Subtle => {
                    c.ghost_hover
                }
            }
        } else {
            match self.variant {
                ButtonVariant::Primary => c.primary,
                ButtonVariant::Danger => c.danger,
                ButtonVariant::Secondary => c.secondary,
                ButtonVariant::Ghost | ButtonVariant::Subtle => {
                    ThemeColor::rgba(0.0, 0.0, 0.0, 0.0)
                }
            }
        };
        ResolvedButtonStyle {
            background,
            foreground: if self.disabled {
                c.disabled_foreground
            } else if let Some(fg) = self.style.text_color {
                fg.resolve(theme)
            } else if selected && self.style.background.is_none() {
                c.selection_foreground
            } else {
                let candidates = match self.variant {
                    ButtonVariant::Primary | ButtonVariant::Danger => {
                        [c.primary_foreground, c.background, c.foreground]
                    }
                    ButtonVariant::Secondary if !(state.pressed || state.hovered) => {
                        [c.secondary_foreground, c.foreground, c.background]
                    }
                    ButtonVariant::Secondary | ButtonVariant::Ghost | ButtonVariant::Subtle => {
                        [c.foreground, c.background, c.secondary_foreground]
                    }
                };
                let painted = if background.alpha == 0.0 {
                    c.background
                } else {
                    background
                };
                readable_foreground(theme, painted, candidates)
            },
            border: self
                .style
                .border_color
                .map_or(c.border, |color| color.resolve(theme)),
            focus: c.ring,
        }
    }
}

/// First candidate token reaching WCAG AA (4.5:1) on `bg`, else the highest
/// ratio. Only existing theme tokens are used.
fn readable_foreground(theme: &Theme, bg: ThemeColor, candidates: [ThemeColor; 3]) -> ThemeColor {
    candidates
        .iter()
        .copied()
        .find(|fg| theme.contrast(*fg, bg) >= 4.5)
        .unwrap_or_else(|| {
            candidates.iter().copied().fold(candidates[0], |best, fg| {
                if theme.contrast(fg, bg) > theme.contrast(best, bg) {
                    fg
                } else {
                    best
                }
            })
        })
}

impl<M> From<Button<M>> for WidgetNode<M> {
    fn from(value: Button<M>) -> Self {
        WidgetNode::Button(value)
    }
}

/// Implement the `Styled` trait so button builders can use tailwind‑style
/// utility methods directly on the button value.
impl<M> Styled for Button<M> {
    fn style(&self) -> &Style {
        &self.style
    }
    fn style_mut(&mut self) -> &mut Style {
        &mut self.style
    }
}
