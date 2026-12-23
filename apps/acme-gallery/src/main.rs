//! AcmeUI Gallery — showcase app for acmeui-ui components including Charts.
//!
//! Architecture:
//!   Row (root)
//!     ├── Column (sidebar, 200px) — AcmeUI + category buttons
//!     └── Column (content area) — flex
//!         ├── Row (toolbar, 40px) — theme toggle
//!         └── ScrollView (content) — flex, overflow scroll

#![allow(clippy::collapsible_if)]

use acmeui_core::{
    AtlasUpload, ClickDetector, Color, CursorHint, DrawCommand, GlyphDraw, GlyphFormat,
    HitRegionSpec, HitTestLayer, HitZLayer, NodeId, Painter, Point, PointerOutcome, Rect,
    RectStyle, RetainedTree, TextPrimitive,
};
use acmeui_layout::{LayoutEngine, LayoutNode, LayoutStyle, Length, Overflow, WidgetLayoutContext};
use acmeui_platform::{Application, FrameContext, PlatformEvent, WindowConfig, WindowId};
#[cfg(test)]
use acmeui_render_wgpu::{ClippedQuad, Frame, Quad, TextRun, scene_from_frame};
use acmeui_text::{FontSystem, GlyphAtlas, PreparedText, TextConstraints, TextStyle};
use acmeui_theme::packs::{available_themes, theme_by_name};
use acmeui_theme::{Theme, ThemeColor, ThemeMode};
use acmeui_ui::charts::{
    ChartPoint, ChartSeries, DonutSlice, PieSlice, ScatterPoint, area_chart, bar_chart,
    donut_chart, gauge, line_chart, pie_chart, scatter_chart, sparkline,
};
use acmeui_ui::foundations::{
    LiveRegionPoliteness, QrErrorCorrection, live_region, progress_ring, qr_code, visually_hidden,
};
use acmeui_ui::inputs::{
    CalendarDate, SelectOption, SliderMark, combobox, date_picker, slider_marks,
};
use acmeui_ui::mobile::{
    MobileAvatarSize, MobileBannerTone, MobileButtonSize, MobileDrawerSide, mobile_action,
    mobile_avatar, mobile_banner, mobile_button, mobile_card, mobile_carousel, mobile_chip,
    mobile_drawer, mobile_list_item, mobile_loader, mobile_notification, mobile_progress,
    mobile_search, mobile_segmented, mobile_sheet_handle, mobile_stepper, mobile_tab_bar,
    mobile_toggle,
};
use acmeui_ui::overlay::{DrawerPlacement, MenuFocus, drawer};
use acmeui_widgets::painter_bridge::{paint_canvas_with_theme, theme_color};
use acmeui_widgets::retained_binding::{RetainedBinding, bind_retained};
use acmeui_widgets::style::{Styled, TextAlign};
use acmeui_widgets::view_bridge::widget_to_views;
use acmeui_widgets::{
    ButtonSize, ButtonState, ButtonVariant, CardVariant, WidgetNode, button, canvas, card, column,
    label, label_with_size, row, scroll_view, separator,
};

mod edit_fields;
mod edit_host;
use edit_host::{EditAction, EditHost};
#[path = "mobile_banner.rs"]
mod banner_examples;
#[path = "mobile_notification.rs"]
mod notification_examples;
use notification_examples::NotificationDemo;
mod about_dialog;
#[path = "mobile_action.rs"]
mod action_examples;
mod anchor;
mod bottom_navigation;
mod calendar_range;
mod collapsible;
mod copy_button_demo;
mod interaction_messages;
mod value_inputs;
use copy_button_demo::{ClipboardWriter, SystemClipboard};
mod content_painter;
mod context_menu;
mod fab;
use content_painter::render_content_painter;
mod accessibility;
mod frame;
mod fullscreen;
mod modal;
mod notification;
mod theme_token_text;
use theme_token_text::theme_token_text_examples;
mod overlay_preview;
mod page_header;
mod tour;
use tour::TourDemo;
mod checkbox_cards;
mod navigation_menu;
mod radio_cards;
mod segmented_control;
mod sidebar;
mod sidenav;
use checkbox_cards::CheckboxCardsDemo;
use navigation_menu::NavMenuDemo;
use radio_cards::RadioCardsDemo;
use segmented_control::SegmentedControlDemo;
use sidebar::SidebarDemo;
use sidenav::SidenavDemo;
mod speed_dial;
use speed_dial::SpeedDialDemo;
mod snackbar;
use snackbar::SnackbarDemo;
mod data_list_examples;
mod data_table_examples;
mod data_tree_examples;
mod paper_examples;
mod spinner_motion;
mod surface_finish_examples;
mod swipe_actions;
mod theme_pack_examples;
use spinner_motion::SpinnerDemo;
use swipe_actions::SwipeDemo;
#[path = "mobile_list_item.rs"]
mod list_examples;

fn main() -> Result<(), acmeui_platform::PlatformError> {
    acmeui_platform::run(Gallery::new())
}

// ── Constants ────────────────────────────────────────────────────────────────

const SIDEBAR_WIDTH: f32 = 200.0;
const TOOLBAR_HEIGHT: f32 = 40.0;

struct CategoryInfo {
    name: &'static str,
    #[allow(dead_code)]
    pages: &'static [&'static str],
}

const CATEGORIES: &[CategoryInfo] = &[
    CategoryInfo {
        name: "Design System",
        pages: &["Tokens", "Colors", "Typography", "Spacing"],
    },
    CategoryInfo {
        name: "Foundations",
        pages: &["Typography", "Colors"],
    },
    CategoryInfo {
        name: "Inputs",
        pages: &["Button", "Variants"],
    },
    CategoryInfo {
        name: "Layout",
        pages: &["Row & Column", "Scroll"],
    },
    CategoryInfo {
        name: "Overlay",
        pages: &["Tooltip", "Menu"],
    },
    CategoryInfo {
        name: "Data",
        pages: &["Table", "Tree"],
    },
    CategoryInfo {
        name: "Charts",
        pages: &["All Charts"],
    },
    CategoryInfo {
        name: "Mobile",
        pages: &[
            "List items",
            "Banners",
            "Notifications",
            "Avatars",
            "Chips",
            "Search",
            "Loader",
            "Progress",
            "Cards",
            "Controls",
            "Button sizes",
            "States",
        ],
    },
];

// ── Messages ─────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
enum GalleryMessage {
    SelectCategory(usize),
    ToggleTheme,
    CycleTheme,
    DpiInfo,
    ToggleReducedMotion,
    MobilePressed(MobileButtonSize),
    MobileToggle(bool),
    MobileValue(i64),
    MobileSelected(usize),
    MobileChipToggle,
    MobileChipTap,
    MobileChipDismiss,
    ButtonGroupSelect(usize),
    CommandBarAction(usize),
    /// ROADMAP 127: the catalog carousel and zoom view controls.
    CarouselPrev,
    CarouselNext,
    ZoomIn,
    ZoomOut,
    /// ROADMAP 127: the action sheet's Cancel button.
    ActionSheetCancel,
    MobileChipRestore,
    MobileBannerAction,
    MobileBannerDismiss,
    MobileBannerRestore,
    MobileNotificationAction,
    MobileNotificationDismiss,
    MobileNotificationShow,
    MobileActionPress(bool),
    ActionSheetPick(usize),
    MobileListItemTap(usize),
    MobileListItemReverse,
    MobileListItemDetails,
    MobileSearchEdited,
    /// A `text_field` / `input_group` edit marker on the Inputs page.
    EditFieldChanged,
    UrlFieldOpen,
    MobileSearchSubmit,
    MobileSearchClear,
    FabPress(usize),
    AboutClose,
    AboutShow,
    NotificationAction,
    NotificationClose,
    NotificationShow,
    FullscreenClose,
    FullscreenShow,
    ModalClose,
    ModalShow,
    ModalToggleBackdrop,
    ContextMenuCut,
    ContextMenuCopy,
    ContextMenuMore,
    ContextMenuCopyPath,
    ContextMenuShow,
    ContextMenuDismiss,
    AnchorNavigate(usize),
    CollapsibleToggle,
    /// ROADMAP 215: an accordion title, by section index.
    AccordionToggle(usize),
    /// ROADMAP 215: a tag's close control, by tag index.
    TagRemove(usize),
    /// ROADMAP 234: a tab, by index.
    TabSelect(usize),
    /// ROADMAP 234: a colour swatch, by its index in the demo's swatches.
    ColorSelect(u8),
    /// ROADMAP 237: the inputs that send their value.
    Value(value_inputs::ValueMessage),
    TagsRestore,
    CopySample,
    CollapsibleDisable,
    CalendarRangeToggle,
    RadioCardSelect(u8),
    SegmentSelect(usize),
    CheckboxCardToggle(u8),
    NavMenuSelect(u8),
    SidebarSelect(u8),
    SidenavSelect(u8),
    SpeedDialToggle,
    SpeedDialDirection,
    SpeedDialAction(usize),
    BottomNavigationSelect(usize),
    HeaderSave,
    HeaderReset,
    HeaderToggleDescription,
    TourPrevious,
    TourNext,
    TourFinish,
    TourRestart,
    SnackbarShow(bool),
    SnackbarAction,
    SnackbarDismiss,
    SwipeToggle,
    SwipeRestore,
    SwipeArchive,
    SwipeDelete,
    SelectHighContrast,
    LiveRegionAnnounce,
    DatePickerToggle,
    DatePickerSelectDate(CalendarDate),
    DatePickerPrevMonth,
    DatePickerNextMonth,
    ComboboxToggle,
    ComboboxSelect(u8),
    SliderMarkSelect(u8),
    DropdownToggle,
    DropdownMore,
    DropdownSelect(u8),
    DrawerToggle,
    DrawerClose,
    MobileTabSelect(usize),
    MobileDrawerToggle,
    MobileDrawerClose,
    MobileCarouselPrev,
    MobileCarouselNext,
    MobileCarouselSelect(usize),
    CanvasPing,
}

// ── Theme preference persistence ────────────────────────────────────────────

const THEME_PREF_FILE: &str = "acme-gallery-theme.conf";

/// Load the persisted theme preference (pack name, dark mode).
///
/// Returns `None` if the file is missing or unparseable; callers fall back to
/// the default theme.
fn load_theme_pref() -> Option<(String, bool)> {
    // Unit tests run in parallel in the package directory; reading a file another
    // test just wrote would make results depend on scheduling, so tests always
    // start from the default theme.
    if cfg!(test) {
        return None;
    }
    let content = std::fs::read_to_string(THEME_PREF_FILE).ok()?;
    let mut pack = None;
    let mut dark = None;
    for line in content.lines() {
        if let Some(value) = line.strip_prefix("pack=") {
            pack = Some(value.trim().to_string());
        } else if let Some(value) = line.strip_prefix("dark=") {
            dark = Some(value.trim() == "true");
        }
    }
    Some((pack?, dark?))
}

/// Persist the theme preference to disk (best-effort; ignore write errors).
fn save_theme_pref(pack: &str, dark: bool) {
    if cfg!(test) {
        return;
    }
    let content = format!("pack={pack}\ndark={dark}\n");
    let _ = std::fs::write(THEME_PREF_FILE, content);
}

// ── Hit regions ──────────────────────────────────────────────────────────────

struct HitRegion {
    rect: [f32; 4],
    message: GalleryMessage,
    scrolled: bool,
}

// ── State ────────────────────────────────────────────────────────────────────

struct Gallery {
    selected_category: usize,
    dark: bool,
    theme_pack: String,
    cursor: (f32, f32),
    hovered: Option<usize>,
    pressed: Option<usize>,
    scroll: f32,
    max_scroll: f32,
    button_info: Vec<HitRegion>,
    last_mobile_press: Option<MobileButtonSize>,
    button_group_selected: usize,
    command_bar_last: Option<usize>,
    /// ROADMAP 127: the catalog carousel's slide and zoom view's level.
    carousel_slide: usize,
    zoom_level: f32,
    action_sheet_cancelled: bool,
    mobile_checked: bool,
    mobile_value: i64,
    mobile_selected: usize,
    search: EditHost,
    /// The Inputs page `text_field` and `input_group` (ROADMAP 102).
    name_field: EditHost,
    url_field: EditHost,
    chip_selected: bool,
    chip_visible: bool,
    chip_action: &'static str,
    banner_visible: bool,
    banner_action: &'static str,
    notification: NotificationDemo,
    action_status: &'static str,
    action_sheet_pick: Option<usize>,
    list_focus: Option<usize>,
    last_list_tap: Option<usize>,
    list_reverse: bool,
    list_details: bool,
    fab_status: &'static str,
    speed_dial: SpeedDialDemo,
    radio_cards: RadioCardsDemo,
    segments: SegmentedControlDemo,
    checkbox_cards: CheckboxCardsDemo,
    nav_menu: NavMenuDemo,
    side_nav: SidebarDemo,
    sidenav: SidenavDemo,
    bottom_selected: usize,
    header_description: bool,
    header_saves: usize,
    tour: TourDemo,
    /// The current tour step's target rectangle, in page coordinates.
    tour_spotlight: Option<[f32; 4]>,
    /// The tour's target row while a step is shown; the spotlight dims it
    /// around the target (ROADMAP 156).
    tour_area: Option<[f32; 4]>,
    about_visible: bool,
    about_closes: usize,
    notification_visible: bool,
    notification_actions: usize,
    notification_closes: usize,
    /// When the desktop notification shown by "Show notification" expires,
    /// from the component's own `duration_secs`.
    notification_deadline: Option<std::time::Instant>,
    /// Time left on the countdown while the pointer pauses it.
    notification_paused: Option<std::time::Duration>,
    /// The shown desktop notification's rectangle, in page coordinates.
    notification_rect: Option<[f32; 4]>,
    /// Whether the pointer is over the shown desktop notification.
    notification_pointer_over: bool,
    notification_expired: usize,
    fullscreen_visible: bool,
    fullscreen_closes: usize,
    modal_visible: bool,
    modal_dismissible: bool,
    modal_closes: usize,
    context_menu_open: bool,
    menu_focus: MenuFocus,
    menu_preedit: bool,
    context_menu_position: (f32, f32),
    preview_hits: Option<acmeui_widgets::hit_bridge::HitRegistry<GalleryMessage>>,
    context_menu_cuts: usize,
    context_menu_copies: usize,
    anchor_selected: usize,
    anchor_navigations: usize,
    collapsible_open: bool,
    collapsible_disabled: bool,
    collapsible_toggles: usize,
    accordion_open: [bool; 2],
    tags_removed: [bool; 3],
    tab_selected: usize,
    picked_color: Option<u8>,
    values: value_inputs::ValueInputs,
    sliders: Vec<(
        NodeId,
        acmeui_widgets::hit_bridge::PointerRegion<GalleryMessage>,
    )>,
    clipboard: Box<dyn ClipboardWriter + Send>,
    copy_state: acmeui_ui::foundations::CopyState,
    copy_error: Option<String>,
    calendar_range: bool,
    snackbar: SnackbarDemo,
    swipe: SwipeDemo,
    spinner: SpinnerDemo,
    live_region_status: &'static str,
    date_picker_open: bool,
    date_year: u32,
    date_month: u32,
    /// The picked date; it stays picked while other months are browsed.
    date_selected: Option<CalendarDate>,
    combobox_open: bool,
    combobox_value: &'static str,
    slider_value: f32,
    dropdown_open: bool,
    dropdown_status: &'static str,
    drawer_open: bool,
    mobile_tab_index: usize,
    mobile_drawer_open: bool,
    mobile_carousel_index: usize,
    canvas_pings: usize,

    hit_nodes: Vec<NodeId>,
    accessibility: accessibility::GalleryAccessibility,
    hit_layer: HitTestLayer,
    click_detector: ClickDetector,
    viewport_clip: [f32; 4],
    hit_layer_fingerprint: u64,
    event_seq: u64,

    fonts: FontSystem,
    atlas: GlyphAtlas,
    layout: LayoutEngine,
    retained: RetainedLayoutState,
    /// The last frame's layout and what has changed since (ROADMAP 235).
    reuse: frame::FrameReuse,
    #[cfg(test)]
    last_frame_layout: Option<(LayoutNode, acmeui_layout::LayoutSnapshot)>,
}

impl Gallery {
    fn new() -> Self {
        // Restore persisted theme preference, falling back to defaults.
        let (theme_pack, dark) = load_theme_pref()
            .filter(|(pack, _)| pack == "default" || available_themes().contains(&pack.as_str()))
            .unwrap_or_else(|| ("default".to_string(), false));
        Self {
            selected_category: CATEGORIES.len() - 1, // Start on the newest showcase page.
            dark,
            theme_pack,
            cursor: (0.0, 0.0),
            hovered: None,
            pressed: None,
            scroll: 0.0,
            max_scroll: 0.0,
            button_info: Vec::new(),
            last_mobile_press: None,
            button_group_selected: 0,
            command_bar_last: None,
            carousel_slide: 0,
            zoom_level: 1.25,
            action_sheet_cancelled: false,
            mobile_checked: false,
            mobile_value: 2,
            mobile_selected: 0,
            search: EditHost::mobile_search(),
            name_field: EditHost::new("gallery_name__input", "Your name · 你的名字", Vec::new()),
            url_field: EditHost::new(
                "gallery_url__input",
                "example.com",
                vec![("gallery_url__go", EditAction::Submit)],
            ),
            chip_selected: true,
            chip_visible: true,
            chip_action: "none",
            banner_visible: true,
            banner_action: "none",
            notification: NotificationDemo::new(),
            action_status: "none",
            action_sheet_pick: None,
            list_focus: None,
            last_list_tap: None,
            list_reverse: false,
            list_details: true,
            fab_status: "none",
            speed_dial: SpeedDialDemo::default(),
            radio_cards: RadioCardsDemo::default(),
            segments: SegmentedControlDemo::default(),
            checkbox_cards: CheckboxCardsDemo::default(),
            nav_menu: NavMenuDemo::default(),
            side_nav: SidebarDemo::default(),
            sidenav: SidenavDemo::default(),
            bottom_selected: 0,
            header_description: true,
            header_saves: 0,
            tour: TourDemo::default(),
            tour_spotlight: None,
            tour_area: None,
            about_visible: true,
            about_closes: 0,
            notification_visible: true,
            notification_actions: 0,
            notification_closes: 0,
            notification_deadline: None,
            notification_paused: None,
            notification_rect: None,
            notification_pointer_over: false,
            notification_expired: 0,
            fullscreen_visible: true,
            fullscreen_closes: 0,
            modal_visible: true,
            modal_dismissible: false,
            modal_closes: 0,
            context_menu_open: false,
            menu_focus: MenuFocus::default(),
            menu_preedit: false,
            context_menu_position: (0.0, 0.0),
            preview_hits: None,
            context_menu_cuts: 0,
            context_menu_copies: 0,
            anchor_selected: 0,
            anchor_navigations: 0,
            collapsible_open: false,
            collapsible_disabled: false,
            collapsible_toggles: 0,
            accordion_open: [true, false],
            tags_removed: [false; 3],
            tab_selected: 0,
            picked_color: None,
            values: value_inputs::ValueInputs::default(),
            sliders: Vec::new(),
            clipboard: Box::new(SystemClipboard::default()),
            copy_state: acmeui_ui::foundations::CopyState::Idle,
            copy_error: None,
            calendar_range: true,
            snackbar: SnackbarDemo::new(),
            swipe: SwipeDemo::new(),
            spinner: SpinnerDemo::new(),
            live_region_status: "Ready",
            date_picker_open: false,
            date_year: 2026,
            date_month: 11,
            date_selected: Some(CalendarDate {
                year: 2026,
                month: 11,
                day: 15,
            }),
            combobox_open: false,
            combobox_value: "AcmeUI Native",
            slider_value: 50.0,
            dropdown_open: false,
            dropdown_status: "none",
            drawer_open: false,
            mobile_tab_index: 0,
            mobile_drawer_open: false,
            mobile_carousel_index: 0,
            canvas_pings: 0,
            hit_nodes: Vec::new(),
            accessibility: Default::default(),
            hit_layer: HitTestLayer::new(),
            click_detector: ClickDetector::new(),
            viewport_clip: [SIDEBAR_WIDTH, TOOLBAR_HEIGHT, 900.0, 660.0],
            hit_layer_fingerprint: 0,
            event_seq: 0,
            fonts: FontSystem::new(),
            atlas: GlyphAtlas::default(),
            layout: LayoutEngine::new(),
            retained: RetainedLayoutState::new(),
            reuse: Default::default(),
            #[cfg(test)]
            last_frame_layout: None,
        }
    }

    // ── Widget Tree ──────────────────────────────────────────────────────────

    fn description(&self) -> WidgetNode<GalleryMessage> {
        row()
            .key("gallery_root")
            .child(self.sidebar())
            .child(self.content_area())
            .build()
    }

    fn sidebar(&self) -> WidgetNode<GalleryMessage> {
        let mut col = column::<GalleryMessage>()
            .key("sidebar")
            .gap(4.0)
            .padding(12.0);
        col = col.child(label_with_size("AcmeUI", 18.0));
        col = col.child(separator());
        for (i, cat) in CATEGORIES.iter().enumerate() {
            let mut btn = button::<GalleryMessage>(format!("category_{i}"), cat.name);
            if i == self.selected_category {
                btn = btn.primary();
            }
            col = col.child(btn.on_click(GalleryMessage::SelectCategory(i)));
        }
        col.build()
    }

    /// The toolbar's theme, pack and info labels, shared by the layout and
    /// the painter. ROADMAP 170: plain text; "☀", "🌙", "🎨", "✓", "⚠" and
    /// "ℹ" are missing from the Gallery font and drew as boxes.
    fn toolbar_labels(&self) -> [String; 3] {
        let aa = if self.current_theme().meets_wcag_aa() {
            "AA"
        } else {
            "AA fail"
        };
        [
            (if self.dark { "Light" } else { "Dark" }).to_string(),
            format!("{} · {aa}", self.theme_pack),
            "Info".to_string(),
        ]
    }

    fn toolbar(&self) -> WidgetNode<GalleryMessage> {
        let [theme_label, pack_label, info_label] = self.toolbar_labels();
        row()
            .key("toolbar")
            .gap(8.0)
            .padding(8.0)
            .child(button("theme_btn", theme_label).on_click(GalleryMessage::ToggleTheme))
            .child(button("pack_btn", pack_label).on_click(GalleryMessage::CycleTheme))
            .child(button("info_btn", info_label).on_click(GalleryMessage::DpiInfo))
            .build()
    }

    /// Resolve the active theme from the selected pack and light/dark mode.
    fn current_theme(&self) -> Theme {
        let mode = if self.dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        theme_by_name(&self.theme_pack, mode).unwrap_or_else(|| match mode {
            ThemeMode::Dark => Theme::dark(),
            ThemeMode::Light => Theme::light(),
        })
    }

    /// Advance to the next theme pack ("default" → apple → windows10 → …).
    fn cycle_theme(&mut self) {
        // Build the ordered list: default first, then registered packs.
        let mut order: Vec<String> = vec!["default".to_string()];
        order.extend(available_themes().iter().map(|s| s.to_string()));
        let pos = order
            .iter()
            .position(|p| p == &self.theme_pack)
            .unwrap_or(0);
        self.theme_pack = order[(pos + 1) % order.len()].clone();
        save_theme_pref(&self.theme_pack, self.dark);
    }

    fn content_area(&self) -> WidgetNode<GalleryMessage> {
        let page = self.render_page();
        column()
            .key("content_area")
            .child(self.toolbar())
            .child(scroll_view("content_scroll").child(page).build())
            .build()
    }

    fn render_page(&self) -> WidgetNode<GalleryMessage> {
        match self.selected_category {
            0 => self.design_system_page(),
            1 => self.foundations_page(),
            2 => self.inputs_page(),
            3 => self.layout_page(),
            4 => self.overlay_page(),
            5 => self.data_page(),
            6 => self.charts_page(),
            7 => self.mobile_page(),
            _ => label("Unknown category"),
        }
    }

    fn foundations_page(&self) -> WidgetNode<GalleryMessage> {
        column()
            .key("foundations_page")
            .gap(16.0)
            .padding(24.0)
            .child(label_with_size("Foundations", 24.0))
            .child(separator())
            .child(self.page_section("Surface Finishes", self.surface_finish_examples()))
            .child(self.page_section("Collapsible — typed toggle", self.collapsible_examples()))
            .child(self.page_section("CopyButton — clipboard", self.copy_examples()))
            .child(self.page_section("Calendar — date range", self.calendar_range_examples()))
            .child(
                self.page_section(
                    "Typography",
                    column()
                        .gap(8.0)
                        .child(label("The complete type scale from the V2 design system:"))
                        .child(label_with_size(
                            "h1 28px — Page titles and hero headings",
                            28.0,
                        ))
                        .child(label_with_size("h2 22px — Major section headers", 22.0))
                        .child(label_with_size("h3 18px — Card and panel titles", 18.0))
                        .child(label_with_size("h4 16px — Subsection headings", 16.0))
                        .child(label_with_size("Body 14px — Default reading text", 14.0))
                        .child(label_with_size("Caption 12px — Helper, timestamps", 12.0))
                        .child(label_with_size("Small 11px — Legal, meta", 11.0))
                        .build(),
                ),
            )
            .child(
                self.page_section(
                    "Color Palette",
                    column()
                        .gap(12.0)
                        .child(label("Semantic color tokens respond to light/dark mode."))
                        .child(label_with_size("Surface Colors", 16.0))
                        .child(
                            row()
                                .gap(12.0)
                                .child(self.color_card(
                                    "Background",
                                    acmeui_widgets::style::ColorToken::Background,
                                ))
                                .child(self.color_card(
                                    "Surface",
                                    acmeui_widgets::style::ColorToken::Surface,
                                ))
                                .build(),
                        )
                        .child(label_with_size("Interactive Colors", 16.0))
                        .child(
                            row()
                                .gap(8.0)
                                .child(
                                    button("fc_primary", "Primary")
                                        .primary()
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("fc_secondary", "Secondary")
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("fc_danger", "Danger")
                                        .variant(ButtonVariant::Danger)
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .build(),
                        )
                        .build(),
                ),
            )
            .child(self.page_section(
                "Theme-token text — link and diff",
                theme_token_text_examples(),
            ))
            .child(self.page_section(
                "Tabs, swatches, accordion and tags — typed messages",
                self.interaction_message_examples(),
            ))
            .child(
                self.page_section(
                    "ProgressRing, QR code & LiveRegion",
                    column()
                        .key("foundations_p4_section")
                        .gap(12.0)
                        .child(
                            row()
                                .key("foundations_p4_canvas_row")
                                .gap(16.0)
                                .child(
                                    progress_ring::<GalleryMessage>(68.0)
                                        .key("foundations_progress_ring")
                                        .size(56.0)
                                        .show_label(true),
                                )
                                .child(
                                    qr_code::<GalleryMessage>("https://acme-ui.native")
                                        .key("foundations_qr_code")
                                        .size(132.0),
                                )
                                // ROADMAP 132: level H; an upper-case URL is
                                // encoded in alphanumeric mode.
                                .child(
                                    qr_code::<GalleryMessage>(QR_CODE_H_VALUE)
                                        .key("foundations_qr_code_h")
                                        .error_correction(QrErrorCorrection::H)
                                        .size(132.0),
                                )
                                .build(),
                        )
                        .child(
                            row()
                                .key("foundations_live_region_row")
                                .gap(8.0)
                                .items_center()
                                .child(
                                    button("foundations_live_btn", "Announce Status")
                                        .on_click(GalleryMessage::LiveRegionAnnounce),
                                )
                                .child(label(format!(
                                    "LiveRegion status: {}",
                                    self.live_region_status
                                )))
                                .child(
                                    live_region::<GalleryMessage>(self.live_region_status)
                                        .key("foundations_live_region")
                                        .politeness(LiveRegionPoliteness::Polite),
                                )
                                .build(),
                        )
                        .child(
                            row()
                                .key("foundations_visually_hidden_row")
                                .gap(8.0)
                                .child(label("VisuallyHidden: the next item is read, not drawn"))
                                .child(
                                    visually_hidden::<GalleryMessage>(
                                        "Screen readers hear this description; it takes no space.",
                                    )
                                    .key("foundations_visually_hidden"),
                                )
                                .child(label("(end of row)"))
                                .build(),
                        )
                        .build(),
                ),
            )
            .child(self.page_section(
                "Catalog — display components",
                foundations_catalog::foundations_catalog(&self.current_theme()),
            ))
            .child(self.page_section(
                "Catalog — primitives, typography and lists",
                primitives_catalog::primitives_catalog(),
            ))
            .build()
    }

    fn inputs_page(&self) -> WidgetNode<GalleryMessage> {
        column()
            .key("inputs_page")
            .gap(24.0)
            .padding(24.0)
            .child(label_with_size("Inputs", 24.0))
            .child(separator())
            .child(self.page_section("Segmented Control", self.segmented_control_example()))
            .child(self.page_section("RadioCards — typed selection", self.radio_cards_examples()))
            .child(self.page_section(
                "CheckboxCards — typed toggling",
                self.checkbox_cards_examples(),
            ))
            .child(self.page_section(
                "Text Field and Input Group — editing",
                self.text_field_examples(),
            ))
            .child(
                self.page_section(
                    "Button Variants",
                    column()
                        .gap(12.0)
                        .child(label("Button variants, selection, and disabled text:"))
                        .child(
                            row()
                                .gap(8.0)
                                .child(
                                    button("iv_primary", "Primary")
                                        .primary()
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("iv_secondary", "Secondary")
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("iv_ghost", "Ghost")
                                        .variant(ButtonVariant::Ghost)
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("iv_danger", "Danger")
                                        .variant(ButtonVariant::Danger)
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("iv_subtle", "Subtle")
                                        .variant(ButtonVariant::Subtle)
                                        .selected(false)
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("iv_selected", "Selected")
                                        .variant(ButtonVariant::Subtle)
                                        .selected(true)
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button::<GalleryMessage>("iv_disabled", "Disabled")
                                        .disabled(true),
                                )
                                .build(),
                        )
                        .build(),
                ),
            )
            .child(
                self.page_section(
                    "Button Sizes",
                    column()
                        .gap(12.0)
                        .child(label("Four size tiers from compact to prominent:"))
                        .child(
                            row()
                                .gap(8.0)
                                .child(
                                    button("is_xs", "XS")
                                        .size(ButtonSize::XS)
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("is_sm", "Small")
                                        .size(ButtonSize::Small)
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("is_md", "Medium")
                                        .size(ButtonSize::Medium)
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("is_lg", "Large")
                                        .size(ButtonSize::Large)
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .build(),
                        )
                        .build(),
                ),
            )
            .child(
                self.page_section(
                    "Button States",
                    column()
                        .gap(12.0)
                        .child(label("Default idle state and loading indicator:"))
                        .child(
                            row()
                                .gap(8.0)
                                .child(
                                    button("ist_default", "Default")
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("ist_loading", "Loading …")
                                        .loading(true)
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .build(),
                        )
                        .build(),
                ),
            )
            .child(
                self.page_section(
                    "DatePicker — calendar selector",
                    column()
                        .key("inputs_date_picker_section")
                        .gap(8.0)
                        .child(
                            row()
                                .gap(8.0)
                                .items_center()
                                .child(
                                    button(
                                        "inputs_date_toggle",
                                        if self.date_picker_open {
                                            "Hide Calendar"
                                        } else {
                                            "Show Calendar"
                                        },
                                    )
                                    .on_click(GalleryMessage::DatePickerToggle),
                                )
                                .child(label(match self.date_selected {
                                    Some(date) => format!(
                                        "Selected: {date} (showing {:04}-{:02})",
                                        self.date_year, self.date_month
                                    ),
                                    None => format!(
                                        "Browsing: {:04}-{:02}",
                                        self.date_year, self.date_month
                                    ),
                                }))
                                .build(),
                        )
                        .child(
                            date_picker::<GalleryMessage>("inputs_date_picker")
                                .year(self.date_year)
                                .month(self.date_month)
                                .selected_day(
                                    self.date_selected
                                        .filter(|date| {
                                            (date.year, date.month)
                                                == (self.date_year, self.date_month)
                                        })
                                        .map(|date| date.day),
                                )
                                .open(self.date_picker_open)
                                .placeholder("Pick a date")
                                .on_select_date(GalleryMessage::DatePickerSelectDate)
                                .on_prev_month(GalleryMessage::DatePickerPrevMonth)
                                .on_next_month(GalleryMessage::DatePickerNextMonth),
                        )
                        .build(),
                ),
            )
            .child(
                self.page_section(
                    "Combobox — option filter",
                    column()
                        .key("inputs_combobox_section")
                        .gap(8.0)
                        .child(
                            combobox::<GalleryMessage>("inputs_combobox")
                                .value(self.combobox_value)
                                .placeholder("Choose target...")
                                .option(SelectOption::new("AcmeUI Native", "acme"))
                                .option(SelectOption::new("Rust WGPU", "wgpu"))
                                .option(SelectOption::new("Taffy Layout", "taffy"))
                                .open(self.combobox_open)
                                .on_toggle(GalleryMessage::ComboboxToggle)
                                .on_select_option(combobox_option_message),
                        )
                        .child(label(format!(
                            "Combobox: {} ({})",
                            self.combobox_value,
                            if self.combobox_open { "open" } else { "closed" }
                        )))
                        .build(),
                ),
            )
            .child(
                self.page_section(
                    "SliderMarks — stepped marks",
                    column()
                        .key("inputs_slider_marks_section")
                        .gap(8.0)
                        .child(
                            slider_marks::<GalleryMessage>(self.slider_value)
                                .key("inputs_slider_marks")
                                .min(0.0)
                                .max(100.0)
                                .mark(SliderMark::new(0.0, "0%"))
                                .mark(SliderMark::new(25.0, "25%"))
                                .mark(SliderMark::new(50.0, "50%"))
                                .mark(SliderMark::new(75.0, "75%"))
                                .mark(SliderMark::new(100.0, "100%"))
                                .on_change(slider_mark_message),
                        )
                        .build(),
                ),
            )
            .child(self.page_section(
                "Inputs that send their value · 送出新值",
                self.value_input_examples(),
            ))
            .child(self.page_section(
                "Catalog — input components (static previews)",
                inputs_catalog::inputs_catalog(),
            ))
            .child(self.page_section(
                "Catalog — selection and transfer inputs",
                foundations_catalog::catalog(
                    "inputs_catalog_more",
                    self.inputs_catalog_more_entries(),
                ),
            ))
            .build()
    }

    fn layout_page(&self) -> WidgetNode<GalleryMessage> {
        column()
            .key("layout_page")
            .gap(16.0)
            .padding(24.0)
            .child(label_with_size("Layout", 24.0))
            .child(separator())
            .child(self.page_section("Anchor — typed navigation", self.anchor_examples()))
            .child(self.page_section(
                "BottomNavigation — typed selection",
                self.bottom_navigation_examples(),
            ))
            .child(self.page_section("PageHeader — retained actions", self.page_header_examples()))
            .child(self.page_section(
                "NavigationMenu — typed activation",
                self.nav_menu_examples(),
            ))
            .child(label("Paper: rounded, square elevated, square outlined"))
            .child(self.paper_examples())
            .child(
                self.page_section(
                    "Row & Column",
                    column()
                        .gap(8.0)
                        .child(label("Row (space between):"))
                        .child(
                            row()
                                .gap(8.0)
                                .justify_between()
                                .child(label("[A]"))
                                .child(label("[B]"))
                                .child(label("[C]"))
                                .build(),
                        )
                        .child(
                            row()
                                .width(240.0)
                                .gap(8.0)
                                .items_center()
                                .child(
                                    acmeui_widgets::label_builder(
                                        "很長的說明文字，空間不足時顯示省略號",
                                    )
                                    .truncate(true)
                                    .build(),
                                )
                                .child(button::<GalleryMessage>("truncate_example", "Details"))
                                .build(),
                        )
                        .child(
                            acmeui_widgets::label_builder("Right-aligned label")
                                .text_align(TextAlign::Right)
                                .build(),
                        )
                        .child(
                            button::<GalleryMessage>(
                                "right_aligned_example",
                                "Right-aligned action",
                            )
                            .full_width(true)
                            .text_align(TextAlign::Right),
                        )
                        .child(label("Wrapping row:"))
                        .child(
                            row()
                                .width(200.0)
                                .gap(8.0)
                                .flex_wrap()
                                .child(
                                    button::<GalleryMessage>("wrap_1", "Option A")
                                        .w(Length::px(90.0)),
                                )
                                .child(
                                    button::<GalleryMessage>("wrap_2", "Option B")
                                        .w(Length::px(90.0)),
                                )
                                .child(
                                    button::<GalleryMessage>("wrap_3", "Option C")
                                        .w(Length::px(90.0)),
                                )
                                .build(),
                        )
                        .child(label("Column (vertical):"))
                        .child(
                            column()
                                .gap(4.0)
                                .child(label("Item 1"))
                                .child(label("Item 2"))
                                .child(label("Item 3"))
                                .build(),
                        )
                        .build(),
                ),
            )
            .child(
                self.page_section(
                    "Scroll",
                    column()
                        .gap(4.0)
                        .child(label("The page you're viewing is inside a ScrollView."))
                        .child(label("Try scrolling to see all content."))
                        .child(
                            column()
                                .height(80.0)
                                .child(
                                    scroll_view("percent_height")
                                        .h(Length::Percent(0.5))
                                        .child(label("40 px viewport"))
                                        .child(label("Second line"))
                                        .child(label("Below the viewport"))
                                        .build(),
                                )
                                .build(),
                        )
                        .child(
                            scroll_view("nested_scroll_outer")
                                .viewport_height(120.0)
                                .child(button("nested_scroll_toolbar", "Toolbar"))
                                .child(
                                    (1..=10)
                                        .fold(
                                            scroll_view("nested_scroll_inner")
                                                .viewport_height(100.0),
                                            |view, line| view.child(label(format!("Line {line}"))),
                                        )
                                        .build(),
                                )
                                .build(),
                        )
                        .build(),
                ),
            )
            .child(self.page_section("Sidebar — typed activation", self.sidebar_examples()))
            .child(self.page_section("Sidenav — typed sections", self.sidenav_examples()))
            .child(self.page_section(
                "Catalog — layout components",
                layout_catalog::layout_catalog(),
            ))
            .child(self.page_section(
                "Catalog — desktop components (static previews)",
                desktop_catalog::desktop_catalog(self.command_bar_last),
            ))
            .build()
    }

    fn overlay_page(&self) -> WidgetNode<GalleryMessage> {
        column()
            .key("overlay_page")
            .gap(16.0)
            .padding(24.0)
            .child(label_with_size("Overlay", 24.0))
            .child(separator())
            .child(self.page_section(
                "Notification — controlled actions",
                self.desktop_notification_examples(),
            ))
            .child(self.page_section("Fullscreen — Close message", self.fullscreen_examples()))
            .child(self.page_section("SpeedDial — typed actions", self.speed_dial_examples()))
            .child(self.page_section("Modal — backdrop dismissal", self.modal_examples()))
            .child(self.page_section(
                "Context menu — F6 · keyboard / right-click",
                self.context_menu_examples(),
            ))
            .child(
                self.page_section(
                    "DropdownMenu — F7 · keyboard",
                    column()
                        .key("overlay_dropdown_section")
                        .height(220.)
                        .gap(8.0)
                        .child(
                            row()
                                .gap(12.0)
                                .items_center()
                                .child(self.dropdown_example())
                                .child(label(format!(
                                    "Dropdown: {} ({})",
                                    self.dropdown_status,
                                    if self.dropdown_open { "open" } else { "closed" }
                                )))
                                .build(),
                        )
                        .build(),
                ),
            )
            .child(
                self.page_section(
                    "Watermark",
                    column()
                        .key("watermark_preview")
                        // ROADMAP 129: the default builder follows the theme.
                        .child(acmeui_ui::foundations::watermark("DRAFT").build())
                        .build(),
                ),
            )
            .child(self.page_section("About card — Close message", self.about_dialog_examples()))
            .child(self.page_section("Tour — controlled steps", self.tour_examples()))
            .child(
                self.page_section(
                    "Tooltip",
                    column()
                        .gap(6.0)
                        .child(label("Tooltip shows on hover (requires runtime)."))
                        .child(label("Widget definition: tooltip(key, anchor, text)"))
                        .build(),
                ),
            )
            .child(
                self.page_section(
                    "Menu",
                    column()
                        .gap(6.0)
                        .child(label("Dropdown menu with items."))
                        .child(label("menu(key).item(menu_item(id, label)).build()"))
                        .build(),
                ),
            )
            .child(
                self.page_section(
                    "Drawer — slide-over panel",
                    column()
                        .key("overlay_drawer_section")
                        .gap(8.0)
                        .child(
                            row()
                                .gap(8.0)
                                .items_center()
                                .child(
                                    button(
                                        "overlay_drawer_toggle",
                                        if self.drawer_open {
                                            "Close Drawer"
                                        } else {
                                            "Open Drawer"
                                        },
                                    )
                                    .on_click(GalleryMessage::DrawerToggle),
                                )
                                .child(label(format!(
                                    "Drawer: {}",
                                    if self.drawer_open { "open" } else { "closed" }
                                )))
                                .build(),
                        )
                        .child(
                            drawer::<GalleryMessage>("overlay_drawer")
                                .title("Inspector Drawer")
                                .placement(DrawerPlacement::Right)
                                .backdrop(true)
                                .open(self.drawer_open)
                                .on_close(GalleryMessage::DrawerClose)
                                // ROADMAP 215: the closed indicator opens it.
                                .on_open(GalleryMessage::DrawerToggle)
                                .content(label("Drawer canvas backdrop & controls.")),
                        )
                        .build(),
                ),
            )
            .child(self.page_section("Status badges and colors", self.status_color_examples()))
            .child(self.page_section(
                "Catalog — overlay components (inline previews)",
                foundations_catalog::catalog(
                    "overlay_catalog",
                    overlay_mobile_catalog::overlay_catalog_entries(),
                ),
            ))
            .child(self.page_section(
                "Catalog — media and browser components (static previews)",
                browser_catalog::browser_catalog(self.carousel_slide, self.zoom_level),
            ))
            .build()
    }

    fn status_color_examples(&self) -> WidgetNode<GalleryMessage> {
        use acmeui_ui::{Tone, foundations::badge};

        let theme = self.current_theme();
        let mut badges = row().gap(8.);
        for (label, tone) in [
            ("Success", Tone::Success),
            ("Warning", Tone::Warning),
            ("Danger", Tone::Danger),
            ("Info", Tone::Info),
        ] {
            badges = badges.child(badge(label).tone(tone).large().build_with_theme(&theme));
        }
        column()
            .key("overlay_status_colors")
            .gap(12.)
            .child(badges)
            .child(
                row()
                    .gap(12.)
                    .child(self.swatch(acmeui_widgets::style::ColorToken::Primary, "Primary"))
                    .child(self.swatch(acmeui_widgets::style::ColorToken::Info, "Info")),
            )
            .build()
    }

    fn data_page(&self) -> WidgetNode<GalleryMessage> {
        column()
            .key("data_page")
            .gap(16.0)
            .padding(24.0)
            .child(label_with_size("Data", 24.0))
            .child(separator())
            .child(self.page_section("DataList — density", self.data_list_examples()))
            .child(self.page_section("Table", self.data_table_example()))
            .child(self.page_section("Tree", self.data_tree_example()))
            .build()
    }

    fn charts_page(&self) -> WidgetNode<GalleryMessage> {
        let colors = self.current_theme().colors;
        column()
            .key("charts_page")
            .gap(20.0)
            .padding(24.0)
            .child(label_with_size("Charts", 24.0))
            .child(separator())
            .child(label(
                "All charts are static representations built from existing primitives.",
            ))
            // Interactive Canvas
            .child(
                self.page_section(
                    "Interactive Canvas — HitTestLayer",
                    row()
                        .gap(12.0)
                        .child(
                            canvas::<GalleryMessage>()
                                .key("charts_interactive_canvas")
                                .size(220.0, 36.0)
                                .cursor(CursorHint::Pointer)
                                .accessible_label("Trigger Canvas Ping")
                                .on_click(GalleryMessage::CanvasPing)
                                .paint(|painter, rect, theme| {
                                    painter.fill_rect(rect, theme_color(theme.colors.accent));
                                    let dot = Rect::new(
                                        rect.origin.x.get() + 10.0,
                                        rect.origin.y.get() + 10.0,
                                        16.0,
                                        16.0,
                                    );
                                    painter.fill_rect(dot, theme_color(theme.colors.primary));
                                }),
                        )
                        .child(label(format!("Canvas clicks: {}", self.canvas_pings)))
                        .build(),
                ),
            )
            // Bar Chart
            .child(
                self.page_section(
                    "BarChart · Two series by quarter",
                    // ROADMAP 134: named series grouped by category.
                    // ROADMAP 138: axis labels and a legend.
                    bar_chart::<GalleryMessage>("demo_bar")
                        .categories(["Q1", "Q2", "Q3", "Q4"])
                        .series(ChartSeries::new("North", [85.0, 62.0, 93.0, 47.0]))
                        .series(ChartSeries::new("South", [58.0, 71.0, 66.0, 80.0]))
                        .max_value(100.0)
                        .axis_labels(true)
                        .legend(true)
                        .build(),
                ),
            )
            // Line Chart
            .child(
                self.page_section(
                    "LineChart · Actual and target",
                    // ROADMAP 134: two named series. ROADMAP 206: the first is
                    // named "Actual", as the title says; unnamed points showed
                    // as "Series 1" in the legend.
                    line_chart::<GalleryMessage>("demo_line")
                        .categories(["Jan", "Feb", "Mar", "Apr", "May"])
                        .series(ChartSeries::new("Actual", [30.0, 55.0, 42.0, 78.0, 90.0]))
                        .series(ChartSeries::new("Target", [40.0, 50.0, 60.0, 70.0, 80.0]))
                        .axis_labels(true)
                        .legend(true)
                        .build(),
                ),
            )
            // Pie Chart
            .child(
                self.page_section(
                    "PieChart · Team allocation",
                    pie_chart::<GalleryMessage>("demo_pie")
                        .slice(PieSlice::new("Sales", 40.0, colors.info))
                        .slice(PieSlice::new("Marketing", 25.0, colors.success))
                        .slice(PieSlice::new("Engineering", 20.0, colors.warning))
                        .slice(PieSlice::new("Support", 15.0, colors.danger))
                        .build(),
                ),
            )
            // Area Chart
            .child(
                self.page_section(
                    "AreaChart · Mon–Fri orders",
                    // ROADMAP 143: the range and days are axis labels now.
                    area_chart::<GalleryMessage>("demo_area")
                        .point(ChartPoint::new("Mon", 20.0))
                        .point(ChartPoint::new("Tue", 45.0))
                        .point(ChartPoint::new("Wed", 38.0))
                        .point(ChartPoint::new("Thu", 72.0))
                        .point(ChartPoint::new("Fri", 60.0))
                        .axis_labels(true)
                        .build(),
                ),
            )
            .child(
                self.page_section(
                    "DonutChart · Request outcomes",
                    donut_chart("demo_donut")
                        .slice(DonutSlice::new("Completed", 72., colors.success))
                        .slice(DonutSlice::new("Queued", 21., colors.info))
                        .slice(DonutSlice::new("Retry", 7., colors.warning))
                        .build(),
                ),
            )
            .child(
                self.page_section(
                    "ScatterChart · Load (%) against latency (ms)",
                    // ROADMAP 143: the x and y ranges are axis labels now.
                    scatter_chart("demo_scatter")
                        .point(ScatterPoint::new("A", 10., 24.))
                        .point(ScatterPoint::new("B", 25., 34.))
                        .point(ScatterPoint::new("C", 40., 28.).size(1.5))
                        .point(ScatterPoint::new("D", 52., 48.))
                        .point(ScatterPoint::new("E", 63., 41.).size(1.5))
                        .point(ScatterPoint::new("F", 75., 62.).size(2.))
                        .point(ScatterPoint::new("G", 95., 80.).size(2.5))
                        .axis_labels(true)
                        .build(),
                ),
            )
            // Gauge
            .child(
                self.page_section(
                    "Gauge",
                    gauge::<GalleryMessage>("demo_gauge")
                        .value(72.0)
                        .max(100.0)
                        .label("CPU Usage")
                        .build(),
                ),
            )
            // Sparkline
            .child(
                self.page_section(
                    "Sparkline",
                    column()
                        .gap(6.0)
                        .child(label("Compact inline trend visualization:"))
                        .child(
                            sparkline::<GalleryMessage>("demo_spark")
                                .value(10.0)
                                .value(25.0)
                                .value(18.0)
                                .value(45.0)
                                .value(62.0)
                                .value(55.0)
                                .value(78.0)
                                .value(92.0)
                                .value(85.0)
                                .value(70.0)
                                .build(),
                        )
                        .build(),
                ),
            )
            .build()
    }

    fn chip_examples(&self) -> WidgetNode<GalleryMessage> {
        let removable = if self.chip_visible {
            row()
                .child(
                    mobile_chip("Rust · 原生")
                        .key("gallery_chip_removable")
                        .on_tap(GalleryMessage::MobileChipTap)
                        .on_dismiss(GalleryMessage::MobileChipDismiss),
                )
                .build()
        } else {
            label("Tag removed — restore it below")
        };
        column()
            .gap(8.0)
            .child(row().child(mobile_chip("Static tag").key("gallery_chip_static")))
            .child(
                row().child(
                    mobile_chip("Filter · 篩選")
                        .key("gallery_chip_filter")
                        .selected(self.chip_selected)
                        .on_tap(GalleryMessage::MobileChipToggle),
                ),
            )
            .child(removable)
            .child(
                row().child(
                    button("gallery_chip_restore", "Restore tag")
                        .on_click(GalleryMessage::MobileChipRestore),
                ),
            )
            .child(label(format!("Chip action: {}", self.chip_action)))
            .build()
    }

    fn sheet_handle_examples(&self) -> WidgetNode<GalleryMessage> {
        column()
            .key("gallery_sheet_handles")
            .gap(12.0)
            .child(
                card()
                    .key("gallery_sheet_preview")
                    .w(Length::px(320.0))
                    .padding(16.0)
                    .gap(12.0)
                    .child(
                        row()
                            .child(row().flex_1())
                            .child(mobile_sheet_handle().key("gallery_handle_default"))
                            .child(row().flex_1()),
                    )
                    .child(label("Options · 選項"))
                    .child(label("Drag indicator · 拖曳提示")),
            )
            .child(
                row()
                    .gap(12.0)
                    .items_center()
                    .child(label("Custom 48 × 4"))
                    .child(
                        mobile_sheet_handle()
                            .key("gallery_handle_custom")
                            .width(48.0),
                    ),
            )
            .build()
    }

    fn mobile_page(&self) -> WidgetNode<GalleryMessage> {
        let status = match self.last_mobile_press {
            Some(MobileButtonSize::Sm) => "Last action: Small button",
            Some(MobileButtonSize::Md) => "Last action: Medium button",
            Some(MobileButtonSize::Lg) => "Last action: Large button",
            None => "Last action: none — activate a button to verify message dispatch",
        };

        column()
            .key("mobile_page")
            .gap(20.0)
            .padding(24.0)
            .child(label_with_size("Mobile", 24.0))
            .child(separator())
            .child(label(
                "Full-width mobile controls reuse semantic theme states and accessible touch heights.",
            ))
            .child(self.page_section("Swipe Actions — reveal then choose", self.swipe_examples()))
            .child(self.page_section("Snackbar — timed bottom message", self.snackbar_examples()))
            .child(self.page_section("Floating Action Buttons — mini, normal, extended", self.fab_examples()))
            .child(self.page_section("Mobile Sheet Handles", self.sheet_handle_examples()))
            .child(self.page_section("Mobile Actions — normal, destructive and disabled", self.action_examples()))
            .child(self.page_section("Action Sheet — typed selection", self.action_sheet_examples()))
            .child(self.page_section("Image Gallery — two columns", action_examples::image_gallery_example()))
            .child(self.page_section(
                "Mobile List Items — content and navigation", self.list_item_examples(),
            ))
            .child(self.page_section(
                "Mobile Notifications — content and lifetime", self.notification_examples(),
            ))
            .child(self.page_section(
                "Mobile Banners — status and actions", self.banner_examples(),
            ))
            .child(self.page_section(
                "Mobile Avatars — initials and placeholder",
                column().gap(8.0)
                    .child(row().gap(16.0)
                        .child(mobile_avatar("AB").key("gallery_avatar_sm").size(MobileAvatarSize::Sm))
                        .child(mobile_avatar("陳").key("gallery_avatar_md"))
                        .child(mobile_avatar("UI").key("gallery_avatar_lg").size(MobileAvatarSize::Lg))
                        .child(mobile_avatar("").key("gallery_avatar_placeholder")))
                    .child(label("Small · 32 px / Medium · 40 px / Large · 56 px / Empty placeholder"))
                    .build(),
            ))
            .child(self.page_section("Mobile Chips — tags and actions", self.chip_examples()))
            .child(self.page_section(
                "Mobile Search — edit, submit and clear",
                column()
                    .gap(8.0)
                    .child(mobile_search("Search · 搜尋")
                        .key("gallery_search")
                        .value(&self.search.input.text)
                        .on_input(GalleryMessage::MobileSearchEdited)
                        .on_submit(GalleryMessage::MobileSearchSubmit)
                        .on_clear(GalleryMessage::MobileSearchClear))
                    .child(label("Tab to focus; type a query, Enter to search; Tab to Search / Clear."))
                    .child(acmeui_widgets::label_builder(format!("Last search: {}", self.search.submitted))
                        .wrap(acmeui_widgets::LabelWrap::Character)
                        .build())
                    .build(),
            ))
            .child(self.page_section(
                "Mobile Loader — rotation and reduced motion",
                column()
                    .gap(12.0)
                    .child(button("spinner_motion", if self.spinner.reduced_motion { "Reduced motion: on" } else { "Reduced motion: off" })
                        .on_click(GalleryMessage::ToggleReducedMotion))
                    .child(mobile_loader()
                        .key("gallery_loader_indicator")
                        .animation(self.spinner.elapsed, self.spinner.reduced_motion))
                    .child(mobile_loader()
                        .key("gallery_loader_message")
                        .animation(self.spinner.elapsed, self.spinner.reduced_motion)
                        .message("Loading · 載入中…"))
                    .child(column()
                        .width(240.0)
                        .child(mobile_loader()
                            .key("gallery_loader_long")
                            .animation(self.spinner.elapsed, self.spinner.reduced_motion)
                            .message("Loading the next page. Please wait while the request finishes. 正在準備資料，請稍候。")))
                    .build(),
            ))
            .child(self.page_section(
                "Mobile Progress — empty, partial, complete",
                column()
                    .gap(12.0)
                    .child(mobile_progress(0.0, 10.0)
                        .key("gallery_progress_empty"))
                    .child(mobile_progress(self.mobile_value as f32, 10.0)
                        .key("gallery_progress_quantity")
                        .label("Quantity · 數量 — adjust with the stepper below"))
                    .child(mobile_progress(10.0, 10.0)
                        .key("gallery_progress_complete")
                        .label("Complete"))
                    .build(),
            ))
            .child(self.page_section(
                "Mobile Card — content and variants",
                column()
                    .gap(12.0)
                    .child(mobile_card("Title only")
                        .key("gallery_card_title"))
                    .child(mobile_card("Outlined card")
                        .key("gallery_card_outlined")
                        .subtitle("Title and subtitle, without media")
                        .elevated(false))
                    .child(mobile_card("Card with media")
                        .key("gallery_card_media")
                        .subtitle("Optional content appears above the title")
                        .media(row()
                            .key("gallery_card_media_slot")
                            .height(80.0)
                            .bg_muted()
                            .child(label("Media slot · 媒體內容"))
                            .build()))
                    .build(),
            ))
            .child(self.page_section(
                "Interactive mobile controls",
                column()
                    .gap(12.0)
                    .child(mobile_toggle("Wi-Fi")
                        .key("gallery_mobile_toggle")
                        .checked(self.mobile_checked)
                        .on_toggle(GalleryMessage::MobileToggle))
                    .child(label("Quantity · 0–10, step 2"))
                    .child(mobile_stepper(self.mobile_value)
                        .key("gallery_mobile_stepper")
                        .min(0).max(10).step(2)
                        .on_change(GalleryMessage::MobileValue))
                    .child(mobile_segmented(vec!["Day", "Week", "Month"])
                        .key("gallery_mobile_segmented")
                        .selected_index(self.mobile_selected)
                        .on_select(GalleryMessage::MobileSelected))
                    .build(),
            ))
            .child(self.page_section(
                "Mobile Button — sizes",
                column()
                    .gap(12.0)
                    .child(WidgetNode::from(
                        mobile_button("mobile_sm", "Small · 36 px")
                            .size(MobileButtonSize::Sm)
                            .on_press(GalleryMessage::MobilePressed(MobileButtonSize::Sm)),
                    ))
                    .child(WidgetNode::from(
                        mobile_button("mobile_md", "Medium · 44 px")
                            .size(MobileButtonSize::Md)
                            .on_press(GalleryMessage::MobilePressed(MobileButtonSize::Md)),
                    ))
                    .child(WidgetNode::from(
                        mobile_button("mobile_lg", "Large · 52 px")
                            .size(MobileButtonSize::Lg)
                            .on_press(GalleryMessage::MobilePressed(MobileButtonSize::Lg)),
                    ))
                    .build(),
            ))
            .child(self.page_section(
                "States",
                column()
                    .gap(12.0)
                    .child(label(status))
                    .child(WidgetNode::from(
                        mobile_button("mobile_disabled", "Disabled")
                            .size(MobileButtonSize::Md)
                            .disabled(true)
                            .on_press(GalleryMessage::MobilePressed(MobileButtonSize::Md)),
                    ))
                    .build(),
            ))
            .child(self.page_section(
                "Mobile Navigation & Carousel (P4)",
                column()
                    .key("gallery_mobile_p4_section")
                    .gap(12.0)
                    .child(
                        mobile_tab_bar::<GalleryMessage>(vec!["Feed", "Explore", "Saved"])
                            .key("gallery_mobile_tab_bar")
                            .selected_index(self.mobile_tab_index)
                            .on_select(GalleryMessage::MobileTabSelect),
                    )
                    .child(
                        row()
                            .key("gallery_mobile_drawer_controls")
                            .gap(8.0)
                            .items_center()
                            .child(
                                button(
                                    "gallery_mobile_drawer_toggle",
                                    if self.mobile_drawer_open {
                                        "Close Mobile Drawer"
                                    } else {
                                        "Open Mobile Drawer"
                                    },
                                )
                                .on_click(GalleryMessage::MobileDrawerToggle),
                            )
                            .child(label(format!(
                                "Mobile drawer: {}",
                                if self.mobile_drawer_open {
                                    "open"
                                } else {
                                    "closed"
                                }
                            )))
                            .build(),
                    )
                    .child(
                        mobile_drawer::<GalleryMessage>("gallery_mobile_drawer")
                            .title("Navigation")
                            .open(self.mobile_drawer_open)
                            .side(MobileDrawerSide::Left)
                            .on_close(GalleryMessage::MobileDrawerClose)
                            .child(label("Quick mobile links")),
                    )
                    .child(
                        mobile_carousel::<GalleryMessage>("gallery_mobile_carousel")
                            .active_index(self.mobile_carousel_index)
                            .show_indicators(true)
                            .on_prev(GalleryMessage::MobileCarouselPrev)
                            .on_next(GalleryMessage::MobileCarouselNext)
                            .on_select(GalleryMessage::MobileCarouselSelect)
                            .item(
                                card()
                                    .key("gallery_mobile_slide_0")
                                    .padding(8.0)
                                    .child(label("Slide 1 · Overview"))
                                    .build(),
                            )
                            .item(
                                card()
                                    .key("gallery_mobile_slide_1")
                                    .padding(8.0)
                                    .child(label("Slide 2 · Metrics"))
                                    .build(),
                            )
                            .item(
                                card()
                                    .key("gallery_mobile_slide_2")
                                    .padding(8.0)
                                    .child(label("Slide 3 · Summary"))
                                    .build(),
                            ),
                    )
                    .build(),
            ))
            .child(self.page_section(
                "Catalog — mobile components (static previews)",
                foundations_catalog::catalog(
                    "mobile_catalog",
                    overlay_mobile_catalog::mobile_catalog_entries(),
                ),
            ))
            .build()
    }

    fn design_system_page(&self) -> WidgetNode<GalleryMessage> {
        column()
            .key("design_system_page")
            .gap(24.0)
            .padding(24.0)
            .child(label_with_size("Design System", 24.0))
            .child(separator())
            .child(
                self.page_section(
                    "Theme packs",
                    column()
                        .gap(8.0)
                        .child(self.theme_pack_swatches())
                        .child(
                            row()
                                .gap(8.0)
                                .child(
                                    button("apply_high_contrast", "Apply High Contrast Theme")
                                        .on_click(GalleryMessage::SelectHighContrast),
                                )
                                .child(
                                    button("cycle_theme_pack", "Next Theme Pack")
                                        .on_click(GalleryMessage::CycleTheme),
                                )
                                .build(),
                        )
                        .build(),
                ),
            )
            .child(label("All semantic design tokens defined by the V2 theme."))
            .child(label("Full sizing: 240 x 96 box, 12 px padding"))
            .child(self.full_sizing_example())
            // ── Color Palette ────────────────────────────────────────────
            .child(
                self.page_section(
                    "Color Palette",
                    column()
                        .gap(16.0)
                        .child(label_with_size("Base Surface Colors", 16.0))
                        .child(
                            row()
                                .gap(12.0)
                                .child(self.color_card(
                                    "Background",
                                    acmeui_widgets::style::ColorToken::Background,
                                ))
                                .child(self.color_card(
                                    "Surface",
                                    acmeui_widgets::style::ColorToken::Surface,
                                ))
                                .child(self.color_card(
                                    "Overlay",
                                    acmeui_widgets::style::ColorToken::SurfaceOverlay,
                                ))
                                .build(),
                        )
                        .child(label_with_size("Semantic Colors", 16.0))
                        .child(
                            row()
                                .gap(8.0)
                                .child(
                                    button("ds_primary", "Primary")
                                        .primary()
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("ds_secondary", "Secondary")
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("ds_ghost", "Ghost")
                                        .variant(ButtonVariant::Ghost)
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .child(
                                    button("ds_danger", "Danger")
                                        .variant(ButtonVariant::Danger)
                                        .on_click(GalleryMessage::DpiInfo),
                                )
                                .build(),
                        )
                        .child(label_with_size("Status Colors", 16.0))
                        .child(
                            row()
                                .gap(12.0)
                                .child(
                                    self.swatch(
                                        acmeui_widgets::style::ColorToken::Success,
                                        "Success",
                                    ),
                                )
                                .child(
                                    self.swatch(
                                        acmeui_widgets::style::ColorToken::Warning,
                                        "Warning",
                                    ),
                                )
                                .child(
                                    self.swatch(
                                        acmeui_widgets::style::ColorToken::Danger,
                                        "Danger",
                                    ),
                                )
                                .child(self.swatch(acmeui_widgets::style::ColorToken::Info, "Info"))
                                .build(),
                        )
                        .child(label_with_size("Utility Colors", 16.0))
                        .child(
                            row()
                                .gap(12.0)
                                .child(self.swatch(
                                    acmeui_widgets::style::ColorToken::MutedForeground,
                                    "Muted Fg",
                                ))
                                .child(
                                    self.swatch(
                                        acmeui_widgets::style::ColorToken::Border,
                                        "Border",
                                    ),
                                )
                                .child(self.swatch(acmeui_widgets::style::ColorToken::Ring, "Ring"))
                                .child(
                                    self.swatch(acmeui_widgets::style::ColorToken::Input, "Input"),
                                )
                                .build(),
                        )
                        .build(),
                ),
            )
            // ── Typography ──────────────────────────────────────────────
            .child(
                self.page_section(
                    "Typography Scale",
                    column()
                        .gap(8.0)
                        .child(
                            Styled::font_size(
                                acmeui_widgets::label_builder("Heading 1 (h1) — 28px  Page title"),
                                28.0,
                            )
                            .build(),
                        )
                        .child(label_with_size(
                            "Heading 2 (h2) — 22px  Section title",
                            22.0,
                        ))
                        .child(label_with_size("Heading 3 (h3) — 18px  Card title", 18.0))
                        .child(label_with_size("Heading 4 (h4) — 16px  Subsection", 16.0))
                        .child(label_with_size("Body — 14px  Default body text", 14.0))
                        .child(label_with_size("Body Small — 13px  Compact body", 13.0))
                        .child(label_with_size("Label — 13px  Form label", 13.0))
                        .child(label_with_size("Caption — 12px  Helper text, badges", 12.0))
                        .child(label_with_size("Small — 11px  Legal, timestamps", 11.0))
                        .child(font_family_example())
                        .build(),
                ),
            )
            // ── Spacing ─────────────────────────────────────────────────
            .child(
                self.page_section(
                    "Spacing Grid",
                    column()
                        .gap(8.0)
                        .child(label(
                            "The design system uses a 4px base grid. Common spacing tokens:",
                        ))
                        .child(self.spacing_demo("half ", 2))
                        .child(self.spacing_demo("px   ", 4))
                        .child(self.spacing_demo("px1  ", 6))
                        .child(self.spacing_demo("px2  ", 8))
                        .child(self.spacing_demo("px3  ", 12))
                        .child(self.spacing_demo("px4  ", 16))
                        .child(self.spacing_demo("px5  ", 20))
                        .child(self.spacing_demo("px6  ", 24))
                        .child(self.spacing_demo("px8  ", 32))
                        .child(self.spacing_demo("px10 ", 40))
                        .build(),
                ),
            )
            // ── Border Radius ───────────────────────────────────────────
            .child(
                self.page_section(
                    "Border Radius",
                    column()
                        .gap(8.0)
                        .child(label("Corner radii for surfaces and components:"))
                        .child(label("none — 0px    Sharp elements"))
                        .child(label("sm   — 4px    Inputs, data-view cards"))
                        .child(label("md   — 6px    Buttons, default components"))
                        .child(label("lg   — 8px    Cards, dialogs"))
                        .child(label("xl   — 12px   Modals, large surfaces"))
                        .child(label("full — 999px  Badges, pills, avatars"))
                        .build(),
                ),
            )
            // ── Shadow / Elevation ──────────────────────────────────────
            .child(
                self.page_section(
                    "Shadow / Elevation",
                    column()
                        .gap(8.0)
                        .child(label("sm   0 1px  2px  rgba(0,0,0,0.04)  Subtle cards"))
                        .child(label("md   0 4px  12px rgba(0,0,0,0.06)  Popovers, menus"))
                        .child(label("lg   0 8px  24px rgba(0,0,0,0.08)  Dialogs, modals"))
                        .child(label(
                            "xl   0 16px 48px rgba(0,0,0,0.10)  Notifications, tooltips",
                        ))
                        .build(),
                ),
            )
            .child(self.page_section(
                "Catalog — native platform adaptation and templates",
                native_catalog::native_catalog(),
            ))
            .build()
    }

    fn full_sizing_example(&self) -> WidgetNode<GalleryMessage> {
        row()
            .key("full_sizing_parent")
            .w(Length::px(240.0))
            .h(Length::px(96.0))
            .p(12.0)
            .bg_muted()
            .flex_shrink(0.0)
            .child(
                row()
                    .key("full_sizing_child")
                    .w_full()
                    .h_full()
                    .flex_shrink(0.0)
                    .bg_primary()
                    .rounded_lg()
                    .p(8.0)
                    .child(
                        acmeui_widgets::label_builder("w_full + h_full")
                            .text_color(acmeui_widgets::style::ColorToken::PrimaryForeground)
                            .build(),
                    )
                    .build(),
            )
            .build()
    }

    fn page_section(
        &self,
        title: &str,
        content: WidgetNode<GalleryMessage>,
    ) -> WidgetNode<GalleryMessage> {
        column()
            .gap(8.0)
            .child(label_with_size(title, 16.0))
            .child(separator())
            .child(content)
            .build()
    }

    // ── Helpers for Design System page ──────────────────────────────────

    /// A colour swatch: a 12 px chip filled with `token` beside its name.
    /// ROADMAP 231: a real chip and label. It was one label whose text,
    /// "\x01{name}|{display}", the Gallery painters split into a chip and a
    /// name; layout measured the whole text, so the gap after each swatch
    /// grew with its token name, and the accessible name was the raw text.
    fn swatch(
        &self,
        token: acmeui_widgets::style::ColorToken,
        display: &str,
    ) -> WidgetNode<GalleryMessage> {
        row()
            .gap(8.0)
            .items_center()
            .child(
                card()
                    .variant(CardVariant::Plain)
                    .bg(token)
                    .padding(0.0)
                    .border_radius(3.0)
                    .w(Length::px(SWATCH_SIZE))
                    .h(Length::px(SWATCH_SIZE))
                    .build(),
            )
            .child(label(display))
            .build()
    }

    /// Create a small card showing a base surface color.
    /// A swatch filled with a surface token. ROADMAP 200: it stood in a card
    /// variant for each colour, so "Elevated" showed the Interactive focus
    /// ring and "Surface" a shadow; the fill is now the named token.
    fn color_card(
        &self,
        label_text: &str,
        token: acmeui_widgets::style::ColorToken,
    ) -> WidgetNode<GalleryMessage> {
        card()
            .variant(CardVariant::Outlined)
            .bg(token)
            .padding(16.0)
            .child(label(label_text))
            .build()
    }

    /// A spacing token: its name and size beside a Primary bar `px` wide.
    /// ROADMAP 232: the bar is the real width. It was a run of `px` "━"
    /// characters in the label, which did not show the size and painted as
    /// missing-glyph boxes in fonts without the character.
    fn spacing_demo(&self, label_text: &str, px: u32) -> WidgetNode<GalleryMessage> {
        use acmeui_widgets::style::Styled;
        row()
            .gap(12.0)
            .items_center()
            .child(
                acmeui_widgets::label_builder(format!("{} {px}px", label_text.trim()))
                    .w(Length::px(SPACING_NAME_WIDTH))
                    .build(),
            )
            .child(
                card()
                    .variant(CardVariant::Plain)
                    .bg(acmeui_widgets::style::ColorToken::Primary)
                    .padding(0.0)
                    .border_radius(2.0)
                    .w(Length::px(px as f32))
                    .h(Length::px(8.0))
                    .build(),
            )
            .build()
    }

    fn reset_hover_press(&mut self) {
        self.pressed = None;
        self.hovered = None;
        self.click_detector.cancel();
    }

    fn sync_hit_layer(&mut self) {
        let fp = hit_layer_fingerprint(
            &self.button_info,
            self.scroll,
            self.viewport_clip,
            self.snackbar.bounds,
        );
        if fp != self.hit_layer_fingerprint {
            self.hit_layer = build_hit_layer(
                &self.button_info,
                &self.hit_nodes,
                self.scroll,
                self.viewport_clip,
                self.snackbar.bounds,
            );
            self.hit_layer_fingerprint = fp;
        }
    }

    fn hit(&self) -> Option<usize> {
        let point = Point::new(self.cursor.0, self.cursor.1);
        let fp = hit_layer_fingerprint(
            &self.button_info,
            self.scroll,
            self.viewport_clip,
            self.snackbar.bounds,
        );
        if fp == self.hit_layer_fingerprint {
            self.hit_layer.hit_test(point).map(|hit| hit.tag as usize)
        } else {
            build_hit_layer(
                &self.button_info,
                &self.hit_nodes,
                self.scroll,
                self.viewport_clip,
                self.snackbar.bounds,
            )
            .hit_test(point)
            .map(|hit| hit.tag as usize)
        }
    }

    fn activate(&mut self, index: usize) -> bool {
        let Some(hr) = self.button_info.get(index) else {
            return false;
        };
        self.dispatch_message(hr.message)
    }

    fn dispatch_message(&mut self, message: GalleryMessage) -> bool {
        self.reuse.invalidate();
        match message {
            GalleryMessage::ToggleTheme => {
                self.dark = !self.dark;
                save_theme_pref(&self.theme_pack, self.dark);
                true
            }
            GalleryMessage::CycleTheme => {
                self.cycle_theme();
                true
            }
            GalleryMessage::SelectHighContrast => {
                self.theme_pack = "high-contrast".to_string();
                save_theme_pref(&self.theme_pack, self.dark);
                true
            }
            GalleryMessage::SelectCategory(i) => {
                let changed = self.selected_category != i;
                self.selected_category = i;
                if changed {
                    self.scroll = 0.0;
                    self.reset_copy_feedback();
                    self.spinner.visible = false;
                    self.list_focus = None;
                    self.close_menus();
                    self.menu_preedit = false;
                    self.radio_cards.active = false;
                    self.segments.active = false;
                    self.checkbox_cards.active = false;
                    self.nav_menu.active = false;
                    self.side_nav.active = false;
                    self.sidenav.active = false;
                    self.search.leave();
                    self.name_field.leave();
                    self.url_field.leave();
                    self.swipe.cancel_pointer();
                    self.swipe.keyboard = false;
                }
                true
            }
            message @ (GalleryMessage::SwipeToggle
            | GalleryMessage::SwipeRestore
            | GalleryMessage::SwipeArchive
            | GalleryMessage::SwipeDelete) => self.dispatch_swipe(message),
            GalleryMessage::SnackbarShow(with_action) => {
                self.snackbar.show(std::time::Instant::now(), with_action);
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::SnackbarAction | GalleryMessage::SnackbarDismiss => {
                if !self.snackbar.visible {
                    return false;
                }
                if message == GalleryMessage::SnackbarAction && !self.snackbar.with_action {
                    return false;
                }
                self.snackbar
                    .close(if message == GalleryMessage::SnackbarAction {
                        "undone"
                    } else {
                        "dismissed"
                    });
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::CopySample => {
                self.copy_sample();
                true
            }
            GalleryMessage::CollapsibleToggle => {
                if self.collapsible_disabled {
                    return false;
                }
                self.collapsible_open = !self.collapsible_open;
                self.collapsible_toggles = self.collapsible_toggles.saturating_add(1);
                true
            }
            GalleryMessage::AccordionToggle(index) => {
                let Some(open) = self.accordion_open.get_mut(index) else {
                    return false;
                };
                *open = !*open;
                true
            }
            GalleryMessage::TagRemove(index) => {
                match self.tags_removed.get_mut(index) {
                    Some(removed) if !*removed => *removed = true,
                    _ => return false,
                }
                self.reset_hover_press();
                true
            }
            GalleryMessage::TabSelect(index) => {
                if index >= interaction_messages::TAB_NAMES.len() || index == self.tab_selected {
                    return false;
                }
                self.tab_selected = index;
                true
            }
            GalleryMessage::ColorSelect(index) => {
                if usize::from(index) >= interaction_messages::PICKER_SWATCHES.len()
                    || self.picked_color == Some(index)
                {
                    return false;
                }
                self.picked_color = Some(index);
                true
            }
            GalleryMessage::Value(message) => self.values.apply(message),
            GalleryMessage::TagsRestore => {
                if self.tags_removed == [false; 3] {
                    return false;
                }
                self.tags_removed = [false; 3];
                true
            }
            GalleryMessage::CollapsibleDisable => {
                self.collapsible_disabled = !self.collapsible_disabled;
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::AnchorNavigate(index) => {
                if index >= anchor::HREFS.len() {
                    return false;
                }
                self.anchor_selected = index;
                self.anchor_navigations = self.anchor_navigations.saturating_add(1);
                true
            }
            GalleryMessage::NotificationAction => {
                if !self.notification_visible {
                    return false;
                }
                self.notification_actions = self.notification_actions.saturating_add(1);
                true
            }
            GalleryMessage::NotificationClose => {
                if !self.notification_visible {
                    return false;
                }
                self.notification_visible = false;
                self.notification_deadline = None;
                self.notification_paused = None;
                self.notification_closes = self.notification_closes.saturating_add(1);
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::NotificationShow => {
                if self.notification_visible {
                    return false;
                }
                self.notification_visible = true;
                self.notification_paused = None;
                self.notification_deadline =
                    notification::desktop_notification_deadline(std::time::Instant::now());
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::FullscreenClose => {
                if !self.fullscreen_visible {
                    return false;
                }
                self.fullscreen_visible = false;
                self.fullscreen_closes = self.fullscreen_closes.saturating_add(1);
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::FullscreenShow => {
                if self.fullscreen_visible {
                    return false;
                }
                self.fullscreen_visible = true;
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::ModalClose => {
                if !self.modal_visible {
                    return false;
                }
                self.modal_visible = false;
                self.preview_hits = None;
                self.modal_closes = self.modal_closes.saturating_add(1);
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::ModalToggleBackdrop => {
                self.modal_dismissible = !self.modal_dismissible;
                self.reset_hover_press();
                true
            }
            GalleryMessage::ModalShow => {
                if self.modal_visible {
                    return false;
                }
                self.modal_visible = true;
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::ContextMenuMore if self.context_menu_open => self.toggle_more(),
            GalleryMessage::ContextMenuCopyPath if self.menu_focus.submenu.is_none() => false,
            GalleryMessage::ContextMenuCut
            | GalleryMessage::ContextMenuCopy
            | GalleryMessage::ContextMenuCopyPath
                if self.context_menu_open =>
            {
                if message == GalleryMessage::ContextMenuCut {
                    self.context_menu_cuts = self.context_menu_cuts.saturating_add(1);
                } else {
                    self.context_menu_copies = self.context_menu_copies.saturating_add(1);
                }
                self.close_menus();
                true
            }
            GalleryMessage::ContextMenuShow if !self.context_menu_open => {
                self.close_menus();
                self.context_menu_open = true;
                self.context_menu_position = (0., 0.);
                true
            }
            GalleryMessage::ContextMenuDismiss if self.context_menu_open => {
                self.close_menus();
                true
            }
            GalleryMessage::ContextMenuMore
            | GalleryMessage::ContextMenuCopyPath
            | GalleryMessage::ContextMenuCut
            | GalleryMessage::ContextMenuCopy
            | GalleryMessage::ContextMenuShow
            | GalleryMessage::ContextMenuDismiss => false,
            GalleryMessage::AboutClose => {
                if !self.about_visible {
                    return false;
                }
                self.about_visible = false;
                self.about_closes = self.about_closes.saturating_add(1);
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::AboutShow => {
                if self.about_visible {
                    return false;
                }
                self.about_visible = true;
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::SpeedDialToggle => {
                self.speed_dial.open = !self.speed_dial.open;
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::SpeedDialDirection => {
                use acmeui_ui::overlay::SpeedDialDirection;
                self.speed_dial.direction = match self.speed_dial.direction {
                    SpeedDialDirection::Up => SpeedDialDirection::Down,
                    SpeedDialDirection::Down => SpeedDialDirection::Left,
                    SpeedDialDirection::Left => SpeedDialDirection::Right,
                    SpeedDialDirection::Right => SpeedDialDirection::Up,
                };
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::RadioCardSelect(index) => self.radio_card_select(index),
            GalleryMessage::SegmentSelect(index) => self.select_segment(index),
            GalleryMessage::CheckboxCardToggle(index) => self.checkbox_card_toggle(index),
            GalleryMessage::NavMenuSelect(index) => self.nav_menu_select(index),
            GalleryMessage::SidebarSelect(index) => self.sidebar_select(index),
            GalleryMessage::SidenavSelect(index) => self.sidenav_select(index),
            GalleryMessage::SpeedDialAction(index) => {
                if !self.speed_dial.open || index > 1 {
                    return false;
                }
                self.speed_dial.last_action = Some(index);
                true
            }
            GalleryMessage::BottomNavigationSelect(index) => {
                if index >= 3 {
                    return false;
                }
                self.bottom_selected = index;
                true
            }
            GalleryMessage::HeaderSave => {
                self.header_saves = self.header_saves.saturating_add(1);
                true
            }
            GalleryMessage::HeaderReset => {
                self.header_saves = 0;
                true
            }
            GalleryMessage::HeaderToggleDescription => {
                self.header_description = !self.header_description;
                self.pressed = None;
                self.hovered = None;
                true
            }
            message @ (GalleryMessage::TourPrevious
            | GalleryMessage::TourNext
            | GalleryMessage::TourFinish
            | GalleryMessage::TourRestart) => {
                if !self.tour.apply(message) {
                    return false;
                }
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::FabPress(index) => {
                self.fab_status = match index {
                    0 => "mini",
                    1 => "normal",
                    2 => "create",
                    _ => "star",
                };
                true
            }
            GalleryMessage::ActionSheetPick(index) => {
                self.action_sheet_pick = Some(index);
                self.action_sheet_cancelled = false;
                true
            }
            GalleryMessage::MobileActionPress(destructive) => {
                self.action_status = if destructive {
                    "delete requested"
                } else {
                    "share requested"
                };
                true
            }
            GalleryMessage::MobileListItemTap(index) => {
                self.last_list_tap = Some(index);
                self.list_focus = Some(index);
                true
            }
            GalleryMessage::MobileListItemReverse => {
                self.list_reverse = !self.list_reverse;
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::MobileListItemDetails => {
                self.list_details = !self.list_details;
                self.pressed = None;
                self.hovered = None;
                true
            }
            GalleryMessage::MobileNotificationAction => {
                self.notification.status = "open requested";
                true
            }
            GalleryMessage::MobileNotificationDismiss => {
                self.notification.dismiss();
                true
            }
            GalleryMessage::MobileNotificationShow => {
                self.notification.show_timed(std::time::Instant::now());
                true
            }
            GalleryMessage::MobileBannerAction => {
                self.banner_action = "retry requested";
                true
            }
            GalleryMessage::MobileBannerDismiss => {
                self.banner_visible = false;
                self.banner_action = "dismissed";
                true
            }
            GalleryMessage::MobileBannerRestore => {
                self.banner_visible = true;
                self.banner_action = "restored";
                true
            }
            GalleryMessage::MobileChipToggle => {
                self.chip_selected = !self.chip_selected;
                self.chip_action = "filter toggled";
                true
            }
            GalleryMessage::MobileChipTap => {
                self.chip_action = "tag tapped";
                true
            }
            GalleryMessage::ButtonGroupSelect(index) => {
                self.button_group_selected = index;
                true
            }
            GalleryMessage::CommandBarAction(index) => {
                self.command_bar_last = Some(index);
                true
            }
            GalleryMessage::CarouselPrev => {
                let slides = browser_catalog::CAROUSEL_SLIDES.len();
                self.carousel_slide = (self.carousel_slide + slides - 1) % slides;
                true
            }
            GalleryMessage::CarouselNext => {
                self.carousel_slide =
                    (self.carousel_slide + 1) % browser_catalog::CAROUSEL_SLIDES.len();
                true
            }
            GalleryMessage::ZoomIn => {
                self.zoom_level = (self.zoom_level + 0.25).min(4.0);
                true
            }
            GalleryMessage::ZoomOut => {
                self.zoom_level = (self.zoom_level - 0.25).max(0.25);
                true
            }
            GalleryMessage::ActionSheetCancel => {
                self.action_sheet_pick = None;
                self.action_sheet_cancelled = true;
                true
            }
            GalleryMessage::MobileChipDismiss => {
                self.chip_visible = false;
                self.chip_action = "tag dismissed";
                true
            }
            GalleryMessage::MobileChipRestore => {
                self.chip_visible = true;
                self.chip_action = "tag restored";
                true
            }
            GalleryMessage::MobileSearchSubmit => self.search.submit(),
            GalleryMessage::MobileSearchClear => self.search.clear(),
            GalleryMessage::MobileSearchEdited => true,
            GalleryMessage::EditFieldChanged => true,
            GalleryMessage::UrlFieldOpen => self.url_field.submit(),
            GalleryMessage::DpiInfo => true,
            GalleryMessage::ToggleReducedMotion => {
                self.spinner.reduced_motion = !self.spinner.reduced_motion;
                true
            }
            GalleryMessage::MobilePressed(size) => {
                self.last_mobile_press = Some(size);
                true
            }
            GalleryMessage::MobileToggle(checked) => {
                self.mobile_checked = checked;
                true
            }
            GalleryMessage::MobileValue(value) => {
                self.mobile_value = value;
                true
            }
            GalleryMessage::MobileSelected(index) => {
                self.mobile_selected = index;
                true
            }
            GalleryMessage::LiveRegionAnnounce => {
                self.live_region_status = if self.live_region_status == "Ready" {
                    "Updated via LiveRegion"
                } else {
                    "Ready"
                };
                true
            }
            GalleryMessage::CalendarRangeToggle => {
                self.calendar_range = !self.calendar_range;
                self.reset_hover_press();
                true
            }
            GalleryMessage::DatePickerToggle => {
                self.date_picker_open = !self.date_picker_open;
                self.reset_hover_press();
                true
            }
            GalleryMessage::DatePickerSelectDate(date) => {
                self.date_selected = Some(date);
                true
            }
            GalleryMessage::DatePickerPrevMonth => {
                if self.date_month <= 1 {
                    self.date_year = self.date_year.saturating_sub(1).max(1);
                    self.date_month = 12;
                } else {
                    self.date_month -= 1;
                }
                true
            }
            GalleryMessage::DatePickerNextMonth => {
                if self.date_month >= 12 {
                    self.date_year = self.date_year.saturating_add(1);
                    self.date_month = 1;
                } else {
                    self.date_month += 1;
                }
                true
            }
            GalleryMessage::ComboboxToggle => {
                self.combobox_open = !self.combobox_open;
                self.reset_hover_press();
                true
            }
            GalleryMessage::ComboboxSelect(index) => {
                self.combobox_value = match index {
                    0 => "AcmeUI Native",
                    1 => "Rust WGPU",
                    _ => "Taffy Layout",
                };
                self.combobox_open = false;
                self.reset_hover_press();
                true
            }
            GalleryMessage::SliderMarkSelect(value) => {
                self.slider_value = (value as f32).clamp(0.0, 100.0);
                true
            }
            GalleryMessage::DropdownToggle => {
                let open = !self.dropdown_open;
                self.close_menus();
                self.dropdown_open = open;
                true
            }
            GalleryMessage::DropdownMore => self.dropdown_open && self.toggle_more(),
            GalleryMessage::DropdownSelect(_) if !self.dropdown_open => false,
            GalleryMessage::DropdownSelect(3) if self.menu_focus.submenu.is_none() => false,
            GalleryMessage::DropdownSelect(index) => {
                self.dropdown_status = match index {
                    0 => "New Item",
                    1 => "Export Scene",
                    2 => "Archive",
                    _ => "Duplicate",
                };
                self.close_menus();
                true
            }
            GalleryMessage::DrawerToggle => {
                self.drawer_open = !self.drawer_open;
                self.reset_hover_press();
                true
            }
            GalleryMessage::DrawerClose => {
                if !self.drawer_open {
                    return false;
                }
                self.drawer_open = false;
                self.reset_hover_press();
                true
            }
            GalleryMessage::MobileTabSelect(index) => {
                self.mobile_tab_index = index.min(2);
                true
            }
            GalleryMessage::MobileDrawerToggle => {
                self.mobile_drawer_open = !self.mobile_drawer_open;
                self.reset_hover_press();
                true
            }
            GalleryMessage::MobileDrawerClose => {
                if !self.mobile_drawer_open {
                    return false;
                }
                self.mobile_drawer_open = false;
                self.reset_hover_press();
                true
            }
            GalleryMessage::MobileCarouselPrev => {
                self.mobile_carousel_index = self.mobile_carousel_index.saturating_sub(1);
                self.reset_hover_press();
                true
            }
            GalleryMessage::MobileCarouselNext => {
                self.mobile_carousel_index = (self.mobile_carousel_index + 1).min(2);
                self.reset_hover_press();
                true
            }
            GalleryMessage::MobileCarouselSelect(index) => {
                self.mobile_carousel_index = index.min(2);
                self.reset_hover_press();
                true
            }
            GalleryMessage::CanvasPing => {
                self.canvas_pings += 1;
                true
            }
        }
    }
}

fn slider_mark_message(value: f32) -> GalleryMessage {
    GalleryMessage::SliderMarkSelect(value.round().clamp(0.0, 100.0) as u8)
}

fn combobox_option_message(value: String) -> GalleryMessage {
    match value.as_str() {
        "acme" => GalleryMessage::ComboboxSelect(0),
        "wgpu" => GalleryMessage::ComboboxSelect(1),
        _ => GalleryMessage::ComboboxSelect(2),
    }
}

impl Gallery {
    /// [`Application::background_tick`] at `now`.
    fn background_tick_at(&mut self, now: std::time::Instant) -> bool {
        self.reuse.invalidate();
        let notification_changed = self.notification.expire(now);
        let snackbar_changed = self.snackbar.expire(now);
        let held = self.notification_hold(now);
        let desktop_changed = self.expire_desktop_notification(now) || held;
        let spinner_changed = self.spinner.tick(now);
        if notification_changed || snackbar_changed || desktop_changed {
            // Removing a card changes hit indices while a pointer may be held.
            self.reset_hover_press();
            true
        } else {
            spinner_changed
        }
    }

    /// Route one platform event: the notification hover pause sees every
    /// pointer move, then the page demos and the shell.
    fn route_event(&mut self, event: PlatformEvent) -> bool {
        let now = std::time::Instant::now();
        // A swipe drag in progress can also end in a plain branch: a scroll
        // cancels it.
        let dragging = self.swipe.pointer.is_some();
        let paused = match &event {
            PlatformEvent::PointerMoved { x, y, .. } => {
                self.notification_hover(Some((*x, *y)), now)
            }
            PlatformEvent::PointerLeft { .. } | PlatformEvent::CursorLeft { .. } => {
                self.notification_hover(None, now)
            }
            // A key or press may have released assistive-technology focus.
            _ => self.notification_hold(now),
        };
        let changed = self.route_page_event(event);
        self.reuse.record(paused || dragging);
        changed || paused
    }

    /// Route one platform event to the page demos and the shell.
    fn route_page_event(&mut self, event: PlatformEvent) -> bool {
        if matches!(event, PlatformEvent::FocusChanged { gained: false, .. }) {
            // The release of a drag may go to another window.
            self.click_detector.cancel();
        }
        let overlay_pointer = match &event {
            PlatformEvent::PointerMoved { x, y, .. }
            | PlatformEvent::PointerButton { x, y, .. } => self.snackbar.covers(*x, *y),
            _ => false,
        };
        if overlay_pointer && matches!(event, PlatformEvent::PointerButton { pressed: true, .. }) {
            self.blur_edit_hosts();
            self.layout_keyboard_release();
            self.segments.active = false;
        }
        if self.selected_category == 2 && !overlay_pointer {
            // F6-F8 hand the keyboard to the card and segment hosts.
            if matches!(
                event,
                PlatformEvent::Key {
                    key: acmeui_platform::PlatformKey::Function(_),
                    pressed: true,
                    ..
                }
            ) || matches!(event, PlatformEvent::FocusChanged { gained: false, .. })
            {
                // Window blur also reaches the card hosts below.
                self.name_field.blur();
                self.url_field.blur();
            } else if let Some(changed) = (!(self.keyboard_cards_active()
                && matches!(event, PlatformEvent::Key { .. })))
            .then(|| self.edit_hosts_event(&event))
            .flatten()
            {
                // A press on a field also ends an active card host: each
                // releases the keyboard on a press outside it.
                return changed;
            }
            if let Some(changed) = self.segmented_control_event(&event) {
                return changed;
            }
            if let Some(changed) = self.inputs_keyboard_event(&event) {
                return changed;
            }
        }
        if self.selected_category == 4
            && !overlay_pointer
            && let Some(changed) = self.overlay_preview_event(&event)
        {
            return changed;
        }
        if self.selected_category == 3 && !overlay_pointer {
            if let Some(changed) = self.layout_page_event(&event) {
                return changed;
            }
        }
        if self.selected_category == 7 && (!overlay_pointer || self.swipe.pointer.is_some()) {
            if let Some(changed) = self.swipe_event(&event) {
                return changed;
            }
        }
        if self.selected_category == 7 && !overlay_pointer {
            if let Some(changed) = self.list_item_event(&event) {
                return changed;
            }
            if let Some(changed) = self.edit_hosts_event(&event) {
                return changed;
            }
        }
        match event {
            PlatformEvent::PointerMoved { x, y, .. } => {
                self.cursor = (x, y);
                self.sync_hit_layer();
                let outcomes = self
                    .click_detector
                    .on_pointer_move(&self.hit_layer, Point::new(x, y));
                if let Some(changed) = self.slider_outcomes(&outcomes) {
                    return changed;
                }
                let next = self.hit();
                let changed = next != self.hovered;
                self.hovered = next;
                self.reuse.plain = Some(changed);
                changed
            }
            PlatformEvent::PointerButton {
                pressed, button, ..
            } => {
                self.sync_hit_layer();
                self.event_seq = self.event_seq.saturating_add(1);
                let pt = Point::new(self.cursor.0, self.cursor.1);
                let outcomes = self.click_detector.on_pointer_button(
                    &self.hit_layer,
                    button,
                    pressed,
                    pt,
                    self.event_seq as f64 * 0.25,
                );
                if pressed {
                    self.slider_outcomes(&outcomes);
                    self.pressed = self.hit();
                    true
                } else {
                    let prev_pressed = self.pressed.take();
                    let mut activated_idx = None;
                    for outcome in outcomes {
                        if let PointerOutcome::Clicked { id, .. } = outcome {
                            if let Some(hit_idx) = self
                                .hit_layer
                                .hit_test(pt)
                                .filter(|hit| hit.id == id)
                                .map(|hit| hit.tag as usize)
                            {
                                if prev_pressed == Some(hit_idx) {
                                    activated_idx = Some(hit_idx);
                                    break;
                                }
                            }
                        }
                    }
                    activated_idx.is_some_and(|i| self.activate(i))
                }
            }
            PlatformEvent::Scroll { delta_y, .. } => {
                self.scroll = (self.scroll - delta_y).clamp(0.0, self.max_scroll);
                self.sync_hit_layer();
                self.reuse.plain = Some(true);
                true
            }
            PlatformEvent::Resized { .. } => true,
            _ => false,
        }
    }
}

impl Application for Gallery {
    fn accessibility_enabled(&self) -> bool {
        true
    }

    fn accessibility_tree(&mut self, _window: WindowId) -> Option<accesskit::TreeUpdate> {
        self.accessibility_tree_update()
    }

    fn accessibility_action(
        &mut self,
        _window: WindowId,
        request: accesskit::ActionRequest,
    ) -> bool {
        self.reuse.invalidate();
        let changed = self.accessibility_request(&request);
        // Focus moving into or out of the notification pauses or resumes it.
        let held = self.notification_hold(std::time::Instant::now());
        changed || held
    }

    fn window_config(&self) -> WindowConfig {
        WindowConfig {
            title: "AcmeUI Gallery".into(),
            width: 1100.0,
            height: 700.0,
            ..WindowConfig::default()
        }
    }

    fn event(&mut self, event: PlatformEvent) -> bool {
        let released = self.accessibility.release_on_input(&event);
        if released {
            self.reuse.invalidate();
        }
        self.route_event(event) || released
    }

    fn ime_cursor_area(&self, _window: WindowId) -> Option<[f32; 4]> {
        self.edit_caret()
    }

    fn on_gpu_recovered(&mut self, _window: WindowId) {
        self.atlas.clear();
    }

    fn background_poll_interval(&self) -> Option<std::time::Duration> {
        self.notification
            .poll_interval()
            .into_iter()
            .chain(self.snackbar.poll_interval())
            .chain(
                self.notification_deadline
                    .map(|_| std::time::Duration::from_millis(100)),
            )
            .chain(self.spinner.poll_interval())
            .min()
    }

    fn background_tick(&mut self) -> bool {
        self.background_tick_at(std::time::Instant::now())
    }

    fn frame(&mut self, context: FrameContext) -> acmeui_core::Scene {
        let theme = self.current_theme();
        let inputs = self.frame_inputs(&context);
        let layout = match self.reuse.take(&inputs) {
            Some(layout) => {
                self.update_spinner_visibility(&layout, context.logical_height);
                layout
            }
            None => self.build_frame_layout(&context, &theme),
        };
        self.collect_frame_hit_regions(&layout);
        self.update_frame_scroll(&layout);
        self.update_frame_accessibility(&layout);
        self.update_frame_tour_spotlight(&layout);
        self.update_frame_notification_rect(&layout);

        let mut painter = Painter::with_clear(theme_color(theme.colors.background));
        self.paint_sidebar(&mut painter, &layout, &theme, context.scale_factor);
        self.paint_toolbar(&mut painter, &layout, &theme, context.scale_factor);
        self.paint_page_content(&mut painter, &layout, &theme, context.scale_factor);
        self.paint_overlay_preview(&mut painter, &layout, &context, &theme);
        self.paint_tour_spotlight(&mut painter, &theme);
        self.paint_accessibility_focus(&mut painter, &theme);

        let mut scene = painter.finish_checked().expect("valid gallery scene");
        self.paint_scene_overlays(&mut scene, &layout, &context, &theme);
        self.sync_hit_layer();
        self.reuse.keep(inputs, layout);
        scene
    }
}

// ── Layout IDs ───────────────────────────────────────────────────────────────

/// Use only a complete binding; a failed reconcile or partial binding keeps
/// the entire frame on the original sequential layout IDs.
fn layout_root(
    description: &WidgetNode<GalleryMessage>,
    binding: Option<&RetainedBinding<'_>>,
    context: &WidgetLayoutContext,
) -> LayoutNode {
    match binding {
        Some(binding) if binding.mismatches() == 0 => {
            description.to_layout_with_binding(binding, context)
        }
        _ => description.to_layout_with_context(NodeId::new(1), context),
    }
}

struct RetainedLayoutState {
    tree: RetainedTree,
    failure_logged: bool,
}

impl RetainedLayoutState {
    fn new() -> Self {
        Self {
            tree: RetainedTree::new(),
            failure_logged: false,
        }
    }

    fn log_failure(&mut self, reason: std::fmt::Arguments<'_>) {
        if !self.failure_logged {
            eprintln!("AcmeUI Gallery: {reason}; using sequential layout IDs");
            self.failure_logged = true;
        }
    }

    fn accept_binding(&mut self, mismatches: usize) -> bool {
        if mismatches == 0 {
            self.failure_logged = false;
            true
        } else {
            self.log_failure(format_args!("retained binding has {mismatches} mismatches"));
            false
        }
    }
}

#[cfg(test)]
fn retained_layout_root(
    description: &WidgetNode<GalleryMessage>,
    retained: &mut RetainedLayoutState,
    context: &WidgetLayoutContext,
) -> LayoutNode {
    retained_layout_root_bound(description, retained, context).0
}

/// `retained_layout_root` that also says whether the retained binding was
/// used; without it, IDs are assigned in tree order.
fn retained_layout_root_bound(
    description: &WidgetNode<GalleryMessage>,
    retained: &mut RetainedLayoutState,
    context: &WidgetLayoutContext,
) -> (LayoutNode, bool) {
    let roots = std::slice::from_ref(description);
    let binding = match retained.tree.reconcile_roots(&widget_to_views(roots)) {
        Ok(_) => {
            let binding = bind_retained(roots, &retained.tree);
            retained
                .accept_binding(binding.mismatches())
                .then_some(binding)
        }
        Err(error) => {
            retained.log_failure(format_args!("retained reconcile failed: {error:?}"));
            None
        }
    };
    (
        layout_root(description, binding.as_ref(), context),
        binding.is_some(),
    )
}

struct GalleryNodeIds {
    sidebar: NodeId,
    sidebar_label: NodeId,
    sidebar_buttons: Vec<NodeId>,
    toolbar: NodeId,
    toolbar_buttons: [NodeId; 3],
    scroll_view: NodeId,
}

fn extract_gallery_ids(root: &LayoutNode) -> GalleryNodeIds {
    let sb = &root.children[0];
    let ca = &root.children[1];
    let tb = &ca.children[0];
    GalleryNodeIds {
        sidebar: sb.id,
        sidebar_label: sb.children[0].id,
        sidebar_buttons: sb.children.iter().skip(2).map(|child| child.id).collect(),
        toolbar: tb.id,
        toolbar_buttons: [tb.children[0].id, tb.children[1].id, tb.children[2].id],
        scroll_view: ca.children[1].id,
    }
}

fn gallery_page_nodes<'a>(
    widget: &'a WidgetNode<GalleryMessage>,
    layout: &'a LayoutNode,
) -> Option<(&'a WidgetNode<GalleryMessage>, &'a LayoutNode)> {
    let widget_root = widget.children();
    let widget_content = widget_root.get(1)?;
    let widget_content_children = widget_content.children();
    let widget_scroll = widget_content_children.get(1)?;
    let widget_scroll_children = widget_scroll.children();
    let page_widget = widget_scroll_children.first()?;

    let page_layout = layout.children.get(1)?.children.get(1)?.children.first()?;
    Some((page_widget, page_layout))
}

// ── Styles ───────────────────────────────────────────────────────────────────

fn apply_gallery_styles(root: &mut LayoutNode, width: f32, height: f32) {
    root.style = LayoutStyle {
        kind: acmeui_layout::LayoutKind::Row,
        width: Length::px(width),
        height: Length::px(height),
        gap: 0.0,
        ..Default::default()
    };

    let sb = &mut root.children[0];
    sb.style = LayoutStyle {
        kind: acmeui_layout::LayoutKind::Column,
        width: Length::px(SIDEBAR_WIDTH),
        height: Length::px(height),
        gap: 4.0,
        padding: acmeui_layout::Edges {
            left: 12.0,
            right: 12.0,
            top: 16.0,
            bottom: 16.0,
        },
        ..Default::default()
    };
    for button in sb.children.iter_mut().skip(2) {
        button.style.width = Length::px(SIDEBAR_WIDTH - 24.0);
        button.style.height = Length::px(38.0);
    }

    let cw = (width - SIDEBAR_WIDTH).max(400.0);
    let ca = &mut root.children[1];
    ca.style = LayoutStyle {
        kind: acmeui_layout::LayoutKind::Column,
        width: Length::px(cw),
        height: Length::px(height),
        gap: 0.0,
        ..Default::default()
    };

    let tb = &mut ca.children[0];
    tb.style = LayoutStyle {
        kind: acmeui_layout::LayoutKind::Row,
        width: Length::px(cw),
        height: Length::px(TOOLBAR_HEIGHT),
        gap: 8.0,
        padding: acmeui_layout::Edges {
            left: 12.0,
            right: 12.0,
            top: 6.0,
            bottom: 6.0,
        },
        ..Default::default()
    };
    for btn in &mut tb.children {
        btn.style.width = Length::px(110.0);
        btn.style.height = Length::px(28.0);
    }

    let sh = (height - TOOLBAR_HEIGHT).max(100.0);
    let sv = &mut ca.children[1];
    sv.style = LayoutStyle {
        kind: acmeui_layout::LayoutKind::Column,
        width: Length::px(cw),
        height: Length::px(sh),
        overflow: Overflow::Scroll,
        flex_grow: 1.0,
        ..Default::default()
    };
    if let Some(content) = sv.children.first_mut() {
        content.style.width = Length::px(cw);
    }
}

// ── Content Render ───────────────────────────────────────────────────────────

/// RAII clip scope that guarantees `PopClip` is balanced with `PushClip`.
struct SceneClipGuard<'a, 'b> {
    painter: &'a mut Painter<'b>,
}

impl<'a, 'b> SceneClipGuard<'a, 'b> {
    fn push(painter: &'a mut Painter<'b>, clip_rect: Rect<acmeui_core::Logical>) -> Self {
        painter.scene_mut().push(DrawCommand::PushClip(clip_rect));
        Self { painter }
    }

    fn painter(&mut self) -> &mut Painter<'b> {
        self.painter
    }
}

impl Drop for SceneClipGuard<'_, '_> {
    fn drop(&mut self) {
        self.painter.scene_mut().push(DrawCommand::PopClip);
    }
}

/// Default Card border width: the Interactive variant (keyboard-owner frame,
/// focused card) is drawn 2px so the ring colour reads as a focus indicator.
/// A card's default border width. ROADMAP 193: Plain and Muted cards have
/// no border, as in the SDK painter; every card had one.
fn card_default_border_width(variant: CardVariant) -> f32 {
    match variant {
        CardVariant::Interactive => 2.0,
        CardVariant::Plain | CardVariant::Muted => 0.0,
        _ => 1.0,
    }
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn render_content(
    frame: &mut Frame,
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
    snapshot: &acmeui_layout::LayoutSnapshot,
    theme: &Theme,
    scale: f32,
    scroll_y: f32,
    clip: [f32; 4],
    btn_idx: &mut usize,
    hovered: Option<usize>,
    pressed: Option<usize>,
    fonts: &mut FontSystem,
    atlas: &mut GlyphAtlas,
) {
    let colors = theme.colors;
    let row_index = collapsible::row_action(widget).and_then(|_| {
        snapshot.get(layout.id).map(|_| {
            let index = *btn_idx;
            *btn_idx += 1;
            index
        })
    });
    // Styled rows and stacks include switch tracks, card media and avatars.
    if let WidgetNode::Row(container) | WidgetNode::Stack(container) = widget {
        if let (Some(background), Some(rect)) =
            (container.style.background, snapshot.get(layout.id))
        {
            let fill = match row_index {
                Some(index) if pressed == Some(index) => {
                    if background == acmeui_widgets::style::ColorToken::DangerSoft {
                        colors.danger_soft
                    } else {
                        colors.ghost_pressed
                    }
                }
                Some(index) if hovered == Some(index) => {
                    if background == acmeui_widgets::style::ColorToken::DangerSoft {
                        colors.danger_soft
                    } else {
                        colors.ghost_hover
                    }
                }
                _ => background.resolve(theme),
            };
            frame.clipped_quads.push(ClippedQuad {
                quad: quad_rect(
                    [rect.x, rect.y - scroll_y, rect.width, rect.height],
                    fill,
                    container.style.border_radius.unwrap_or(0.0),
                    0.0,
                    fill,
                ),
                clip,
            });
        }
    }
    match widget {
        WidgetNode::Label(l) => {
            if let Some(rect) = snapshot.get(layout.id) {
                let fs = l
                    .style
                    .font_size
                    .or(l.font_size)
                    .unwrap_or(theme.typography.body);
                let y_text = rect.y - scroll_y;
                let text_color = l.text_color_in(theme);

                let display_text = l.text.as_str();
                // Wrapped text must use the same content width as layout.
                // Keep the existing inset for unwrapped labels and swatches.
                let wrap = match l.wrap {
                    acmeui_widgets::LabelWrap::None => acmeui_text::TextWrap::None,
                    acmeui_widgets::LabelWrap::Word => acmeui_text::TextWrap::WordOrGlyph,
                    acmeui_widgets::LabelWrap::Character => acmeui_text::TextWrap::Glyph,
                };
                let wrapped = l.wrap != acmeui_widgets::LabelWrap::None;
                let alignment = layout.style.text_align.or(l.style.text_align);
                let truncated = l.style.truncate == Some(true) && !wrapped;
                let mut text_x = rect.x;
                let style = TextStyle {
                    font_size: fs,
                    line_height: l
                        .style
                        .line_height
                        .or(l.line_height)
                        .unwrap_or(fs * theme.typography.line_height),
                    ..TextStyle::default()
                };
                let available = (rect.width - (text_x - rect.x)).max(0.0);
                let shaped = if truncated {
                    fonts.shape_with_ellipsis(display_text, &style, available, scale)
                } else {
                    fonts.shape(
                        display_text,
                        &style,
                        TextConstraints {
                            max_width: wrapped.then_some(available),
                            wrap,
                        },
                        scale,
                    )
                };
                text_x += acmeui_widgets::label_align_offset(
                    alignment.unwrap_or_default(),
                    available,
                    shaped.width,
                );
                let text_clip = if alignment.is_some() || truncated {
                    intersect_clip([rect.x, y_text, rect.width, rect.height], clip)
                } else {
                    clip
                };
                // ROADMAP 130: underline and strikethrough, one line per
                // visual line, in the text colour.
                for (start, end, baseline) in shaped.line_extents() {
                    if let Some(line) =
                        l.decoration
                            .line_rect(text_x + start, text_x + end, y_text + baseline, fs)
                    {
                        frame.clipped_quads.push(ClippedQuad {
                            quad: quad_rect(line, text_color, 0.0, 0.0, text_color),
                            clip: text_clip,
                        });
                    }
                }
                // Prepared glyph offsets are relative to the first baseline;
                // the layout rectangle supplies the top of the label instead.
                frame.text.push(TextRun {
                    prepared: fonts.prepare(&shaped, atlas),
                    origin: [text_x, y_text + shaped.baseline],
                    color: rgba(text_color),
                    clip: Some(text_clip),
                });
            }
        }
        WidgetNode::Button(btn) => {
            if let Some(rect) = snapshot.get(layout.id) {
                let y = rect.y - scroll_y;
                let st = button_state_for_render(btn, btn_idx, hovered, pressed);
                let resolved = btn.resolve_style(theme, st);
                frame.clipped_quads.push(ClippedQuad {
                    quad: quad_rect(
                        [rect.x, y, rect.width, rect.height],
                        resolved.background,
                        btn.style.border_radius.unwrap_or(theme.radii.md),
                        btn.resolved_border_width(),
                        resolved.border,
                    ),
                    clip,
                });
                let shaped = fonts.shape(
                    &btn.label,
                    &TextStyle {
                        font_size: theme.typography.label,
                        line_height: theme.typography.label * theme.typography.line_height,
                        ..TextStyle::default()
                    },
                    TextConstraints {
                        max_width: None,
                        wrap: acmeui_text::TextWrap::None,
                    },
                    scale,
                );
                frame.text.push(TextRun {
                    prepared: fonts.prepare(&shaped, atlas),
                    origin: [
                        btn.content_layout(
                            [rect.x, y, rect.width, rect.height],
                            shaped.width,
                            theme.typography.label,
                        )
                        .label_x,
                        y + (rect.height - shaped.height).max(0.0) / 2.0 + shaped.baseline,
                    ],
                    color: rgba(resolved.foreground),
                    clip: Some(intersect_clip([rect.x, y, rect.width, rect.height], clip)),
                });
            }
        }
        WidgetNode::Separator(_) => {
            if let Some(rect) = snapshot.get(layout.id) {
                let y = rect.y - scroll_y;
                frame.clipped_quads.push(ClippedQuad {
                    quad: quad_rect(
                        [rect.x, y, rect.width, 1.0],
                        colors.border,
                        0.0,
                        0.0,
                        colors.border,
                    ),
                    clip,
                });
            }
        }
        // Card: paint as colored container
        WidgetNode::Card(c) => {
            if let Some(rect) = snapshot.get(layout.id) {
                let y = rect.y - scroll_y;
                // Use explicit background_color when set, otherwise derive from variant
                // A theme token (`Styled::bg`) follows the active theme, then a fixed colour.
                let (bg, border) = if let Some(custom_bg) = c
                    .style
                    .background
                    .map(|token| token.resolve(theme))
                    .or(c.background_color)
                {
                    (custom_bg, colors.border)
                } else {
                    match c.variant {
                        CardVariant::Elevated => (colors.surface, colors.border),
                        // ROADMAP 214: as the SDK painter (it was `background`).
                        CardVariant::Outlined => (colors.surface, colors.border),
                        CardVariant::Interactive => (colors.surface, colors.ring),
                        // ROADMAP 193: as the SDK painter.
                        CardVariant::Muted => (colors.muted, colors.border),
                        _ => (colors.surface, colors.border),
                    }
                };
                // ROADMAP 214: the SDK painter's default, `radii.md` (it was `sm`).
                let radius = c.border_radius.unwrap_or(theme.radii.md);
                if c.variant == CardVariant::Elevated {
                    paint_card_shadow(
                        frame,
                        [rect.x, y, rect.width, rect.height],
                        radius,
                        theme.shadows.sm,
                        clip,
                    );
                }
                frame.clipped_quads.push(ClippedQuad {
                    quad: quad_rect(
                        [rect.x, y, rect.width, rect.height],
                        bg,
                        radius,
                        c.style
                            .border_width
                            .unwrap_or(card_default_border_width(c.variant)),
                        border,
                    ),
                    clip,
                });
            }
            // Recursively render children
            let wc = widget.children();
            for (w, l) in wc.iter().zip(layout.children.iter()) {
                render_content(
                    frame, w, l, snapshot, theme, scale, scroll_y, clip, btn_idx, hovered, pressed,
                    fonts, atlas,
                );
            }
        }
        WidgetNode::Tooltip(t) => {
            render_content(
                frame, &t.child, layout, snapshot, theme, scale, scroll_y, clip, btn_idx, hovered,
                pressed, fonts, atlas,
            );
        }
        WidgetNode::Popover(p) => {
            render_content(
                frame,
                &p.children[0],
                layout,
                snapshot,
                theme,
                scale,
                scroll_y,
                clip,
                btn_idx,
                hovered,
                pressed,
                fonts,
                atlas,
            );
        }
        _ => {
            let wc = widget.children();
            for (w, l) in wc.iter().zip(layout.children.iter()) {
                render_content(
                    frame, w, l, snapshot, theme, scale, scroll_y, clip, btn_idx, hovered, pressed,
                    fonts, atlas,
                );
            }
        }
    }
}

fn button_state_for_render(
    button: &acmeui_widgets::Button<GalleryMessage>,
    interactive_index: &mut usize,
    hovered: Option<usize>,
    pressed: Option<usize>,
) -> ButtonState {
    let current = button.activate().map(|_| {
        let index = *interactive_index;
        *interactive_index += 1;
        index
    });
    ButtonState {
        hovered: current.is_some_and(|index| hovered == Some(index)),
        pressed: current.is_some_and(|index| pressed == Some(index)),
        focused: false,
    }
}

// ── Hit Region Collection ────────────────────────────────────────────────────

#[cfg(test)]
fn collect_hit_regions(
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
    snapshot: &acmeui_layout::LayoutSnapshot,
    scrolled: bool,
    result: &mut Vec<HitRegion>,
) {
    collect_hit_regions_with_nodes(widget, layout, snapshot, scrolled, result, None);
}

fn collect_hit_regions_with_nodes(
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
    snapshot: &acmeui_layout::LayoutSnapshot,
    scrolled: bool,
    result: &mut Vec<HitRegion>,
    mut nodes: Option<&mut Vec<NodeId>>,
) {
    if let Some(message) = collapsible::row_action(widget) {
        if let Some(rect) = snapshot.get(layout.id) {
            result.push(HitRegion {
                rect: [rect.x, rect.y, rect.width, rect.height],
                message,
                scrolled,
            });
            if let Some(nodes) = nodes.as_deref_mut() {
                nodes.push(layout.id);
            }
        }
    }
    match widget {
        WidgetNode::Button(btn) => {
            if let Some(msg) = btn.activate() {
                if let Some(rect) = snapshot.get(layout.id) {
                    result.push(HitRegion {
                        rect: [rect.x, rect.y, rect.width, rect.height],
                        message: *msg,
                        scrolled,
                    });
                    if let Some(nodes) = nodes.as_deref_mut() {
                        nodes.push(layout.id);
                    }
                }
            }
        }
        WidgetNode::Canvas(c) => {
            if let Some(message) = value_inputs::canvas_action(c) {
                if let Some(rect) = snapshot.get(layout.id) {
                    if rect.width > 0.0 && rect.height > 0.0 {
                        result.push(HitRegion {
                            rect: [rect.x, rect.y, rect.width, rect.height],
                            message,
                            scrolled,
                        });
                        if let Some(nodes) = nodes.as_deref_mut() {
                            nodes.push(layout.id);
                        }
                    }
                }
            }
        }
        WidgetNode::ScrollView(_) => {
            let wc = widget.children();
            for (w, l) in wc.iter().zip(layout.children.iter()) {
                collect_hit_regions_with_nodes(w, l, snapshot, true, result, nodes.as_deref_mut());
            }
        }
        WidgetNode::Tooltip(t) => {
            collect_hit_regions_with_nodes(&t.child, layout, snapshot, scrolled, result, nodes);
        }
        WidgetNode::Popover(p) => {
            collect_hit_regions_with_nodes(
                &p.children[0],
                layout,
                snapshot,
                scrolled,
                result,
                nodes,
            );
        }
        _ => {
            let wc = widget.children();
            for (w, l) in wc.iter().zip(layout.children.iter()) {
                collect_hit_regions_with_nodes(
                    w,
                    l,
                    snapshot,
                    scrolled,
                    result,
                    nodes.as_deref_mut(),
                );
            }
        }
    }
}

fn hit_layer_fingerprint(
    regions: &[HitRegion],
    scroll: f32,
    viewport_clip: [f32; 4],
    snackbar_bounds: Option<[f32; 4]>,
) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    regions.len().hash(&mut hasher);
    scroll.to_bits().hash(&mut hasher);
    for v in viewport_clip {
        v.to_bits().hash(&mut hasher);
    }
    if let Some(sb) = snackbar_bounds {
        1u8.hash(&mut hasher);
        for v in sb {
            v.to_bits().hash(&mut hasher);
        }
    } else {
        0u8.hash(&mut hasher);
    }
    for hr in regions {
        for v in hr.rect {
            v.to_bits().hash(&mut hasher);
        }
        hr.scrolled.hash(&mut hasher);
    }
    hasher.finish()
}

fn build_hit_layer(
    regions: &[HitRegion],
    nodes: &[NodeId],
    scroll: f32,
    viewport_clip: [f32; 4],
    snackbar_bounds: Option<[f32; 4]>,
) -> HitTestLayer {
    let mut layer = HitTestLayer::new();
    let clip_rect = Rect::new(
        viewport_clip[0],
        viewport_clip[1],
        viewport_clip[2],
        viewport_clip[3],
    );
    let mut overlay_indices = Vec::new();
    let use_nodes = nodes.len() == regions.len();
    for (idx, hr) in regions.iter().enumerate() {
        if snackbar::is_overlay_action(hr.message) {
            overlay_indices.push(idx);
            continue;
        }
        let id = if use_nodes {
            nodes[idx]
        } else {
            NodeId::new(100_000_000 + idx as u64)
        };
        let spec = HitRegionSpec::rect(
            id,
            Rect::new(hr.rect[0], hr.rect[1], hr.rect[2], hr.rect[3]),
        )
        .cursor(CursorHint::Pointer)
        .tag(idx as u64);
        if hr.scrolled {
            layer.with_scroll_viewport(clip_rect, 0.0, scroll, |layer| {
                layer.push_region(spec);
            });
        } else {
            layer.push_region(spec);
        }
    }
    if let Some(sb) = snackbar_bounds {
        layer.push_scrim(
            NodeId::new(u64::MAX - 1),
            Rect::new(sb[0], sb[1], sb[2], sb[3]),
            HitZLayer::Overlay,
            false,
        );
    }
    if !overlay_indices.is_empty() {
        layer.with_z_layer(HitZLayer::Overlay, |layer| {
            for idx in overlay_indices {
                let hr = &regions[idx];
                let id = if use_nodes {
                    nodes[idx]
                } else {
                    NodeId::new(100_000_000 + idx as u64)
                };
                layer.push_region(
                    HitRegionSpec::rect(
                        id,
                        Rect::new(hr.rect[0], hr.rect[1], hr.rect[2], hr.rect[3]),
                    )
                    .cursor(CursorHint::Pointer)
                    .tag(idx as u64),
                );
            }
        });
    }
    layer
}

// ── Render Helpers ───────────────────────────────────────────────────────────

fn intersect_clip(rect: [f32; 4], clip: [f32; 4]) -> [f32; 4] {
    let x = rect[0].max(clip[0]);
    let y = rect[1].max(clip[1]);
    [
        x,
        y,
        ((rect[0] + rect[2]).min(clip[0] + clip[2]) - x).max(0.0),
        ((rect[1] + rect[3]).min(clip[1] + clip[3]) - y).max(0.0),
    ]
}

#[cfg(test)]
mod intrinsic_label_tests {
    use super::*;

    #[test]
    fn styled_font_size_changes_shaped_label_width_and_minimum_height() {
        let text = "Styled label";
        let normal = acmeui_widgets::label_builder::<()>(text)
            .font_size(14.0)
            .build();
        let large = Styled::font_size(
            acmeui_widgets::label_builder::<()>(text).font_size(14.0),
            28.0,
        )
        .build();
        let context = WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 21.0,
            label_font_size: 13.0,
            control_height: 36.0,
            scale_factor: 1.0,
        };
        let mut fonts = acmeui_text::FontSystem::new();
        let expected = acmeui_layout::measure_text(
            text,
            &mut fonts,
            &acmeui_text::TextStyle {
                font_size: 28.0,
                line_height: context.body_line_height,
                ..Default::default()
            },
            1.0,
            None,
        );
        let id = NodeId::new(1);
        let mut engine = acmeui_layout::LayoutEngine::new();
        let normal_snapshot = engine
            .compute_with_text(&normal.to_layout(id), (400.0, 100.0), &mut fonts, 1.0)
            .unwrap();
        let natural_width = normal_snapshot.get(id).unwrap().width;
        assert!(natural_width > 0.0);

        for layout in [
            large.to_layout(id),
            large.to_layout_with_context(id, &context),
        ] {
            let snapshot = engine
                .compute_with_text(&layout, (400.0, 100.0), &mut fonts, 1.0)
                .unwrap();
            let bounds = snapshot.get(id).unwrap();
            assert!((bounds.width - expected.width).abs() <= 1.0);
            assert!(bounds.width > natural_width);
            assert_eq!(bounds.height, 42.0);
        }
    }

    #[test]
    fn row_preserves_intrinsic_cjk_label_unless_truncation_is_enabled() {
        let mut fonts = FontSystem::new();
        let text = "很長的說明文字，用來測試標籤的固有寬度";
        let context = WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 21.0,
            label_font_size: 13.0,
            control_height: 36.0,
            scale_factor: 1.0,
        };
        let natural = fonts
            .shape(
                text,
                &TextStyle {
                    font_size: 14.0,
                    ..TextStyle::default()
                },
                TextConstraints::default(),
                1.0,
            )
            .width;
        assert!(natural > 30.0);
        for (width, truncate, expected) in [
            (natural.ceil() + 100.0, false, natural),
            (130.0, false, natural),
            (130.0, true, 30.0),
        ] {
            let layout = row::<()>()
                .width(width)
                .child(
                    acmeui_widgets::label_builder(text)
                        .truncate(truncate)
                        .build(),
                )
                .child(
                    acmeui_widgets::text_input("field")
                        .w(Length::px(100.0))
                        .build(),
                )
                .build()
                .to_layout_with_context(NodeId::new(1), &context);
            let snapshot = LayoutEngine::new()
                .compute_with_text(&layout, (width, 80.0), &mut fonts, 1.0)
                .unwrap();
            let label = snapshot.get(layout.children[0].id).unwrap();
            let input = snapshot.get(layout.children[1].id).unwrap();
            assert!(
                (label.width - expected).abs() < 1.0,
                "{label:?}, expected {expected}"
            );
            assert_eq!(input.x, label.width);
        }
    }
}

/// The width of a spacing token's name, so the bars line up (ROADMAP 232).
const SPACING_NAME_WIDTH: f32 = 96.0;

/// A colour swatch chip's side, in pixels (ROADMAP 231).
const SWATCH_SIZE: f32 = 12.0;

const FONT_FAMILY_SAMPLE: &str = "版本 QBoss 0.1.0";

fn font_family_example() -> WidgetNode<GalleryMessage> {
    row()
        .gap(8.0)
        .child(label(FONT_FAMILY_SAMPLE))
        .child(acmeui_widgets::text_input("font-family-sample").w(Length::px(100.0)))
        .build()
}

fn paint_card_shadow_painter(
    painter: &mut Painter<'_>,
    rect: [f32; 4],
    radius: f32,
    shadow: acmeui_theme::ShadowDef,
) {
    for layer in (1..=4).rev() {
        let spread = shadow.spread + shadow.blur * layer as f32 / 8.0;
        let mut color = shadow.color;
        color.alpha /= 4.0;
        painter.rect(
            Rect::new(
                rect[0] + shadow.offset_x - spread,
                rect[1] + shadow.offset_y - spread,
                rect[2] + 2.0 * spread,
                rect[3] + 2.0 * spread,
            ),
            RectStyle::solid(theme_color(color)).radius(radius + spread),
        );
    }
}

/// Marker painted for the selected category so selection is not conveyed by
/// colour alone (WCAG 1.4.1). Painted as its own text run in a fixed gutter at
/// the button's left edge; the label text never moves and hit rects come from
/// layout.
const CATEGORY_MARKER: &str = "▸";
const CATEGORY_MARKER_GUTTER: f32 = 8.0;
/// Label inset from the button's left edge: past the marker gutter and glyph.
const CATEGORY_LABEL_INSET: f32 = 24.0;

fn build_text_primitive(
    fonts: &mut FontSystem,
    atlas: &mut GlyphAtlas,
    text: &str,
    geometry: ([f32; 2], f32),
    color: ThemeColor,
    scale: f32,
    line_height_ratio: f32,
) -> TextPrimitive {
    let (origin, size) = geometry;
    let style = TextStyle {
        font_size: size,
        line_height: size * line_height_ratio,
        ..TextStyle::default()
    };
    let layout = fonts.shape(text, &style, TextConstraints::default(), scale);
    let prepared = fonts.prepare(&layout, atlas);
    text_primitive_from_prepared(origin, theme_color(color), prepared)
}

fn text_primitive_from_prepared(
    origin: [f32; 2],
    color: Color,
    prepared: PreparedText,
) -> TextPrimitive {
    let glyphs = prepared
        .glyphs
        .iter()
        .map(|glyph| GlyphDraw {
            x: glyph.x as f32,
            y: glyph.y as f32,
            width: glyph.width as f32,
            height: glyph.height as f32,
            atlas_x: glyph.atlas_x,
            atlas_y: glyph.atlas_y,
            atlas_page: glyph.atlas_page,
            format: match glyph.format {
                acmeui_text::AtlasFormat::Alpha8 => GlyphFormat::Alpha8,
                acmeui_text::AtlasFormat::Rgba8 => GlyphFormat::Rgba8,
            },
        })
        .collect();
    let uploads = prepared
        .uploads
        .iter()
        .map(|region| AtlasUpload {
            page: region.page,
            origin: [region.x, region.y],
            size: [region.width, region.height],
            format: match region.format {
                acmeui_text::AtlasFormat::Alpha8 => GlyphFormat::Alpha8,
                acmeui_text::AtlasFormat::Rgba8 => GlyphFormat::Rgba8,
            },
            pixels: region.pixels.clone(),
        })
        .collect();
    TextPrimitive {
        origin: Point::new(origin[0], origin[1]),
        color,
        glyphs,
        uploads,
    }
}

/// A bounded layered approximation, using the theme's elevation token. This
/// Gallery path emits ordinary clipped quads; it is not a renderer blur effect.
#[cfg(test)]
fn paint_card_shadow(
    frame: &mut Frame,
    rect: [f32; 4],
    radius: f32,
    shadow: acmeui_theme::ShadowDef,
    clip: [f32; 4],
) {
    for layer in (1..=4).rev() {
        let spread = shadow.spread + shadow.blur * layer as f32 / 8.0;
        let mut color = shadow.color;
        color.alpha /= 4.0;
        frame.clipped_quads.push(ClippedQuad {
            quad: quad_rect(
                [
                    rect[0] + shadow.offset_x - spread,
                    rect[1] + shadow.offset_y - spread,
                    rect[2] + 2.0 * spread,
                    rect[3] + 2.0 * spread,
                ],
                color,
                radius + spread,
                0.0,
                color,
            ),
            clip,
        });
    }
}

#[cfg(test)]
fn rgba(color: ThemeColor) -> [f32; 4] {
    [color.red, color.green, color.blue, color.alpha]
}

#[cfg(test)]
fn quad_rect(
    rect: [f32; 4],
    fill: ThemeColor,
    radius: f32,
    border_width: f32,
    border_color: ThemeColor,
) -> Quad {
    Quad {
        rect,
        color: rgba(fill),
        radius,
        border_width,
        border_color: rgba(border_color),
    }
}

#[cfg(test)]
mod accessibility_tests;
#[cfg(test)]
mod retained_tests;

#[cfg(test)]
mod mobile_card_tests;

mod browser_catalog;
#[cfg(test)]
mod component_inventory_tests;
mod desktop_catalog;
mod foundations_catalog;
#[cfg(test)]
mod foundations_catalog_tests;
mod inputs_catalog;
mod inputs_catalog_more;
mod layout_catalog;
mod native_catalog;
mod overlay_mobile_catalog;
mod primitives_catalog;
#[cfg(test)]
mod qr_code_tests;
#[cfg(test)]
mod shell_contrast_tests;
#[cfg(test)]
mod theme_token_text_tests;

#[cfg(test)]
mod mobile_progress_tests;

#[cfg(test)]
mod mobile_loader_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn layout_context() -> WidgetLayoutContext {
        WidgetLayoutContext {
            body_font_size: 14.0,
            body_line_height: 20.0,
            label_font_size: 13.0,
            control_height: 36.0,
            scale_factor: 1.0,
        }
    }

    #[test]
    fn layout_page_keeps_nested_scroll_overflow_inside_its_viewport() {
        let page = Gallery::new().layout_page();
        let layout = page.to_layout_with_context(NodeId::new(1), &layout_context());
        let snapshot = LayoutEngine::new()
            .compute(&layout, (640.0, 480.0))
            .unwrap();
        let mut pending = vec![(&page, &layout)];
        let outer = loop {
            let (widget, node) = pending.pop().expect("missing nested ScrollView demo");
            if widget
                .key()
                .is_some_and(|key| key.as_str() == "nested_scroll_outer")
            {
                break node;
            }
            pending.extend(widget.children().iter().zip(&node.children));
        };

        let outer_metrics = snapshot.scroll_metrics(outer.id).unwrap();
        let inner_metrics = snapshot.scroll_metrics(outer.children[1].id).unwrap();
        assert_eq!(outer_metrics.viewport_height, 120.0);
        assert_eq!(inner_metrics.viewport_height, 100.0);
        assert!(inner_metrics.content_height > inner_metrics.viewport_height);
        assert_eq!(outer_metrics.content_height, 136.0);
    }

    #[test]
    fn sidebar_ids_follow_category_catalog() {
        let gallery = Gallery::new();
        let description = gallery.description();
        let root = description.to_layout_with_context(NodeId::new(1), &layout_context());
        let ids = extract_gallery_ids(&root);
        let (page_widget, page_layout) = gallery_page_nodes(&description, &root).unwrap();

        assert_eq!(ids.sidebar_buttons.len(), CATEGORIES.len());
        assert_eq!(gallery.selected_category, CATEGORIES.len() - 1);
        assert!(matches!(page_widget, WidgetNode::Column(_)));
        assert_eq!(page_layout.id, root.children[1].children[1].children[0].id);
    }

    #[test]
    fn disabled_button_renders_without_consuming_hit_index() {
        let WidgetNode::Button(disabled) = WidgetNode::from(
            mobile_button("disabled", "Disabled")
                .disabled(true)
                .on_press(GalleryMessage::DpiInfo),
        ) else {
            panic!("expected Button");
        };
        let mut index = 11;

        let state = button_state_for_render(&disabled, &mut index, Some(11), Some(11));

        assert_eq!(state, ButtonState::default());
        assert_eq!(index, 11);
    }

    #[test]
    fn interactive_button_consumes_hit_index() {
        let WidgetNode::Button(enabled) =
            WidgetNode::from(mobile_button("enabled", "Enabled").on_press(GalleryMessage::DpiInfo))
        else {
            panic!("expected Button");
        };
        let mut index = 11;

        let state = button_state_for_render(&enabled, &mut index, Some(11), None);

        assert!(state.hovered);
        assert!(!state.pressed);
        assert_eq!(index, 12);
    }

    fn mobile_hits(gallery: &Gallery) -> Vec<HitRegion> {
        let widget = gallery.mobile_page();
        let layout = widget.to_layout_with_context(NodeId::new(1), &layout_context());
        let snapshot = LayoutEngine::new()
            .compute(&layout, (900.0, 1600.0))
            .unwrap();
        let mut hits = Vec::new();
        collect_hit_regions(&widget, &layout, &snapshot, false, &mut hits);
        hits
    }

    #[test]
    fn mobile_controls_dispatch_and_rebuild_their_state() {
        let mut gallery = Gallery::new();
        for message in [
            GalleryMessage::MobileToggle(true),
            GalleryMessage::MobileValue(4),
            GalleryMessage::MobileSelected(2),
        ] {
            gallery.button_info = mobile_hits(&gallery);
            let index = gallery
                .button_info
                .iter()
                .position(|hit| hit.message == message)
                .expect("mobile control has a laid-out hit area");
            let [x, y, w, h] = gallery.button_info[index].rect;
            assert!(h >= 44.0);
            gallery.cursor = (x + w / 2.0, y + h / 2.0);
            assert_eq!(gallery.hit(), Some(index));
            assert!(gallery.activate(index));
        }
        assert!(gallery.mobile_checked);
        assert_eq!(gallery.mobile_value, 4);
        assert_eq!(gallery.mobile_selected, 2);
        let hits = mobile_hits(&gallery);
        assert!(
            hits.iter()
                .any(|h| h.message == GalleryMessage::MobileToggle(false))
        );
        assert!(
            hits.iter()
                .any(|h| h.message == GalleryMessage::MobileValue(6))
        );
    }

    #[test]
    fn mobile_stepper_limits_do_not_leave_ghost_hit_indices() {
        let mut gallery = Gallery::new();
        let full_hit_count = mobile_hits(&gallery).len();
        for value in [0, 10] {
            gallery.mobile_value = value;
            let hits = mobile_hits(&gallery);
            let values: Vec<i64> = hits
                .iter()
                .filter_map(|hit| match hit.message {
                    GalleryMessage::MobileValue(value) => Some(value),
                    _ => None,
                })
                .collect();
            assert_eq!(values, if value == 0 { vec![2] } else { vec![8] });
            assert_eq!(hits.len() + 1, full_hit_count);
        }
    }

    #[test]
    fn mobile_toggle_frame_contains_themed_track_and_thumb() {
        let mut gallery = Gallery::new();
        for dark in [false, true] {
            gallery.dark = dark;
            let theme = gallery.current_theme();
            for checked in [false, true] {
                let widget =
                    WidgetNode::from(mobile_toggle::<GalleryMessage>("Wi-Fi").checked(checked));
                let layout = widget.to_layout_with_context(NodeId::new(1), &layout_context());
                let snapshot = LayoutEngine::new()
                    .compute(&layout, (400.0, 100.0))
                    .unwrap();
                let mut frame = Frame::default();
                render_content(
                    &mut frame,
                    &widget,
                    &layout,
                    &snapshot,
                    &theme,
                    1.0,
                    0.0,
                    [0.0, 0.0, 400.0, 100.0],
                    &mut 0,
                    None,
                    None,
                    &mut gallery.fonts,
                    &mut gallery.atlas,
                );
                let track = frame
                    .clipped_quads
                    .iter()
                    .map(|q| &q.quad)
                    .find(|q| q.rect[2..] == [52.0, 32.0])
                    .expect("switch track must be painted, not just laid out");
                let thumb = frame
                    .clipped_quads
                    .iter()
                    .map(|q| &q.quad)
                    .find(|q| q.rect[2..] == [24.0, 24.0])
                    .expect("switch thumb must be painted");
                assert_eq!(
                    track.color,
                    rgba(if checked {
                        theme.colors.primary
                    } else {
                        theme.colors.muted
                    })
                );
                assert_eq!(thumb.color, rgba(theme.colors.surface));
                assert_eq!(
                    thumb.rect[0] - track.rect[0],
                    if checked { 24.0 } else { 4.0 }
                );
            }
        }
    }

    #[test]
    fn mobile_toggle_paint_keeps_the_scroll_view_clip() {
        let mut gallery = Gallery::new();
        let widget = WidgetNode::from(mobile_toggle::<GalleryMessage>("Wi-Fi"));
        let layout = widget.to_layout_with_context(NodeId::new(1), &layout_context());
        let snapshot = LayoutEngine::new()
            .compute(&layout, (400.0, 100.0))
            .unwrap();
        let theme = gallery.current_theme();
        for scroll in [12.0, 100.0] {
            let mut frame = Frame::default();
            let clip = [0.0, 10.0, 400.0, 50.0];
            render_content(
                &mut frame,
                &widget,
                &layout,
                &snapshot,
                &theme,
                1.0,
                scroll,
                clip,
                &mut 0,
                None,
                None,
                &mut gallery.fonts,
                &mut gallery.atlas,
            );
            assert_eq!(
                frame.clipped_quads.len(),
                3,
                "host, track and thumb need a clip even when fully scrolled out"
            );
            assert!(frame.clipped_quads.iter().all(|q| q.clip == clip));
            assert!(
                !frame
                    .quads
                    .iter()
                    .any(|q| q.rect[2..] == [52.0, 32.0] || q.rect[2..] == [24.0, 24.0])
            );
        }
    }

    fn pointer_click_message(g: &mut Gallery, width: f32, height: f32, message: GalleryMessage) {
        g.frame(FrameContext {
            window: WindowId(1),
            logical_width: width,
            logical_height: height,
            scale_factor: 1.0,
        });
        let hr = g
            .button_info
            .iter()
            .find(|h| h.message == message)
            .expect("expected target hit region");
        if hr.scrolled {
            g.scroll = (hr.rect[1] - 120.0).clamp(0.0, g.max_scroll);
            g.frame(FrameContext {
                window: WindowId(1),
                logical_width: width,
                logical_height: height,
                scale_factor: 1.0,
            });
        }
        let hr = g
            .button_info
            .iter()
            .find(|h| h.message == message)
            .expect("expected target hit region after scroll");
        let y_off = if hr.scrolled { g.scroll } else { 0.0 };
        let (x, y) = (
            hr.rect[0] + hr.rect[2] / 2.0,
            hr.rect[1] + hr.rect[3] / 2.0 - y_off,
        );
        g.event(PlatformEvent::PointerMoved {
            window: WindowId(1),
            x,
            y,
        });
        assert!(g.event(PlatformEvent::PointerButton {
            window: WindowId(1),
            pressed: true,
            x,
            y,
            button: 0,
            pointer: 0,
            shift: false,
            ctrl: false,
            alt: false,
        }));
        assert!(g.event(PlatformEvent::PointerButton {
            window: WindowId(1),
            pressed: false,
            x,
            y,
            button: 0,
            pointer: 0,
            shift: false,
            ctrl: false,
            alt: false,
        }));
    }

    #[test]
    fn overlay_watermark_paints_active_muted_ink_at_configured_opacity() {
        let mut gallery = Gallery::new();
        gallery.selected_category = 4;
        gallery.theme_pack = "nord".into();
        let frame = || FrameContext {
            window: WindowId(1),
            logical_width: 960.,
            logical_height: 660.,
            scale_factor: 1.,
        };
        for dark in [false, true] {
            gallery.dark = dark;
            gallery.frame(frame());
            let (layout, snapshot) = gallery.last_frame_layout.as_ref().unwrap();
            let description = gallery.description();
            let (_, preview) =
                overlay_preview::find_preview_node(&description, layout, "watermark_preview")
                    .expect("Overlay watermark");
            let bounds = *snapshot.get(preview.id).unwrap();
            gallery.scroll = (bounds.y - 160.).clamp(0., gallery.max_scroll);
            let scene = gallery.frame(frame());
            let ink = theme_color(
                gallery
                    .current_theme()
                    .colors
                    .muted_foreground
                    .with_alpha(0.3),
            );
            assert!(scene.commands().iter().any(|cmd| matches!(cmd, DrawCommand::Text(text)
                if text.color == ink && !text.glyphs.is_empty()
                && (bounds.y-gallery.scroll..bounds.y+bounds.height-gallery.scroll).contains(&text.origin.y.get())
                && (bounds.x..bounds.x+bounds.width).contains(&text.origin.x.get())
            )));
        }
    }

    #[test]
    fn charts_gallery_paints_the_configured_pie_slice_inks() {
        let mut g = Gallery::new();
        g.selected_category = 6;
        let scene = g.frame(FrameContext {
            window: WindowId(1),
            logical_width: 1000.,
            logical_height: 2400.,
            scale_factor: 1.,
        });
        let (layout, snapshot) = g.last_frame_layout.as_ref().unwrap();
        let description = g.description();
        let (_, pie) =
            overlay_preview::find_preview_node(&description, layout, "demo_pie_chart").unwrap();
        let bounds = snapshot.get(pie.id).unwrap();
        // ROADMAP 155: the legend markers are drawn 10 px swatches in each
        // slice ink, not "■" text.
        for ink in [
            g.current_theme().colors.info,
            g.current_theme().colors.success,
        ] {
            assert!(
                scene
                    .commands()
                    .iter()
                    .any(|c| matches!(c, DrawCommand::Quad(q)
                if q.color == theme_color(ink)
                && q.rect.size.width.get() == 10.0 && q.rect.size.height.get() == 10.0
                && (bounds.y..bounds.y+bounds.height).contains(&q.rect.origin.y.get())
                && (bounds.x..bounds.x+bounds.width).contains(&q.rect.origin.x.get())))
            );
        }
    }

    /// ROADMAP 134: the Charts page's bar chart groups two named series by
    /// quarter, painting each series' bars in its palette colour inside the
    /// chart, and its accessible label summarises both.
    #[test]
    fn charts_gallery_bar_chart_draws_two_series_by_quarter() {
        let frame = || FrameContext {
            window: WindowId(1),
            logical_width: 960.,
            logical_height: 620.,
            scale_factor: 1.,
        };
        let mut g = Gallery::new();
        g.selected_category = 6;
        g.scroll = 0.;
        g.frame(frame());
        let description = g.description();
        let (layout, snapshot) = g.last_frame_layout.as_ref().unwrap();
        let (node, layout) =
            overlay_preview::find_preview_node(&description, layout, "demo_bar_chart")
                .expect("the bar chart");
        let WidgetNode::Canvas(canvas) = node else {
            panic!("the bar chart is a canvas")
        };
        assert_eq!(
            canvas.accessible_label.as_deref(),
            Some("Bar chart, 2 series over 4 categories: North 47 to 93; South 58 to 80")
        );
        // ROADMAP 138: the value range, the quarters and the legend are
        // decorative captions around the canvas.
        let page_layout = &g.last_frame_layout.as_ref().unwrap().0;
        let (chart, _) = overlay_preview::find_preview_node(&description, page_layout, "demo_bar")
            .expect("the decorated bar chart");
        fn captions(n: &WidgetNode<GalleryMessage>, out: &mut Vec<(String, bool)>) {
            if let WidgetNode::Label(l) = n {
                out.push((l.text.clone(), l.decorative));
            }
            for c in n.children() {
                captions(c, out);
            }
        }
        let mut texts = Vec::new();
        captions(chart, &mut texts);
        assert_eq!(
            texts.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>(),
            // ROADMAP 144: ticks every 20.
            [
                "100", "80", "60", "40", "20", "0", "Q1", "Q2", "Q3", "Q4", "North", "South"
            ]
        );
        assert!(texts.iter().all(|(_, decorative)| *decorative));
        let bounds = *snapshot.get(layout.id).unwrap();
        g.scroll = (bounds.y - 125.).clamp(0., g.max_scroll);
        let scene = g.frame(frame());
        let top = bounds.y - g.scroll;
        let colors = g.current_theme().colors;
        for ink in [colors.primary, colors.success] {
            let bars = scene
                .commands()
                .iter()
                .filter(|cmd| match cmd {
                    DrawCommand::Quad(q) => {
                        q.color == theme_color(ink)
                            && q.rect.origin.x.get() >= bounds.x
                            && q.rect.origin.x.get() + q.rect.size.width.get()
                                <= bounds.x + bounds.width
                            && q.rect.origin.y.get() >= top
                            && q.rect.origin.y.get() + q.rect.size.height.get()
                                <= top + bounds.height
                    }
                    _ => false,
                })
                .count();
            assert_eq!(bars, 4, "four bars per series");
        }
    }

    #[test]
    fn charts_gallery_paints_five_vector_charts_in_scrolled_light_and_dark_frames() {
        let frame = || FrameContext {
            window: WindowId(1),
            logical_width: 960.,
            logical_height: 620.,
            scale_factor: 1.,
        };
        let mut g = Gallery::new();
        g.selected_category = 6;
        for dark in [false, true] {
            g.dark = dark;
            let colors = g.current_theme().colors;
            for (key, ink) in [
                ("demo_area_chart", colors.primary.with_alpha(0.3)),
                ("demo_line_chart", colors.primary),
                // ROADMAP 134: the line chart's second series.
                ("demo_line_chart", colors.success),
                ("demo_pie_plot", colors.info),
                ("demo_donut_plot", colors.success),
                ("demo_scatter_scatter", colors.primary),
            ] {
                g.scroll = 0.;
                g.frame(frame());
                let description = g.description();
                let (layout, snapshot) = g.last_frame_layout.as_ref().unwrap();
                let (node, layout) =
                    overlay_preview::find_preview_node(&description, layout, key).expect(key);
                assert!(matches!(node, WidgetNode::Canvas(_)), "{key}");
                let bounds = *snapshot.get(layout.id).unwrap();
                g.scroll = (bounds.y - 125.).clamp(0., g.max_scroll);
                let scene = g.frame(frame());
                let top = bounds.y - g.scroll;
                assert!(
                    top >= 0. && top + bounds.height <= 620.,
                    "{key} should be visible"
                );
                let in_plot = |q: &acmeui_core::QuadPrimitive| {
                    q.rect.origin.x.get() >= bounds.x
                        && q.rect.origin.x.get() + q.rect.size.width.get()
                            <= bounds.x + bounds.width + 0.01
                        && q.rect.origin.y.get() >= top
                        && q.rect.origin.y.get() + q.rect.size.height.get()
                            <= top + bounds.height + 0.01
                };
                let painted = scene.commands().iter().any(|cmd| match cmd {
                    DrawCommand::Mesh { triangles, color } if key != "demo_scatter_scatter" => {
                        *color == theme_color(ink)
                            && !triangles.is_empty()
                            && triangles.iter().flatten().all(|p| {
                                p.x.get() >= bounds.x
                                    && p.x.get() <= bounds.x + bounds.width + 0.01
                                    && p.y.get() >= top
                                    && p.y.get() <= top + bounds.height + 0.01
                            })
                    }
                    DrawCommand::Quad(q) if key == "demo_scatter_scatter" => {
                        in_plot(q) && q.color == theme_color(ink)
                    }
                    _ => false,
                });
                assert!(painted, "{key} should paint its marks");
            }
        }
    }

    #[test]
    fn stage3_painter_emits_canvas_commands_for_charts_and_foundations() {
        let mut g = Gallery::new();
        // Charts page: BarChart, LineChart, Gauge, Sparkline all emit Canvas draw commands via Painter.
        g.selected_category = 6;
        let scene = g.frame(FrameContext {
            window: WindowId(1),
            logical_width: 1100.0,
            logical_height: 900.0,
            scale_factor: 1.0,
        });
        let charts_clips = scene
            .commands()
            .iter()
            .filter(|cmd| matches!(cmd, DrawCommand::PushClip(_)))
            .count();
        let charts_quads = scene
            .commands()
            .iter()
            .filter(|cmd| matches!(cmd, DrawCommand::Quad(_)))
            .count();
        assert!(
            charts_clips >= 5,
            "Charts page should push scroll clip + 4 Canvas with_clip scopes, got {charts_clips}"
        );
        assert!(charts_quads > 15);

        // Foundations page: ProgressRing and QRCode emit Canvas commands + live_region skips visible text.
        g.selected_category = 1;
        let foundations_scene = g.frame(FrameContext {
            window: WindowId(1),
            logical_width: 1100.0,
            logical_height: 900.0,
            scale_factor: 1.0,
        });
        let foundations_clips = foundations_scene
            .commands()
            .iter()
            .filter(|cmd| matches!(cmd, DrawCommand::PushClip(_)))
            .count();
        assert!(
            foundations_clips >= 3,
            "Foundations page should include ProgressRing + QRCode Canvas clips, got {foundations_clips}"
        );
    }

    #[test]
    fn stage3_high_contrast_theme_pack_selection_works() {
        let mut g = Gallery::new();
        g.theme_pack = "default".into();
        let default_primary = g.current_theme().colors.primary;

        g.selected_category = 0; // Design System
        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::SelectHighContrast);
        assert_eq!(g.theme_pack, "high-contrast");
        let hc_theme = g.current_theme();
        assert!(hc_theme.meets_wcag_aa());
        assert_ne!(hc_theme.colors.primary, default_primary);

        // CycleTheme reaches "high-contrast" across the pack list.
        g.theme_pack = "default".into();
        let mut visited = Vec::new();
        for _ in 0..=available_themes().len() {
            g.cycle_theme();
            visited.push(g.theme_pack.clone());
        }
        assert!(visited.iter().any(|p| p == "high-contrast"));
    }

    /// The picked date is a full date: browsing other months keeps it, and
    /// only its own month highlights the day.
    #[test]
    fn date_picker_keeps_the_picked_date_across_months() {
        fn primary_days(node: &WidgetNode<GalleryMessage>, out: &mut Vec<String>) {
            if let WidgetNode::Button(b) = node
                && b.key.as_str().starts_with("inputs_date_picker-d")
                && b.variant == ButtonVariant::Primary
            {
                out.push(b.label.clone());
            }
            for child in node.children() {
                primary_days(child, out);
            }
        }
        let highlighted = |g: &Gallery| {
            let mut days = Vec::new();
            primary_days(&g.inputs_page(), &mut days);
            days
        };
        let mut g = Gallery::new();
        g.selected_category = 2; // Inputs
        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::DatePickerToggle);
        let third = CalendarDate {
            year: 2026,
            month: 11,
            day: 3,
        };
        pointer_click_message(
            &mut g,
            1100.0,
            900.0,
            GalleryMessage::DatePickerSelectDate(third),
        );
        assert_eq!(g.date_selected, Some(third));
        assert_eq!(highlighted(&g), vec!["3".to_string()]);

        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::DatePickerNextMonth);
        assert_eq!((g.date_year, g.date_month), (2026, 12));
        assert_eq!(g.date_selected, Some(third), "browsing keeps the pick");
        assert!(highlighted(&g).is_empty(), "December highlights no day");

        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::DatePickerPrevMonth);
        assert_eq!(highlighted(&g), vec!["3".to_string()]);
    }

    #[test]
    fn stage3_hit_layer_routes_canvas_clicks_and_respects_scroll_and_scrim_clip() {
        let mut g = Gallery::new();

        // 1. Interactive Canvas click routing: Charts interactive Canvas + Drawer close.
        g.selected_category = 6; // Charts
        assert_eq!(g.canvas_pings, 0);
        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::CanvasPing);
        assert_eq!(g.canvas_pings, 1);

        g.selected_category = 4; // Overlay
        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::DrawerToggle);
        assert!(g.drawer_open);
        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::DrawerClose);
        assert!(!g.drawer_open);

        // 2. Inputs page interactive builders (DatePicker, Combobox, SliderMarks).
        g.selected_category = 2; // Inputs
        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::DatePickerToggle);
        assert!(g.date_picker_open);
        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::ComboboxToggle);
        assert!(g.combobox_open);
        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::SliderMarkSelect(75));
        assert!((g.slider_value - 75.0).abs() < f32::EPSILON);

        // 3. Mobile page P4 builders (MobileTabBar, MobileDrawer, MobileCarousel).
        g.selected_category = CATEGORIES.len() - 1;
        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::MobileTabSelect(2));
        assert_eq!(g.mobile_tab_index, 2);
        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::MobileCarouselNext);
        assert_eq!(g.mobile_carousel_index, 1);
        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::MobileDrawerToggle);
        assert!(g.mobile_drawer_open);
        pointer_click_message(&mut g, 1100.0, 900.0, GalleryMessage::MobileDrawerClose);
        assert!(!g.mobile_drawer_open);

        // 4. Scroll viewport clipping + snackbar scrim blocking via HitTestLayer.
        g.scroll = 0.0;
        g.frame(FrameContext {
            window: WindowId(1),
            logical_width: 1100.0,
            logical_height: 700.0,
            scale_factor: 1.0,
        });
        let offscreen_below = g
            .button_info
            .iter()
            .find(|h| h.scrolled && h.rect[1] > 760.0)
            .expect("mobile page has buttons below 760px");
        g.event(PlatformEvent::PointerMoved {
            window: WindowId(1),
            x: offscreen_below.rect[0] + 10.0,
            y: offscreen_below.rect[1] + 10.0,
        });
        assert_eq!(
            g.hit(),
            None,
            "HitTestLayer must reject scrolled targets below viewport clip"
        );

        // Trigger snackbar scrim and verify click-through under scrim bounds is blocked.
        g.snackbar.show(std::time::Instant::now(), true);
        g.frame(FrameContext {
            window: WindowId(1),
            logical_width: 1100.0,
            logical_height: 700.0,
            scale_factor: 1.0,
        });
        let sb = g.snackbar.bounds.expect("snackbar bounds painted");
        // Point near top-left edge inside snackbar card scrim (away from Action/Dismiss buttons).
        g.event(PlatformEvent::PointerMoved {
            window: WindowId(1),
            x: sb[0] + 4.0,
            y: sb[1] + 4.0,
        });
        assert_eq!(
            g.hit(),
            None,
            "snackbar scrim must block underlying page hits"
        );
    }
}

#[cfg(test)]
mod mobile_search_tests;

#[cfg(test)]
mod edit_fields_tests;

#[cfg(test)]
mod mobile_chip_tests;

#[cfg(test)]
mod mobile_avatar_tests;

#[cfg(test)]
mod mobile_banner_tests;

#[cfg(test)]
mod mobile_notification_tests;

#[cfg(test)]
mod mobile_list_item_tests;

#[cfg(test)]
mod mobile_action_tests;

#[cfg(test)]
mod mobile_sheet_handle_tests;

#[cfg(test)]
mod mobile_contract_tests;

#[cfg(test)]
mod fab_tests;

#[cfg(test)]
mod snackbar_tests;

#[cfg(test)]
mod swipe_actions_tests;

#[cfg(test)]
mod style_sizing_tests;

#[cfg(test)]
mod radio_cards_tests;

#[cfg(test)]
mod segmented_control_tests;

#[cfg(test)]
mod checkbox_cards_tests;

#[cfg(test)]
mod navigation_menu_tests;

#[cfg(test)]
mod button_alignment_tests;
#[cfg(test)]
mod card_paint_tests;
#[cfg(test)]
mod chart_legend_tests;
#[cfg(test)]
mod data_table_tests;
#[cfg(test)]
mod data_tree_tests;
#[cfg(test)]
mod row_alignment_tests;
#[cfg(test)]
mod scroll_clip_tests;
#[cfg(test)]
mod sidebar_tests;
#[cfg(test)]
mod surface_swatch_tests;

#[cfg(test)]
mod sidenav_tests;

#[cfg(test)]
mod speed_dial_tests;

#[cfg(test)]
mod about_dialog_tests;

#[cfg(test)]
mod bottom_navigation_tests;

#[cfg(test)]
mod page_header_tests;

#[cfg(test)]
mod tour_tests;

#[cfg(test)]
mod toolbar_tests;

#[cfg(test)]
mod fullscreen_tests;

#[cfg(test)]
mod modal_tests;

#[cfg(test)]
mod context_menu_tests;

#[cfg(test)]
mod anchor_tests;

#[cfg(test)]
mod collapsible_tests;

#[cfg(test)]
mod interaction_messages_tests;

#[cfg(test)]
mod value_inputs_tests;

#[cfg(test)]
mod copy_button_tests;
#[cfg(test)]
mod culling_tests;
#[cfg(test)]
mod frame_profile_tests;
#[cfg(test)]
mod frame_reuse_tests;
#[cfg(test)]
mod screenshot_golden_tests;

#[cfg(test)]
mod notification_tests;

/// The Foundations page's level-H QR value (ROADMAP 132).
const QR_CODE_H_VALUE: &str = "HTTPS://ACME-UI.NATIVE/H";
