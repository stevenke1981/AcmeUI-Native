//! Compiled checks for the code snippets in `docs/guides/MIGRATION.md`.
//!
//! One `m{NN}_` group per M-item. Each "after" snippet is copied from the guide
//! into a function here, so a snippet that stops compiling fails `cargo test`.
//! Identifiers that a snippet leaves free (for example `fonts` or `adapter`) are
//! declared by the surrounding function. Snippets labelled "before" describe the
//! removed API and are not compiled.
//!
//! Some M-items have no code snippet. Their tests pin the cited signature or
//! check the documented behaviour. M4 (benchmark CLI) and M10 (app-only changes)
//! have no library API and therefore no test here.

use acmeui_accessibility::{AccNodeId, AccessibilityAction, AccessibilityAdapter};
use acmeui_core::{DirtyFlags, NodeId, RetainedTree, Scene, ViewNode};
use acmeui_layout::{LayoutEngine, LayoutSnapshot, WidgetLayoutContext};
use acmeui_platform::{Application, FrameContext, PlatformError, PlatformEvent};
use acmeui_render_wgpu::batch::{RenderBatch, compile_scene};
use acmeui_text::{FontSystem, GlyphAtlas, TextConstraints, TextLayout, TextStyle};
use acmeui_textinput::TextInputState;
use acmeui_ui::prelude::{WidgetNode, button, card, label};
use acmeui_widgets::retained_binding::bind_retained;
use acmeui_widgets::view_bridge::widget_to_views;

// ---------------------------------------------------------------------------
// M1. PlatformError and run() (breaking)
// ---------------------------------------------------------------------------

/// Snippet "After" from M1, wrapped in a function. Not called: `run` opens a window.
#[allow(dead_code)]
fn m01_run_and_report(app: impl Application) {
    match acmeui_platform::run(app) {
        Ok(()) => {}
        Err(acmeui_platform::PlatformError::NoWindows { reasons }) => {
            eprintln!("no window could be opened: {}", reasons.join("; "));
            std::process::exit(1);
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}

#[test]
fn m01_platform_error_messages_match_the_guide() {
    let no_windows = PlatformError::NoWindows {
        reasons: vec!["first".into(), "second".into()],
    };
    assert_eq!(
        no_windows.to_string(),
        "no window could be created: first; second"
    );
    let renderer = PlatformError::Renderer("device lost".into());
    assert_eq!(
        renderer.to_string(),
        "unrecoverable renderer failure: device lost"
    );
}

// ---------------------------------------------------------------------------
// M2. Renderer selection through ACME_RENDER_BACKEND
// ---------------------------------------------------------------------------

#[test]
fn m02_render_backend_env_value_snippet() {
    use acmeui_platform::RenderBackendPreference;

    assert_eq!(
        RenderBackendPreference::from_env_value(Some(" GPU ")),
        Ok(RenderBackendPreference::Gpu)
    );
    // Other rules from the M2 parsing table.
    assert_eq!(
        RenderBackendPreference::from_env_value(None),
        Ok(RenderBackendPreference::Auto)
    );
    assert_eq!(
        RenderBackendPreference::from_env_value(Some("   ")),
        Ok(RenderBackendPreference::Auto)
    );
    assert_eq!(
        RenderBackendPreference::from_env_value(Some("CPU")),
        Ok(RenderBackendPreference::Cpu)
    );
    // from_env_value rejects unknown text with an error. The M2 table says the
    // result is Auto with a warning; that is true of from_env, not from_env_value.
    assert!(RenderBackendPreference::from_env_value(Some("cpuu")).is_err());
}

// ---------------------------------------------------------------------------
// M3. GlyphAtlas eviction moved to begin_frame (behaviour)
// ---------------------------------------------------------------------------

/// Stand-in for the per-frame text state that the M3 snippet runs in.
struct TextFrame {
    atlas: GlyphAtlas,
}

impl TextFrame {
    /// Snippet from M3, with the surrounding function signature.
    #[allow(unused_variables, clippy::let_and_return)]
    fn draw_text(&mut self, fonts: &mut FontSystem, layout: TextLayout) -> usize {
        self.atlas.begin_frame();
        let prepared = fonts.prepare(&layout, &mut self.atlas);

        // Counts glyphs that were dropped during this prepare call.
        let dropped = fonts.diagnostics().atlas_full_glyphs;
        dropped
    }
}

#[test]
fn m03_glyph_atlas_begin_frame_snippet_drops_nothing_in_a_roomy_atlas() {
    let mut frame = TextFrame {
        atlas: GlyphAtlas::new(2048, 2048),
    };
    let mut fonts = FontSystem::new();
    let style = TextStyle::default();
    let layout = fonts.shape("Hello", &style, TextConstraints::default(), 1.0);

    let dropped = frame.draw_text(&mut fonts, layout);

    assert_eq!(dropped, 0, "a short line must fit a 2048x2048 atlas");
}

/// ROADMAP 011 opt-in: `new` keeps one page; `with_config` (or `Default`) opens
/// up to `max_pages` pages of `page_width` x `page_height`.
#[test]
fn m03_with_config_snippet_opts_into_multiple_pages() {
    use acmeui_text::GlyphAtlasConfig;

    let mut atlas = GlyphAtlas::with_config(GlyphAtlasConfig {
        page_width: 2048,
        page_height: 2048,
        max_pages: 4,
    });
    let mut fonts = FontSystem::new();
    let style = TextStyle::default();
    let layout = fonts.shape("Hello", &style, TextConstraints::default(), 1.0);

    atlas.begin_frame();
    let prepared = fonts.prepare(&layout, &mut atlas);

    assert_eq!(atlas.max_pages(), 4);
    assert_eq!(atlas.dimensions(), (2048, 2048), "dimensions are per page");
    assert_eq!(atlas.page_count(), 1, "a short line fits the first page");
    assert!(prepared.glyphs.iter().all(|glyph| glyph.atlas_page == 0));
}

// ---------------------------------------------------------------------------
// M4. apps/benchmark CLI: no library API, no test here.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// M5. Retained binding API (additive)
// ---------------------------------------------------------------------------

/// Snippet "Pattern" from M5, wrapped in a function that declares its locals.
/// Returns the accessibility adapter and the retained root ID.
fn m05_bind_and_update(
    description: &WidgetNode<()>,
) -> Result<(AccessibilityAdapter, NodeId), Box<dyn std::error::Error>> {
    let mut tree = RetainedTree::new();
    let mut layout_engine = LayoutEngine::new();
    let mut fonts = FontSystem::new();
    let layout_context = WidgetLayoutContext {
        body_font_size: 14.0,
        body_line_height: 20.0,
        label_font_size: 12.0,
        control_height: 36.0,
        scale_factor: 1.0,
    };
    let viewport = (640.0_f32, 420.0_f32);
    let scale_factor = 1.0_f32;
    let mut accessibility = AccessibilityAdapter::new(1);

    // ---- snippet from M5 ----
    let views = widget_to_views(std::slice::from_ref(description));
    if tree.reconcile_roots(&views).is_ok() {
        let binding = bind_retained(std::slice::from_ref(description), &tree);
        if binding.mismatches() == 0 {
            let root = description.to_layout_with_binding(&binding, &layout_context);
            let snapshot =
                layout_engine.compute_with_text(&root, viewport, &mut fonts, scale_factor)?;
            accessibility.update_with_binding(description, &snapshot, &binding);
        }
    }
    // ---- end snippet ----

    let root_id = tree.roots()[0];
    Ok((accessibility, root_id))
}

#[test]
fn m05_retained_binding_snippet_uses_the_retained_root_id() {
    let description = card::<()>().child(label("Retained")).build();

    let (accessibility, root_id) =
        m05_bind_and_update(&description).expect("the binding path should lay out");

    let update = accessibility
        .build_tree_update()
        .expect("update_with_binding should store a tree");
    let tree_root = update.tree.as_ref().expect("tree info").root;
    assert_eq!(
        tree_root,
        AccNodeId::from(root_id.get()),
        "the root AccessKit ID should be the retained root ID"
    );
}

// ---------------------------------------------------------------------------
// M6. AccessibilityAdapter role/state changes; snippet for clear_widget_focus
// ---------------------------------------------------------------------------

/// Sequential layout and accessibility update for a description (no binding).
fn sequential_adapter(description: &WidgetNode<()>) -> AccessibilityAdapter {
    let root = description.to_layout(NodeId::new(1));
    let snapshot: LayoutSnapshot = LayoutEngine::new()
        .compute_with_text(&root, (640.0, 420.0), &mut FontSystem::new(), 1.0)
        .expect("sequential layout should succeed");
    let mut adapter = AccessibilityAdapter::new(1);
    adapter.update(description, &snapshot);
    adapter
}

fn focused_id(adapter: &AccessibilityAdapter) -> AccNodeId {
    adapter
        .build_tree_update()
        .expect("tree should be stored")
        .focus
}

fn root_id_of(adapter: &AccessibilityAdapter) -> AccNodeId {
    adapter
        .build_tree_update()
        .expect("tree should be stored")
        .tree
        .expect("tree info")
        .root
}

#[test]
fn m06_clear_widget_focus_snippet_moves_focus_to_the_root() {
    let description = card::<()>().child(button::<()>("ok", "OK")).build();
    let mut adapter = sequential_adapter(&description);
    // Focus an exported control first so clearing has a visible effect.
    let ok = adapter
        .build_tree_update()
        .expect("tree should be stored")
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some("OK"))
        .map(|(id, _)| acmeui_accessibility::from_access_id(*id))
        .expect("OK button is exported");
    adapter.focus_widget(ok);
    assert_ne!(focused_id(&adapter), root_id_of(&adapter));
    // M15: a focus target with no exported node (a synthetic table row, or a
    // control inside a dialog that just closed) already reports the root.
    adapter.focus_widget(NodeId::new(9_999));
    assert_eq!(focused_id(&adapter), root_id_of(&adapter));
    adapter.focus_widget(ok);

    // ---- snippet from M6 ----
    // Clear focus when keyboard focus moves to a row that has no accessibility node.
    adapter.clear_widget_focus();
    // ---- end snippet ----

    assert_eq!(focused_id(&adapter), root_id_of(&adapter));
}

// ---------------------------------------------------------------------------
// M7. AccessibilityAdapter::clear_widget_focus (additive)
// ---------------------------------------------------------------------------

#[test]
fn m07_clear_widget_focus_signature_and_idempotence() {
    let _signature: fn(&mut AccessibilityAdapter) = AccessibilityAdapter::clear_widget_focus;
    let description = card::<()>().child(button::<()>("ok", "OK")).build();
    let mut adapter = sequential_adapter(&description);

    adapter.clear_widget_focus();
    adapter.clear_widget_focus();

    assert_eq!(focused_id(&adapter), root_id_of(&adapter));
}

// ---------------------------------------------------------------------------
// M8. Text input (acmeui-textinput)
// ---------------------------------------------------------------------------

#[test]
fn m08_scroll_caret_into_view_snippet_and_readonly_undo() {
    let _signature: fn(&mut TextInputState, &mut FontSystem, &TextStyle, f32, f32) =
        acmeui_textinput::scroll_caret_into_view;

    // ---- snippet from M8 ----
    let mut state = TextInputState::new();
    let mut fonts = FontSystem::new();
    let style = TextStyle::default();
    let scale = 1.0;
    let content_width = 240.0;
    acmeui_textinput::scroll_caret_into_view(&mut state, &mut fonts, &style, scale, content_width);
    // ---- end snippet ----

    // Control: an editable field can undo its insert.
    let mut editable = TextInputState::new();
    editable.insert_char('a');
    assert!(editable.undo(), "control: an editable field can undo");

    // M8: undo on a read-only field returns false and leaves the text alone.
    let mut locked = TextInputState::new();
    locked.insert_char('a');
    locked.readonly = true;
    assert!(!locked.undo(), "undo must be refused on a read-only field");
    assert_eq!(locked.display_text(), "a");
}

// ---------------------------------------------------------------------------
// M9. Core invalidation (acmeui-core)
// ---------------------------------------------------------------------------

#[test]
fn m09_child_change_dirties_parent_and_unchanged_frame_stays_clean() {
    let mut tree = RetainedTree::new();
    let frame_one = ViewNode::new("root", "Column").child(ViewNode::new("a", "Label"));
    tree.reconcile_roots(std::slice::from_ref(&frame_one))
        .expect("first frame");
    let root = tree.roots()[0];
    tree.clear_dirty(root);

    let frame_two = frame_one.clone().child(ViewNode::new("b", "Label"));
    tree.reconcile_roots(std::slice::from_ref(&frame_two))
        .expect("second frame");
    let dirty = tree.get(root).expect("root node").dirty;
    assert!(dirty.contains(DirtyFlags::CHILDREN), "child list changed");
    assert!(dirty.contains(DirtyFlags::LAYOUT), "layout can change");

    tree.clear_dirty(root);
    tree.reconcile_roots(std::slice::from_ref(&frame_two))
        .expect("unchanged frame");
    assert_eq!(tree.get(root).expect("root node").dirty, DirtyFlags::NONE);
}

// ---------------------------------------------------------------------------
// M10. Gallery and Playground changes: apps only, no library API, no test here.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// M11. RenderBatch.clip type (breaking)
// ---------------------------------------------------------------------------

#[test]
fn m11_render_batch_clip_is_an_f32_rect() {
    // Compile-time pin: this stops compiling if the field goes back to Option<[u32; 4]>.
    fn clip_of(batch: &RenderBatch) -> Option<[f32; 4]> {
        batch.clip
    }

    let batches = compile_scene(&Scene::new());
    assert!(batches.is_empty(), "an empty scene has no batches");
    assert!(batches.iter().map(clip_of).all(|clip| clip.is_none()));
}

// ---------------------------------------------------------------------------
// M12. Application default methods (additive)
// ---------------------------------------------------------------------------

/// An implementer that keeps the defaults for the M12 methods.
struct KeepsDefaults;

impl Application for KeepsDefaults {
    fn frame(&mut self, _context: FrameContext) -> Scene {
        Scene::new()
    }
}

#[test]
fn m12_background_defaults_are_inert() {
    let mut app = KeepsDefaults;
    assert!(app.background_poll_interval().is_none());
    assert!(!app.background_tick());
}

// ---------------------------------------------------------------------------
// M13. route_action returns Vec<PlatformEvent> (documentation error)
// ---------------------------------------------------------------------------

#[test]
fn m13_route_action_returns_a_vec_of_events() {
    let _signature: fn(&AccessibilityAdapter, &AccessibilityAction) -> Vec<PlatformEvent> =
        AccessibilityAdapter::route_action;
    let adapter = AccessibilityAdapter::new(1);

    let events = adapter.route_action(&AccessibilityAction::Focus(NodeId::new(7)));

    assert!(
        matches!(
            events.as_slice(),
            [PlatformEvent::FocusChanged {
                gained: true,
                node_id: 7,
                ..
            }]
        ),
        "focus action should route to one FocusChanged event, got {events:?}"
    );
}

#[test]
fn m16_preedit_cursor_uses_graphemes_and_can_be_hidden() {
    use acmeui_core::PreeditCursor;
    let mut field = TextInputState::new();
    field.set_preedit("é👩‍💻注", PreeditCursor::Range { start: 1, end: 2 });
    assert_eq!(
        field.preedit_cursor,
        PreeditCursor::Range { start: 1, end: 2 }
    );
    field.set_preedit("é👩‍💻注", PreeditCursor::Hidden);
    assert_eq!(field.preedit_cursor, PreeditCursor::Hidden);
}

#[test]
fn m17_label_literal_and_decorative_builder_produce_label_leaves() {
    use acmeui_widgets::{Label, label_builder};

    let caption = Label {
        text: "Tea".into(),
        font_size: None,
        line_height: None,
        wrap: Default::default(),
        max_lines: None,
        cached: None,
        color: None,
        live: None,
        decorative: false,
        decoration: Default::default(),
        style: Default::default(),
    };
    assert_eq!(WidgetNode::Label(caption), label::<()>("Tea"));
    let swatch = label_builder::<()>("■").decorative().build();
    assert!(matches!(swatch, WidgetNode::Label(l) if l.decorative));
}

#[test]
fn m19_label_decoration_defaults_to_none_and_builders_set_it() {
    use acmeui_widgets::label_builder;
    use acmeui_widgets::style::TextDecoration;

    let WidgetNode::Label(plain) = label::<()>("Tea") else {
        panic!("expected a label");
    };
    assert_eq!(plain.decoration, TextDecoration::None);
    let struck = label_builder::<()>("Tea").strikethrough().build();
    assert!(
        matches!(struck, WidgetNode::Label(l) if l.decoration == TextDecoration::Strikethrough)
    );
    let under = label_builder::<()>("Tea").underline().build();
    assert!(matches!(under, WidgetNode::Label(l) if l.decoration == TextDecoration::Underline));
}

#[test]
fn m20_button_icons_are_icon_names_and_icon_only_buttons_keep_a_name() {
    use acmeui_widgets::{IconName, button, canvas};

    let save: WidgetNode<()> = button("save", "Save").leading_icon(IconName::Save).into();
    assert!(matches!(save, WidgetNode::Button(b) if b.leading_icon == Some(IconName::Save)));
    let glyph = canvas::<()>().size(16.0, 16.0).decorative().build();
    assert!(matches!(glyph, WidgetNode::Canvas(c) if c.decorative));
    // ROADMAP 150 added ChevronUp, ROADMAP 153 Maximize, MoreHorizontal
    // and MoreVertical; `IconName` is non-exhaustive.
    // ROADMAP 154 added Refresh, ROADMAP 155 Image.
    assert_eq!(IconName::ALL.len(), 35);
}

#[test]
fn m21_crates_are_acmeui_and_the_version_is_0_3_0() {
    // Depend on `acmeui-ui = { .. }` and import `acmeui_ui::..`.
    assert_eq!(acmeui_ui::VERSION, "0.3.0");
    // The design-system contract keeps its own version.
    assert_eq!(acmeui_ui::DESIGN_SYSTEM_VERSION, "0.2.0");
}

#[test]
fn m22_access_state_reports_state_instead_of_glyph_names() {
    use acmeui_widgets::row;
    use acmeui_widgets::style::Styled;

    let filters: WidgetNode<()> = row::<()>()
        .access_name("Filters")
        .access_expanded(false)
        .access_value("2 active")
        .build();
    let state = filters.access_state().expect("an access state");
    assert_eq!(state.name.as_deref(), Some("Filters"));
    assert_eq!(state.expanded, Some(false));
    assert_eq!(state.value.as_deref(), Some("2 active"));
}

#[test]
fn m24_scrim_and_status_foreground_tokens() {
    use acmeui_theme::{SCRIM_LIGHT, Theme};
    use acmeui_widgets::style::ColorToken;

    let light = Theme::light();
    assert_eq!(light.colors.scrim, SCRIM_LIGHT);
    assert_eq!(ColorToken::Scrim.resolve(&light), SCRIM_LIGHT);
    // Built-in packs leave the status foregrounds unset: the token falls
    // back to the computed contrast colour of the fill.
    assert_eq!(light.colors.success_foreground, None);
    assert_eq!(
        ColorToken::SuccessForeground.resolve(&light),
        light.contrasting_foreground(light.colors.success)
    );
}

#[test]
fn m25_default_builders_follow_the_theme_and_watermark_colour_is_a_token() {
    use acmeui_ui::foundations::watermark;
    use acmeui_widgets::style::ColorToken;

    let draft = watermark::<()>("Draft");
    assert_eq!(draft.color, ColorToken::MutedForeground);
    let fixed = watermark::<()>("Draft").color(acmeui_theme::Theme::dark().colors.danger);
    assert!(matches!(fixed.color, ColorToken::Direct(_)));
}

#[test]
fn m26_move_cursor_to_offset_counts_characters() {
    let mut field = TextInputState::new();
    field.text = "注音abc".to_string();
    field.move_cursor_to_offset(2); // after "注音", not inside "注"
    assert_eq!(field.cursor(), "注音".len());
    // From a byte offset, count the characters before it.
    let byte_offset = "注音a".len();
    field.move_cursor_to_offset(field.text[..byte_offset].chars().count());
    assert_eq!(field.cursor(), byte_offset);
}

/// M58: a scrolled list shapes only the lines that can show.
#[test]
fn m58_text_out_of_sight_is_not_shaped() {
    use acmeui_core::{Logical, Painter, Rect};
    use acmeui_text::TextStyle;

    let viewport: Rect<Logical> = Rect::new(0.0, 0.0, 200.0, 100.0);
    let lines: Vec<(String, Rect<Logical>)> = (0..100)
        .map(|i| {
            let rect = Rect::new(0.0, i as f32 * 20.0, 200.0, 20.0);
            (format!("Line {i}"), rect)
        })
        .collect();
    let style = TextStyle::default();
    let scroll = 400.0;
    let mut shown = Vec::new();
    let mut painter = Painter::new();
    painter.with_clip(viewport, |painter| {
        painter.with_offset(0.0, -scroll, |painter| {
            for (index, (text, rect)) in lines.iter().enumerate() {
                if painter.is_visible_within(*rect, style.ink_margin(text)) {
                    shown.push(index);
                }
            }
        });
    });
    // Lines 20 to 24 fill the viewport; the margin adds two on each side.
    assert_eq!(shown, (18..=26).collect::<Vec<_>>());
}

/// M59: a select and a slider send their new value through a hit registry.
#[test]
fn m59_inputs_send_their_new_value() {
    use acmeui_core::{ClickDetector, NodeId, Point, Rect};
    use acmeui_ui::inputs::{SelectOption, select, slider};
    use acmeui_widgets::column;
    use acmeui_widgets::hit_bridge::build_hit_layer;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {
        CityToggle,
        City(String),
        Volume(f32),
    }
    let city = select("city")
        .option(SelectOption::new("Taipei", "tpe"))
        .open(true)
        .on_toggle(Msg::CityToggle)
        .on_value(|value| Msg::City(value.to_owned()));
    let volume = slider("volume").value(20.0).on_value(Msg::Volume);
    let page = column::<Msg>()
        .size(200.0, 300.0)
        .child(WidgetNode::from(volume))
        .child(WidgetNode::from(city))
        .build();
    let layout = page.to_layout(NodeId::new(1));
    let snapshot = acmeui_layout::LayoutEngine::new()
        .compute(&layout, (200.0, 300.0))
        .unwrap();
    let hits = build_hit_layer(&page, &layout, &snapshot, Rect::new(0.0, 0.0, 200.0, 300.0));

    // Drag the slider from its middle to beyond its end.
    let mut detector = ClickDetector::new();
    let track = hits.pointers.values().next().unwrap().bounds;
    let y = track.origin.y.get() + track.size.height.get() / 2.0;
    let middle = track.origin.x.get() + track.size.width.get() / 2.0;
    let press = hits.handle_pointer_button(&mut detector, 0, true, Point::new(middle, y), 0.0);
    assert_eq!(press.messages, [Msg::Volume(50.0)]);
    let drag = hits.handle_pointer_move(&mut detector, Point::new(900.0, y));
    assert_eq!(drag.messages, [Msg::Volume(100.0)]);

    let sent: Vec<&Msg> = hits.messages.values().collect();
    assert!(sent.contains(&&Msg::CityToggle));
    assert!(sent.contains(&&Msg::City("tpe".to_owned())));
}
