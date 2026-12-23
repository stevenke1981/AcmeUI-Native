# Todos

## Text input navigation

- [x] Replace prefix scans on ordinary arrow movement with local extended-grapheme lookup. Cover selection, deletion and the focused Gallery input. [Plan and benchmark](../plans/textinput-navigation.md)
- [ ] Profile the full Gallery key handler, including caret scrolling and shaping. Measure word selection and no-op deletion separately before changing either path.

## QBoss framework requests FW-01–10

- [x] Row/Column cross-axis alignment, main-axis distribution, and flex wrapping (FW-01, FW-02, FW-06).
- [x] Preserve intrinsic Label width by default and opt in to an ellipsis (FW-04).
- [x] Carry Label/Button text alignment through layout and into the painted text position (FW-03).
- [x] Provide borderless Subtle buttons, controlled selection, and renderer-visible style overrides (FW-05).
- [x] Accept percentage heights and flex growth in Table, DataGrid, and ScrollView layout (FW-07).
  Preserve explicit pixel viewport heights by default and include the full
  inner viewport in a nested ScrollView's outer scroll range. Cover constrained
  flex, percentage, and automatic ScrollViews, plus explicit shrink and minimum
  height overrides.
  Contain clipped and nested scroll content within its own viewport in both
  widget layout paths, with a headless Gallery regression (PR #84 follow-up B).
- [x] Provide selection and disabled foreground tokens with AA contrast checks for every theme pack (FW-08).
- [x] Preserve partial theme JSON overrides with an AA fallback for omitted selection text and a contrast diagnostic for invalid explicit selection text (PR #84 follow-up A).
- [x] Cover PR #83 review regressions for overflowing viewports, 28 px Styled Labels, detached overlay metadata, selectable and disabled Buttons, state foreground token resolution, and flex layout mappings. Document DataGrid's virtualized viewport and Stack's block layout, and add `Styled::no_wrap()`.
- [x] Allow the font system to share a default family between intrinsic layout and text painting (FW-09).
  Keep Taffy's pixel rounding for every family and round automatic text leaf
  measurements up to avoid clipping fractional advances. Test pixel-aligned
  layout across seven sizes, family changes, and a mixed Traditional Chinese
  and ASCII label in the headless Typography Gallery test (PR #86 review).
- [x] Deliver IME events before reading the application caret and set the
  candidate area during the same dispatch (FW-10). Cover wrapping, cancellation,
  commit and window focus in the platform tests, and preedit scrolling in the
  headless Gallery. Cover winit event conversion and retain the pointer fallback
  on IME enable and preedit, and the zero reset on IME disable (PR #87 review).
  Native IME acceptance remains pending.

## ROADMAP 137 — Selection marks are icons and state (2026-12-15)

Source: [report](../team/roadmap-137/REPORT.md).

- [x] checkbox_cards, radio_cards, slider_marks, mobile_segmented and multi_select carry no selection glyph in their text.
- [x] Remaining text glyphs: carousel dots, radio's indicator, timeline bullets and mobile_carousel dot buttons (done in ROADMAP 146). ~~Result/status icons~~ (done in ROADMAP 140). ~~The "⚠ " error prefix in text_field and form_field~~ (done in ROADMAP 141, with form_message tone icons). ~~The "✕" close glyph on close / dismiss / remove buttons~~ (done in ROADMAP 142). ~~Passive bottom navigation ▣/▢ and checkbox ✓~~ (done in ROADMAP 139).
- [ ] Manual: look at the Inputs page cards and marks in light and dark.
- [x] date_picker, transfer and pagination arrows; date_range_picker, mobile search_bar and copy_button glyphs (done in ROADMAP 149).
- [x] Glyphs still painted that Noto Sans lacks (ROADMAP 149 cmap scan of non-test literals; the ROADMAP 156 rescan finds only the stand-ins below):
  - [x] disclosure glyphs in combobox, navigation_menu and stepper (done in ROADMAP 150, with `IconName::ChevronUp`);
  - [x] selection markers "▸ " in sidenav, sidebar and anchor (done in ROADMAP 152); the sidebar legacy label tree without `on_select` keeps its pinned "▸ " text;
  - [x] time_picker "▲" / "▼" (done in ROADMAP 151);
  - [x] window chrome and grips: title_bar, window_controls, resize_handle, resizable, drag_region (done in ROADMAP 153);
  - [x] status_tray chip glyphs and pull_to_refresh "↻" / "↓" (done in ROADMAP 154);
  - [x] input_otp "□", lightbox "📷", radial legend "■" (done in ROADMAP 155).
  - [x] mobile_banner and notification "✓" / "⚠" / "✗" are `icon_char()` plain-text stand-ins; both widgets paint vector icons since ROADMAP 140 (checked in ROADMAP 156).
  - `native.rs` "⌘" is shortcut text. `icon_char()` and `IndicatorStatus::glyph()` are plain-text stand-ins and stay.
- [x] Glyphs the Gallery font drew as boxes: the browser `carousel` arrows, `rating` stars, the `select` caret, and the `search_input` and `indicator` icons (done in ROADMAP 147).

## ROADMAP 136 — Rustdoc links resolve (2026-12-15)

Source: [report](../team/roadmap-136/REPORT.md).

- [x] Every intra-doc link resolves in the workspace and in acmeui-ui with all features; CI checks it on Ubuntu.

## ROADMAP 135 — 0.3.0 prepared (2026-12-15)

Source: [report](../team/roadmap-135/REPORT.md); [owner decisions](owner-decisions-2026-12-15.md) D5.

- [x] Workspace and internal dependency versions `0.3.0`; `DESIGN_SYSTEM_VERSION` stays `0.2.0`.
- [x] `move_cursor_to_offset` counts characters; MIGRATION M21 to M26 with compiled snippets.
- [x] CHANGELOG v0.3.0 heading and the note that v0.2.x was never released; RELEASE.md tag commands prepared.
- [x] CHANGELOG sections through ROADMAP 216 gathered under the v0.3.0 heading, with an empty Unreleased heading above (ROADMAP 217, RELEASE.md step 7).
- [ ] **(owner)** Tag `v0.3.0` and push it (RELEASE.md section 7, step 10). Publishing to crates.io is out of scope by decision.
- [ ] **(owner)** Manual validation before announcing: GPU device loss, 注音 IME, DPI 125/150/200 %, screen readers.

## ROADMAP 134 — Line and bar chart data API (2026-12-15)

Source: [report](../team/roadmap-134/REPORT.md); [owner decisions](owner-decisions-2026-12-15.md).

- [x] `ChartSeries`, `.series`, `.categories`, bulk `.points` / `.bars`, `.value_range`; grouped bars; negative and missing values; summary labels.
- [x] Axis tick labels, category labels and a legend (ROADMAP 138: opt-in `.axis_labels` / `.legend` on bar_chart and line_chart, as label widgets beside the canvas).
- [x] Axis labels for area_chart and scatter_chart (ROADMAP 143).
- [x] Intermediate value ticks on matching gridlines; value labels at the inner plot edge (ROADMAP 144).
- [x] Scatter x-axis intermediate ticks, each on a vertical gridline (ROADMAP 157).
- [ ] Area and scatter fixed value ranges: a public API addition.
- [ ] A data table or per-point navigation for screen readers; the label only summarises ranges.
- [ ] Manual: look at the Gallery Charts page in light and dark.

## ROADMAP 133 — The 24 placeholders are experimental (2026-12-15)

Source: [report](../team/roadmap-133/REPORT.md); [owner decisions](owner-decisions-2026-12-15.md).

- [x] Module and constructor docs say **Experimental**; SDK guide section 7 lists the 24, kept in step by a guard test.
- [x] Line and bar chart data APIs (the owner's next step for charts): ROADMAP 134.

## ROADMAP 132 — QR code error-correction levels and automatic mode (2026-12-15)

Source: [report](../team/roadmap-132/REPORT.md); [owner decisions](owner-decisions-2026-12-15.md).

- [x] `QrErrorCorrection` L/M/Q/H on `qr_code()`, default M; numeric, alphanumeric or byte mode chosen for the whole value.
- [x] Every version and level decodes at full capacity in an independent decoder; the Gallery shows a level-H code.
- [ ] Mixed segments (for example a URL with a long digit run) and Kanji mode are not used; the whole value takes one mode.
- [ ] Manual: scan the Gallery's two codes with a phone, light and dark.

## ROADMAP 131 — Lucide vector button icons (2026-12-15)

Source: [report](../team/roadmap-131/REPORT.md); [owner decisions](owner-decisions-2026-12-15.md).

- [x] Lucide geometry generated from vendored SVGs; `IconSet` / `paint_icon`; `Button` icons typed and drawn by the hosts.
- [x] Component glyphs replaced; no button name carries an icon glyph.
- [x] Selection markers remain text: mobile_segmented, slider_marks and multi_select (ROADMAP 137), passive chip and bottom navigation (ROADMAP 139), search_input (ROADMAP 147). Audit (ROADMAP 148): speed_dial draws no glyph, and input_group and app_bar glyphs are only caller content in their tests.
- [ ] A Fluent `IconSet` and a theme or template hook to select it.
- [ ] Manual: look at icon weight and alignment in a real window, light and dark.

## ROADMAP 130 — Label underline and strikethrough; mark is a tinted chip (2026-12-15)

Source: [report](../team/roadmap-130/REPORT.md); [owner decisions](owner-decisions-2026-12-15.md).

- [x] `TextDecoration` on `Label`, drawn by the hosts along each visual line.
- [x] `text()` delete, underline and mark without markers.
- [ ] Decorations are not reported to the accessibility tree.
- [ ] Manual: check the line position and thickness in a real window, including CJK fonts.

## ROADMAP 129 — Badge, alert, banner and watermark default builders follow the theme (2026-12-15)

Source: [report](../team/roadmap-129/REPORT.md); [owner decisions](owner-decisions-2026-12-15.md).

- [x] Default builders emit theme tokens; the explicit-theme builders still fix colours.
- [x] `Label::text_color_in` applies opacity; all three hosts use it.
- [ ] Manual: switch light, dark and packs in a real window. A window covering the Gallery blocked the capture.

## ROADMAP 128 — Scrim and status foreground tokens; backdrop and status tray follow the theme (2026-12-15)

Source: [report](../team/roadmap-128/REPORT.md); [owner decisions](owner-decisions-2026-12-15.md).

- [x] `scrim` token, with light, dark and high-contrast values; `backdrop` paints it.
- [x] Status foreground tokens, with the computed contrast colour as the fallback; `status_tray` uses them.
- [x] ROADMAP 129: the `badge`, `alert`, `banner` and `watermark` default builders follow the current theme.
- [x] `drawer` and `mobile_drawer` dim with the scrim; their closed indicators draw the Menu icon (ROADMAP 145).
- [ ] Manual: look at the backdrop and status tray in a real window in light, dark and high contrast. A window covering the Gallery blocked the capture.

## ROADMAP 127 — Carousel, zoom and action sheet messages; command bar and accordion ids (2026-12-15)

Source: [report](../team/roadmap-127/REPORT.md); [owner decisions](owner-decisions-2026-12-15.md).

- [x] `carousel` `on_prev` / `on_next`, `zoom_view` `on_zoom_in` / `on_zoom_out`, `action_sheet` `on_cancel`.
- [x] `command_bar().id(..)` and `accordion().id(..)`; accordion titles report expanded.
- [ ] `accesskit_windows` 0.29.2 has no ExpandCollapse provider, so expanded does not reach UIA.
- [ ] Accordion titles do not toggle their section: an API decision (`on_toggle`).

## ROADMAP 126 — Accessibility state fields; components report state (2026-12-15)

Source: [report](../team/roadmap-126/REPORT.md); [owner decisions](owner-decisions-2026-12-15.md).

- [x] `AccessState` on `Style`, applied by the bridge.
- [x] radio, rating, carousel, stepper, toggle_group and date_range_picker report state; names carry no glyph prefix.
- [x] `button_group` is a radio group; `taskbar` windows are pressed toggle buttons.
- [ ] `radio_group().selected(..)` is stored but never applied: an API decision.
- [ ] AccessKit 0.21's Windows adapter does not expose `aria_current` to UIA.

## ROADMAP 125 — Library crates renamed to acmeui-* (D2) (2026-12-15)

Source: [report](../team/roadmap-125/REPORT.md); [owner decisions](owner-decisions-2026-12-15.md).

- [x] 14 library crates and their Rust paths use the `acmeui-` prefix; CI, scripts, the SDK consumer and living docs follow.
- [x] A Gallery test checks the workspace library dependency names.

## ROADMAP 124 — Focus inside the notification pauses it (2026-12-15)

Source: [report](../team/roadmap-124/REPORT.md).

- [x] Assistive-technology focus on Undo or Close pauses the countdown; leaving or a releasing key resumes it.
- [x] `notification` button keys carry its id.
- [ ] Five Overlay buttons are named "Close", so the notification's cannot be told apart: a naming decision.

## ROADMAP 123 — Paragraph ellipsis by grapheme; code chips (2026-12-15)

Source: [report](../team/roadmap-123/REPORT.md).

- [x] `paragraph` ellipsis counts graphemes; the byte slice panicked on Chinese text.
- [x] Inline code is a keyed chip without backticks; `code` honours its variant.
- [x] `text()` secondary and disabled text are muted.
- [x] `text()` delete, underline and mark draw decorations and a chip without markers (ROADMAP 130).

## ROADMAP 122 — Interactive command_bar; native_template (2026-12-15)

Source: [report](../team/roadmap-122/REPORT.md).

- [x] `command_bar` actions reach Gallery state; `native_template` is shown.
- [x] Button `leading_icon` and `trailing_icon` take an `IconName` and the hosts draw them (ROADMAP 131).
- [x] `command_bar().id(..)` keys the bar, `{id}_search` and `{id}_action_{n}`; without it the keys are unchanged (ROADMAP 127).

## ROADMAP 121 — Native platform buttons and app templates (2026-12-15)

Source: [report](../team/roadmap-121/REPORT.md).

- [x] Six platform buttons, the current-platform button and two app templates are shown.
- [x] Each platform button lays out at its profile control height.

## ROADMAP 120 — Browser placeholders marked; lightbox and keys fixed (2026-12-15)

Source: [report](../team/roadmap-120/REPORT.md).

- [x] Twelve browser stubs carry `Placeholder:` docs, enforced by `source_guards`.
- [x] The open `lightbox` lays out at its height.
- [x] `carousel`, `lightbox` and `zoom_view` keys carry their id.
- [x] `carousel` takes `on_prev` / `on_next` and `zoom_view` takes `on_zoom_in` / `on_zoom_out` (ROADMAP 127).

## ROADMAP 119 — Selection inputs; button_group exposes its selection (2026-12-15)

Source: [report](../team/roadmap-119/REPORT.md).

- [x] 7 selection and transfer inputs are shown; `button_group` is interactive Gallery state.
- [x] `button_group` items report selected. In a real window, UIA SelectionItem.Select moved the selection.
- [x] `button_group` is a radio group and `taskbar` windows are pressed toggle buttons (ROADMAP 126).

## ROADMAP 118 — A desktop catalog; taskbar keys and active state (2026-12-15)

Source: [report](../team/roadmap-118/REPORT.md).

- [x] 10 desktop components are shown on the Layout page.
- [x] `taskbar` keys carry its id, and its active window item is exposed as selected.
- [x] `markdown_view` removes inline markup (strong, emphasis, code, links) instead of painting the markers (ROADMAP 158).
- [ ] `markdown_view` draws no bold or italics and its links are not clickable: labels have one weight and style.
- [x] `property_grid` rows separate a muted name cell from the value, and `alternating_rows` stripes every second row (ROADMAP 159).
- [x] `switch` is a drawn pill, reports the check box role and on state, and sends `on_click` unless disabled (ROADMAP 160).
- [ ] Builder fields that are stored but never read: a ROADMAP 160 regex scan of `crates/acme-ui/src` flags about 100. Each needs checking, as a field read through destructuring is a false positive. Messages come first:
  - [x] `select`: `open` and `disabled` are applied and the selected option is marked (ROADMAP 161); `selected_index` was read already. `on_select` is one message for every option, so it cannot tell which one was chosen: a per-option message is a public API decision;
  - [x] `slider` and `range_slider` draw their tracks, and `range_slider` applies `min`, `max` and `disabled` (ROADMAP 162). `on_change` is one message with no value, and `step` only rounds `slider`: a public API decision;
  - [x] `number_input` applies `min`, `max` and `disabled` with icon steppers (ROADMAP 163). `step` and `on_change` wait on the value-message API decision;
  - [x] `password_input` draws the Eye / EyeOff icon, fills its row so its field is painted, and masks one dot per character (ROADMAP 164); the cmap scan now decodes `\u{..}` escapes;
  - [x] `pin_input` cells are 40 x 48 boxes and it applies `disabled` (ROADMAP 165). `on_change` and `on_complete` wait on the value-message API decision;
  - [x] `rating` clamps its value to `max`, sizes its stars from `size`, and sends `on_change` unless `readonly` (ROADMAP 166). Which star was chosen waits on the value-message API decision;
  - [x] `search_input` fills its row and carries `disabled` and `on_input`; `textarea` applies `rows` and `disabled` and mutes its placeholder (ROADMAP 167);
  - [x] `tag_input` draws Muted chips, mutes its placeholder and applies `max_tags`; `toggle_button` reports its pressed state, and the Gallery stops stretching it (ROADMAP 168);
  - [x] `icon_button` applies `selected`; `multi_select` draws Muted chips and applies `disabled` (ROADMAP 169). An unpressed toggle icon button needs a tri-state API to report itself;
  - [x] Gallery toolbar labels are plain text the font covers, built once for layout and paint (ROADMAP 170);
  - [x] `switch`, `number_input`, `password_input` and `form_message` apply `size` (ROADMAP 171);
  - owner decision: `checkbox_cards.columns` defaults to 2 but was never applied; applying it turns every one-column layout into two columns. `text_field.variant` (Filled, Standard) needs text-input renderer support;
  - Foundations catalog frame: `callout` and `notice` text touches the border; `chip` and `kbd` draw no chrome; `kbd_combo` prints "[Ctrl]" brackets; `avatar` draws no circle;
  - [x] `progress` draws its track and applies `tone` (ROADMAP 172); `animated` needs per-frame redraw support;
  - [x] Foundations `callout`, `notice`, `chip`, `kbd`, `kbd_combo` and `avatar` draw their chrome (ROADMAP 173);
  - [x] `dock` marks its active tab and applies `closable` / `on_close` (ROADMAP 174); the scan's `title` / `child` entries were false positives;
  - [x] `tag` fills in its `tone` or `color` (ROADMAP 175); its remove button sends nothing until an owner adds `on_remove`;
  - [x] `about_dialog` and `bottom_sheet` apply `open` (ROADMAP 176);
  - [x] `list_item` applies `on_click` and `disabled`, and `list` applies `size` (ROADMAP 177);
  - [x] `accordion` titles show a chevron and open content is inset (ROADMAP 178); left-aligned titles need button alignment, and a toggle message is a public API decision;
  - [x] `hero` applies `centered` and `link` applies `underline` (ROADMAP 179); a clickable link's underline needs a button text style;
  - [x] `status_tray` applies `size` (ROADMAP 180);
  - [x] `descriptions` applies `column` (ROADMAP 181);
  - [x] `taskbar` applies `height` and pushes the tray right (ROADMAP 182);
  - [x] `markdown_view` blockquotes are padded muted panels (ROADMAP 183);
  - [x] `image_view` placeholder fills its viewport (ROADMAP 184);
  - [x] `navigation_view` draws its divider and applies the Tab style (ROADMAP 185);
  - [x] square float buttons round their corners (ROADMAP 186);
  - [x] the speed dial toggle is a round 56 px button (ROADMAP 187);
  - [x] notification buttons share a right-aligned row, the close control a Subtle icon button (ROADMAP 188);
  - [x] the dropdown trigger draws its own chevron and reports its expanded state; the Gallery drops glyphs its font lacks (ROADMAP 189);
  - [x] the about dialog icon is a muted 48 px tile and its version muted (ROADMAP 190);
  - [x] the closed drawer indicator is a 32 px tile (ROADMAP 191);
  - [x] the backdrop centres its content over the scrim (ROADMAP 192);
  - [x] Gallery paints Muted and Plain cards and inline dialogs as the SDK does (ROADMAP 193);
  - [x] command palette, confirm dialog and modal inset their content 16 px (ROADMAP 194);
  - [x] the modal close control sits at the header's right end (ROADMAP 195);
  - [x] image gallery placeholders fill their thumbnails (ROADMAP 196);
  - [x] anchor links are full-width, left-aligned Ghost buttons, the current one Primary (ROADMAP 197);
  - [x] radio and checkbox card descriptions are muted (ROADMAP 198);
  - [x] data list item labels are muted and the Gallery DataList cards padded (ROADMAP 199);
  - [x] Gallery surface swatches fill with their tokens (ROADMAP 200);
  - [x] the Gallery clips ScrollView children to their viewport (ROADMAP 201);
  - [x] the stepper joins steps with chevrons and colours them by progress (ROADMAP 202);
  - [x] the pagination current page is Primary and reports current, the numbers centred 8 px apart (ROADMAP 203);
  - [x] table and datagrid row cells sit on their columns, headers paint, and the Gallery shows a table (ROADMAP 204);
  - [x] trees lay out, paint and hit-test their rows, and the Gallery shows a tree (ROADMAP 205);
  - [x] the Gallery line chart names its first series "Actual" (ROADMAP 206);
  - [x] icon buttons are squares of their size (ROADMAP 207);
  - [x] the fullscreen close control sits at the header's right end (ROADMAP 208);
  - [x] statistic, metric card and quote set their figures apart (ROADMAP 209);
  - [x] radio and checkbox card titles start at the left (ROADMAP 210);
  - [x] mobile list item icons centre on the row and details are muted (ROADMAP 211);
  - [x] result, empty state and key value set their text apart (ROADMAP 212);
  - [x] timeline markers take their kind's colour, descriptions and timestamps muted (ROADMAP 213);
  - [x] Gallery cards use the SDK's default radius and Outlined fill (ROADMAP 214);
  - [x] tag `on_remove`, accordion `on_toggle` and drawer `on_open` send typed messages (ROADMAP 215, owner decision 2026-12-16);
  - [x] accordion titles start at the left edge (ROADMAP 216);
  - [x] gauge shows its value and label, and its dial canvas fits the arc (ROADMAP 218);
  - [x] gauge and progress ring tracks use Border, and the ring's percentage is centred (ROADMAP 219);
  - [x] color_picker paints its colours and names the chosen swatch (ROADMAP 220);
  - [x] file_upload hints and text_field helper text are muted (ROADMAP 221);
  - [x] tree_select shows the selected path, and the mentions input fills its row (ROADMAP 222);
  - [x] breadcrumb links are Subtle navigation buttons on one line, form help text muted (ROADMAP 223);
  - [x] app_bar centres its items with an 18 px title and actions at the end (ROADMAP 224);
  - [x] tabs mark and report the selected tab, and honour size and full width (ROADMAP 225);
  - [x] settings_page rows end with their controls under a muted 13 px group title (ROADMAP 226);
  - [x] Gallery paints the Overlay page modal's panel (ROADMAP 227);
  - [x] mobile_banner icon and text line up with its actions (ROADMAP 228);
  - [x] Word wrap splits only over-long words, and mobile, toast and property grid text no longer breaks inside words (ROADMAP 229);
  - [x] button and label rows centred across the SDK and Gallery, lightbox close button at the right (ROADMAP 230);
  - [x] Gallery colour swatches are token chips beside their names (ROADMAP 231);
  - [x] Gallery spacing grid shows real-width bars (ROADMAP 232);
  - [x] radio_cards and checkbox_cards titles are Subtle, selected when chosen (ROADMAP 233);
  - [x] tabs and color_picker send typed selections (ROADMAP 234);
  - [x] frame cost follows what changed: damage redraw, kept text measurements, layout reuse (ROADMAP 235);
  - [x] SDK hosts can reuse layouts and skip out-of-sight text: `FrameReuse`, `is_visible_within`, `ink_margin` (ROADMAP 236);
  - [x] 13 inputs send their new value, and the IME candidate window follows a painted caret (ROADMAP 237);
  - [ ] sliders have no keyboard or assistive-technology control (ROADMAP 237);
  - still flagged by the field scan: `checkbox_cards.columns`, `text_field.variant`, `form_message.size`, `switch.size`, `password_input.size`, `number_input.size`;
  - `rating` (`on_change`, `readonly`);
  - `on_input` in `search_input` and `textarea`;
  - `on_change` in `pin_input` and `color_picker` (the others: done in ROADMAP 237);
  - `date_picker` (`on_select_date`);
  - `bottom_nav` items;
  - `bottom_sheet` (`open`, `on_close`);
  - `dock` panels.
- [ ] A switch role in `AccessRole` (AccessKit has one) instead of the check box role: a public enum addition.
- [x] Taskbar items are pressed toggle buttons (ROADMAP 126).

## ROADMAP 117 — Dialog titles are shown and named (2026-12-15)

Source: [report](../team/roadmap-117/REPORT.md).

- [x] A Dialog is named by its title.
- [x] `confirm_dialog` and `command_palette` show their title as a content label.
- [x] Both are shown as open, modeless previews.
- [ ] `Dialog` itself still paints no title: direct `acme_widgets::dialog` users must put it in the content.
- [ ] Modal dialogs are not yet checked in a real window.

## ROADMAP 116 — Overlay, mobile and layout catalog entries (2026-12-15)

Source: [report](../team/roadmap-116/REPORT.md).

- [x] Seven overlay, mobile and layout components are shown.
- [x] An open `hover_card` sits under its trigger instead of in a zero-height stack.
- [x] ROADMAP 117: a Dialog is named by its title, and `command_palette` and `confirm_dialog` show their titles; both are in the Overlay catalog.
- [x] The theme has a `scrim` token and `backdrop` paints it (ROADMAP 128); `drawer` and `mobile_drawer` too (ROADMAP 145).
- [ ] `hover_card` is not floating: it pushes later content down until there is an overlay layer.

## ROADMAP 115 — A primitives catalog and placeholder accounting (2026-12-15)

Source: [report](../team/roadmap-115/REPORT.md).

- [x] 22 primitives, typography and list components, laid out and painted in light and dark.
- [x] `accordion` section titles have distinct keys.
- [x] `skeleton_shape` takes its size and shape radius.
- [x] Placeholder constructors are listed apart or captioned.
- [x] `accordion().id(..)` keys its titles, and each title reports whether its section is expanded (ROADMAP 127).
- [x] Decided: the 12 placeholder charts are experimental, outside the 0.3.0 promise (ROADMAP 133); line and bar data APIs came first (ROADMAP 138).

## ROADMAP 114 — An Inputs catalog of 22 input components (2026-12-15)

Source: [report](../team/roadmap-114/REPORT.md).

- [x] 22 input components as static previews, laid out and painted in light and dark. The `password_input` eye toggle is named, stateful and wired.
- [x] `toggle_group` items and `date_range_picker` fields read without glyph prefixes (ROADMAP 126). The picker still paints a decorative "📅" label.

## ROADMAP 113 — A Layout catalog of 15 layout components (2026-12-15)

Source: [report](../team/roadmap-113/REPORT.md).

- [x] 15 layout components, laid out and painted in light and dark; the breadcrumb link selects the first page. `image_list` painted nothing and now shows tiles `cols` to a row.
- [x] The active `stepper` step reports its state instead of reading "▶ Pay" (ROADMAP 126).

## ROADMAP 112 — Component inventory and a Foundations catalog (2026-12-15)

Source: [report](../team/roadmap-112/REPORT.md).

- [x] `component_inventory_tests.rs` compares every acme-ui `pub fn` with the Gallery's calls against `NOT_YET_IN_GALLERY` (134 entries).
- [x] The Foundations catalog shows 23 display components, laid out and painted in light and dark. `divider`, `labeled_divider` and `skeleton` painted nothing and were fixed.
- [ ] Show the remaining constructors: 8 after ROADMAP 122: `status_tray`, `backdrop` and `watermark` wait on owner decisions; the other five return values, not widgets. 24 placeholders (12 charts, 12 browser) are listed apart.
- [x] Inline `code` is a chip without literal backticks (ROADMAP 123).

## ROADMAP 111 — A tour step change scrolls its target into view (2026-12-15)

Source: [report](../team/roadmap-111/REPORT.md).

- [x] Previous, Next and Restart scroll once, by the smallest amount that shows the target 16 px inside the viewport. Real window: UIA Invoke Next from the page top brought the target from y=3363 into the window.
- [ ] The scroll jumps; it is not animated.

## ROADMAP 110 — Hovering pauses the notification countdown (2026-12-15)

Source: [report](../team/roadmap-110/REPORT.md).

- [x] The pointer over the shown card (in the viewport, with the scroll applied) pauses the countdown. Leaving the card or the window resumes it with the time left; Close cancels it.
- [x] Focus inside the notification pauses it (ROADMAP 124).
- [ ] The hover pause has not been checked with a real pointer.

## ROADMAP 109 — `qr_code` paints a scannable QR code (2026-12-15)

Source: [report](../team/roadmap-109/REPORT.md).

- [x] An internal Model 2 encoder (byte mode, level M, versions 1 to 40). The painted widget decodes with `rqrr` in every theme pack and mode, and the Gallery code decodes from a CPU-rendered frame.
- [ ] Scan the on-screen code with a physical phone.
- [x] Decided and done: `qr_code().error_correction(..)` takes L, M, Q or H, and the mode is chosen automatically (ROADMAP 132).

## ROADMAP 108 — The Gallery tour outlines its current target (2026-12-15)

Source: [report](../team/roadmap-108/REPORT.md).

- [x] Each step targets a keyed card. The host paints a ring outline around the current target, scrolled and clipped with the page.
- [x] A step change scrolls its target into view (ROADMAP 111).
- [x] The spotlight dims the target row around the current target with the `scrim` token (ROADMAP 156). The square hole leaves the ring's rounded corners undimmed.

## ROADMAP 107 — Card background tokens follow the theme (2026-12-15)

Source: [report](../team/roadmap-107/REPORT.md).

- [x] `painter_bridge` and the Gallery painters resolve a card's `Styled::bg` token before its fixed colour. `focus_ring` and `page_header` use tokens. The Gallery test checks the painted ring fill and the description colour in every pack and mode.

## ROADMAP 106 — Link, diff, search bar and drag grip text follows the theme (2026-12-15)

Source: [report](../team/roadmap-106/REPORT.md).

- [x] Four components use `ColorToken`s instead of `Theme::light()` colours. The Foundations page shows them, and a Gallery test checks the painted colours in every pack and mode. A source guard keeps those four files off `Theme::light()`.
- [ ] Downstream painters must resolve label `text_color` tokens, as `hero` and `section` already require.

## ROADMAP 105 — The Gallery desktop notification dismisses itself (2026-12-15)

Source: [report](../team/roadmap-105/REPORT.md).

- [x] Show sets a deadline from the component's `duration_secs`. Close cancels it, and the background poll dismisses the notification once it passes. The first notification on the page still stays until it is dismissed.
- [x] Hovering pauses the countdown (ROADMAP 110).

## ROADMAP 104 — State and decorative glyphs are not read as text (2026-12-15)

Source: [report](../team/roadmap-104/REPORT.md).

- [x] `radio_cards`, `checkbox_cards` and `slider_marks` buttons are named by their text and expose a toggle state. The `combobox` toggle is named. Twelve passive glyphs are decorative. A Gallery-wide test rejects clickable nodes named only by glyphs.
- [x] Hard-coded `Theme::light()` text colours in `search_bar`, `drag_region`, `link` and `diff_viewer` were replaced by theme tokens (ROADMAP 106). No API was needed: label `Styled::text_color(ColorToken)` already resolves against the active theme.
- [x] Card fills resolve `style.background` tokens in every painter. `focus_ring` and `page_header` were converted (ROADMAP 107). The sparkline, qr_code and sidebar uses are test-only; native.rs and lib.rs select the theme.
- [x] Status foreground tokens, with the computed contrast colour as the fallback, drive `status_tray` (ROADMAP 128); the badge, alert, banner and watermark default builders follow the current theme (ROADMAP 129).
- [x] Passive radio and checkbox cards show a check icon beside the plain label (ROADMAP 137).

## ROADMAP 103 — Assistive SetValue edits Gallery text fields (2026-12-14)

Source: [report](../team/roadmap-103/REPORT.md).

- [x] `SetValue` on the Mobile search, the Inputs page `text_field` or the `input_group` replaces that field's text. It is undoable, cancels composition, and does not submit.
- [ ] Narrator, NVDA and voice input against these fields — `NOT_RUN` (E1).

## ROADMAP 102 — Editable text_field and input_group in the Gallery (2026-12-14)

Source: [report](../team/roadmap-102/REPORT.md).

- [x] `EditHost` (input key, placeholder, action buttons) serves the Mobile search unchanged and the new Inputs page `text_field` and `input_group`. There is one Tab order across a page's hosts, and the card and segment hosts keep their keys.
- [ ] `input_group` has no label API, so its field is named by its placeholder.
- [ ] Manual 注音 IME in these fields — `NOT_RUN`.

## ROADMAP 101 — Screen readers scroll to text; the focus ring outlines any node (2026-12-14)

Source: [report](../team/roadmap-101/REPORT.md).

- [x] Nodes with bounds advertise `ScrollIntoView`. The Gallery resolves it, and the AT focus ring, through hit regions, then popover panel rectangles, then page layout rectangles.
- [ ] Text advertises no `Focus`, so UIA `SetFocus` cannot put focus on it; the ring on text only appears when AT sends Focus itself.
- [ ] Narrator and NVDA scrolling while they read — `NOT_RUN` (E1).

## ROADMAP 100 — Glyph-only buttons carry accessible names (2026-12-14)

Source: [report](../team/roadmap-100/REPORT.md).

- [x] `Button::with_accessible_name` and `IconName::accessible_name`. Every glyph-only button in acme-ui (27 components) has a name, and an integration test walks each component to keep it that way.
- [ ] The names are English constants, not localized yet.
- [x] Passive glyph labels: the modal and fullscreen "✕" without `on_close` and other decorative glyphs are decorative (ROADMAP 104). The `input_group` "✕" is caller-supplied.
- [x] `radio()`, carousel dots and rating report role and state (ROADMAP 126); their marks are drawn, not glyphs (ROADMAPs 146 and 147).

## ROADMAP 099 — Popover panels reachable by assistive technology (2026-12-14)

Source: [report](../team/roadmap-099/REPORT.md).

- [x] A painted panel maps its detached layout IDs to the widgets' retained IDs. Its hit regions use those IDs, and the exported nodes get the panel rectangles.
- [ ] With no retained binding (a reconcile fallback frame), panels keep their layout IDs and stay unreachable that frame.

## ROADMAP 098 — Toasts announce themselves; Gallery snackbar exported (2026-12-14)

Source: [report](../team/roadmap-098/REPORT.md).

- [x] Toast messages carry `LivePoliteness`: Assertive for Danger and Warning, Polite otherwise.
- [x] The Gallery snackbar subtree is exported with overlay IDs. Its controls resolve only to snackbar hit regions, page IDs only to page regions, and focus follows when the snackbar closes.
- [ ] Whether Narrator or NVDA announce the live message when it appears — `NOT_RUN` (E1).
- [x] The toast dismiss button is named "Dismiss" (ROADMAP 100).

## ROADMAP 097 — Action sheet selection and image gallery columns (2026-12-14)

Source: [report](../team/roadmap-097/REPORT.md).

- [x] Enabled `action_sheet` actions send `on_select(index)`. Disabled actions are disabled buttons, and destructive actions use the `Danger` variant.
- [x] `image_gallery` wraps its thumbnails after `columns`.
- [x] `action_sheet().on_cancel(..)` sends its message from the Cancel button (ROADMAP 127).

## ROADMAP 096 — Assistive-technology focus ring (2026-12-14)

Source: [report](../team/roadmap-096/REPORT.md).

- [x] A 2 px ring in `colors.ring`, with corner radius `radii.md + 2`, surrounds the AT-focused control. It follows the scroll, is clipped to the viewport, and pointer or key input releases it.
- [x] The ring and `ScrollIntoView` also work for text and other nodes without a hit region (ROADMAP 101).

## ROADMAP 095 — Linux AT-SPI adapter (2026-12-14)

Source: [report](../team/roadmap-095/REPORT.md).

- [x] `accesskit_winit` builds `accesskit_unix` with `async-io` on Linux and the BSDs. On Windows and macOS the dependency tree is unchanged.
- [x] `resolver = "3"` keeps locking within `rust-version` 1.88. `uuid` 1.29.3 needs 1.89, so it is locked to 1.26.1.
- [ ] Linux real window with Orca (`at-spi2` bus) — `NOT_RUN`: no Linux desktop or WSL distribution on the build host.

## ROADMAP 094 — Showcase Gallery accessibility opt-in (2026-12-14)

Source: [report](../team/roadmap-094/REPORT.md).

- [x] `acme-ui-gallery` exports its widget tree only after assistive technology asks for it. The first request redraws in `acme-platform`.
- [x] Click and Activate go through `activate(hit index)`, Focus only lands on exported nodes, and ScrollIntoView moves the page scroll. The page body is exported with `translate(0, -scroll)`.
- [x] The snackbar is exported (ROADMAP 098). The Mobile search was already in the tree as a named `TextInput`.
- [x] Overlay page popover panels carry bounds and activate (ROADMAP 099).
- [x] Assistive-technology focus is outlined: done in ROADMAP 096. Keyboard focus itself stays per demo.

## ROADMAP 093 — Label text reaches platform names (2026-12-14)

Source: [report](../team/roadmap-093/REPORT.md).

- [x] `Label` access nodes set `value` to their text (AccessKit `label_comes_from_value`); the label is kept. Real window: UIA Text elements are named ("AcmeUI", "Typography", "Anatomy", ...).
- [x] Gallery Anatomy box-drawing lines are decorative; one font-size-0 sentence describes the diagram (takes no space since ROADMAP 088).

## ROADMAP 092 — AccessKit platform adapter (2026-12-14)

Source: [ADR 0008](../adr/0008-platform-accessibility-adapter.md), [report](../team/roadmap-092/REPORT.md).

- [x] `acme-platform` creates an `accesskit_winit` adapter per window for apps that opt in (`Application::accessibility_enabled`), before the window is first shown; requests reach `Application::accessibility_action` on the UI thread in order; trees are sent on request and after each frame while active, root scaled to physical pixels.
- [x] Original Gallery opts in. Checked through Windows UI Automation (autogui): named Buttons with focus state, physical bounds at 150 % scale, and a UIA Invoke on the theme button toggles the theme and moves focus.
- [ ] Narrator / NVDA / VoiceOver reading and navigating the Gallery, with sign-off — `NOT_RUN`.
- [x] Linux AT-SPI adapter (`accesskit_unix`) enabled in ROADMAP 095; Orca sign-off is part of E1.
- [x] Text/Label nodes show an empty UIA Name: fixed in ROADMAP 093 (Label text exported as the value).
- [x] `acme-gallery` (the newer Gallery) opts in: done in ROADMAP 094.

## ROADMAP 091 — No made-up press point for accessibility actions (2026-12-14)

Source: [report](../team/roadmap-091/REPORT.md).

- [x] A pointer action whose target has no bounds in the snapshot or tree emits only `FocusChanged`; `route_action_checked` / `handle_request_checked` report it in `RoutedAction::missing_bounds` (checklist A3, `(0,0)` fallback).

## ROADMAP 090 — Text entry components use the real TextInput (2026-12-14)

Source: [ADR 0007](../adr/0007-text-entry-components.md), [report](../team/roadmap-090/REPORT.md).

- [x] `text_field`: `TextInput` `{key}__input` with label (accessible name), placeholder, value, disabled, readonly, error (invalid + description) and `on_change`; visible label and error decorative, helper readable; Small is 32 px.
- [x] `input_group`: flexible `TextInput` between prefix and suffix with value, disabled, readonly and `on_input`; the group fills its parent width.
- [x] `textarea`: module doc `Placeholder:` (read-only display; `acme-textinput` is single-line), listed in the source guard.
- [x] Gallery editing demo for `text_field` / `input_group` on a shared `EditHost` (ROADMAP 102).
- [ ] Multi-line text editing (`textarea`) needs line navigation in `acme-textinput`.
- [ ] Manual 注音 IME in a `text_field` — `NOT_RUN`.

## ROADMAP 089 — DatePicker full-date payload (2026-12-14)

Source: [report](../team/roadmap-089/REPORT.md).

- [x] `CalendarDate` and `DatePickerBuilder::on_select_date`: every day cell is a keyed Button (`{key}-d{day}`) whose click and keyboard activation send the date of the shown month; filler cells send nothing. Real-layout test clicks all 30 cells of November 2026.
- [x] Gallery stores the picked `CalendarDate`: browsing other months keeps the pick and only its own month highlights the day.

## ROADMAP 088 — VisuallyHidden takes no layout space (2026-12-14)

Source: [report](../team/roadmap-088/REPORT.md).

- [x] Labels with font size ≤ 0 or NaN lay out as `LayoutNode::hidden` in both layout paths; painters already skipped them. VisuallyHidden and LiveRegion text stays in the accessibility tree as a `Label` (live level kept) with 0×0 bounds.
- [x] Gallery Foundations shows VisuallyHidden between two visible labels.
- [ ] Screen reader reading the hidden text and announcing the live region — `NOT_RUN`.

## ROADMAP 087 — Retained Taffy tree in `LayoutEngine` (2026-12-14)

Source: [report](../team/roadmap-087/REPORT.md), [full run](../team/roadmap-087/evidence/full-run-after.json).

- [x] `LayoutEngine` reconciles each `LayoutNode` tree with its retained Taffy nodes by `NodeId`: changed styles, text specs and child lists are written (Taffy marks them dirty), unchanged nodes keep their cache, and departed nodes are removed. Text leaves are re-measured on every `compute_with_text` and once after it when `compute` follows. A duplicate id drops the retained tree.
- [x] `layout_frame` at 500 nodes: no-op and paint-only 4,149 → 1 allocation (2.5 → 0.17 ms), keyed reorder 4,149 → 3, single-leaf resize 4,149 → 2,289 (3.4 → 1.4 ms). `collect` reads children by index instead of copying each list. Cold layout (new engine) 5–9 % slower in an interleaved A/B.
- [x] 12 seeds × 60 random edits (restyle, resize, text, reorder, remove, insert, move across parents, hide/show, kind change, viewport, scale, default family, `compute`/`compute_with_text` alternation), each snapshot equal to a new engine's; 7 mutations fail; rebuilding every call fails the allocation budget gate.

## ROADMAP 086 — Bounded text shape cache (2026-12-14)

Source: [report](../team/roadmap-086/REPORT.md), [full run](../team/roadmap-086/evidence/full-run-after.json).

- [x] `FontSystem` caches shaped layouts keyed by text, family, size, line height, bold, italic, width, wrap and scale (normalized as shaping normalizes them). Bounded at 4,096 entries and about 8 MiB; the least recently used quarter is dropped when a limit is passed. `set_default_family` clears it when the family changes. `measure` reads hits in place. New `FontSystem::shape_cache_hits()`.
- [x] A steady frame of 50 labels: 31.77 → 0.14 ms and 100,680 → 680 allocations (layout), 40.82 → 0.16 ms and 125,831 → 831 (layout + paint); 200/200 and 250/250 calls hit. Budgets lowered to the new values.
- [x] A random sequence with one-input-changed neighbours, checked on every call against shaping again on the same instance; 13 mutations (each key input, hash collisions, the family clear, diagnostics on a hit, eviction) fail, and disabling the cache fails the budget gate.

## ROADMAP 085 — Allocation budgets as the benchmark CI gate (2026-12-14)

Source: [report](../team/roadmap-085/REPORT.md).

- [x] `apps/benchmark/src/budget.rs`: one budget per case (release baseline of allocations and bytes per call, + 10 %, zero stays zero); the two host-font text cases are not gated, with the reason. Missing or stale entries fail.
- [x] `--check-budgets` prints the table and exits non-zero on a failure. The CPU evidence workflow runs it on the release quick suite; the `quick_suite` test passes it, so Windows, macOS and Ubuntu CI check it too.
- [x] Mutation: disabling layer buffer reuse (undoing ROADMAP 084) fails three cases and exits 1. Timings stay ungated; BENCHMARKS.md explains why.

## ROADMAP 084 — CPU layer buffer reuse and damage regions (2026-12-14)

Source: [report](../team/roadmap-084/REPORT.md), [full run](../team/roadmap-084/evidence/full-run-after.json).

- [x] `acme-render-cpu` keeps transparent layer buffers in a pool across frames and records a conservative damage rectangle per layer; `EndLayer` composites and clears only that rectangle. The pool shrinks to the frame's deepest nesting and is dropped on resize; the layer budget check is unchanged.
- [x] Steady-state layer frames allocate nothing: `layer_small_40x40` 2 allocations / 3.34 MB → 0 and 4.28 → 0.68 ms; `layer_nested_3_small_40x40` 4 / 10.0 MB → 0 and 11.94 → 0.85 ms; render checksums unchanged.
- [x] 1,200 random scenes (nested layers, clips, quads, meshes, images, text, three scales) match the whole-frame oracle on one reused renderer; CPU goldens and Gallery screenshot goldens unchanged. Three mutations (no clear, no parent damage, narrow damage) fail.

## ROADMAP 083 — Benchmark allocation counts and B-series cases (2026-12-14)

Source: [report](../team/roadmap-083/REPORT.md), [full run](../team/roadmap-083/evidence/full-run-1.json).

- [x] Counting global allocator in `acme-benchmark`; JSON schema v2 reports allocation events and bytes per call for every case.
- [x] B1 cases `layout_frame/{noop,paint_only,leaf_resize,keyed_reorder}_500_nodes`: each call allocates 4,149 times and 2.96 MB in all four, the same as a fresh layout.
- [x] B3 cases `text/layout_50_labels` and `text/layout_then_paint_50_labels` with the bundled Noto Sans; `FontSystem::shape_calls` shows 200 shaping runs for 50 labels in layout (4 each) and 250 with the paint pass.
- [x] B4 cases `render_cpu/layer_*`: one 40x40 layer allocates 3.34 MB (the whole 1100x760 framebuffer), three nested layers 10.0 MB.
- [x] B1 done in ROADMAP 087, B3 in ROADMAP 086, B4 in ROADMAP 084; B5 needs a GPU and is not measured.

## ROADMAP 082 — Split the acme-gallery content painter (2026-12-14)

Source: [report](../team/roadmap-082/REPORT.md).

- [x] `render_content_painter` (338 lines in `apps/acme-gallery/src/main.rs`) moved to `content_painter.rs`. Its signature is unchanged; it builds a `ContentPaint` context and calls an 18-line dispatcher plus one function per widget kind (row background, Label, Button, Separator, Card surface, Canvas, TextInput, children).
- [x] 3,496 frame states (every category and Mobile page, default and three theme packs, light and dark, hover and press on page hit regions, scroll, scale 1.5) are byte-identical before and after. Making buttons ignore the pressed state changed 1,232 of them.

## ROADMAP 081 — Split the apps/gallery frame (2026-12-14)

Source: [report](../team/roadmap-081/REPORT.md).

- [x] `apps/gallery` `Application::frame` 196 → 9 lines. Six ordered phases in `apps/gallery/src/frame_phases.rs`: layout and accessibility, hit regions, focus, scroll and hover, painting, IME caret. The retained binding stays inside the layout phase.
- [x] 216 frame states (every page, light and dark, scale 1.0 and 1.5, with cursor, scroll and focus) are byte-identical before and after: Scene, hit regions, focus, hover, scroll, viewport rects, IME caret and accessibility tree. Swapping two phases changed all 216.
- [x] Follow-up: `apps/acme-gallery` `render_content_painter` split in ROADMAP 082.

## ROADMAP 080 — Chart builder contract tests (2026-12-14)

Source: [report](../team/roadmap-080/REPORT.md).

- [x] `crates/acme-ui/src/charts/builder_tests.rs`: 9 tests over all 8 painted and 12 placeholder chart builders. They check defaults, size setters, layout kind (`Leaf` canvases, `Column` Pie/Donut, `Stack` Donut ring), widget and layout child counts (one legend row per slice, including zero-weight slices), and that keys are unique, repeatable, derived from the id and independent of data. No font, layout computation, paint or GPU.
- [x] Mutation check: changing the legend key or the Gauge default size fails 6 of the 9 tests.
- [ ] Placeholder charts take no id and carry no key, so their retained identity is positional (recorded, not changed).

## ROADMAP 079 — Gallery screenshot goldens in CI (2026-12-14)

Source: [report](../team/roadmap-079/REPORT.md).

- [x] `FontSystem::with_fonts` loads only the given fonts; `shape` returns an empty layout when no face exists (cosmic-text panicked).
- [x] Five Gallery frames (1100×700, scale 1.0, CPU renderer, bundled Noto Sans Regular under SIL OFL 1.1) match PNG fixtures in `apps/acme-gallery/tests/golden/`, tolerance 2 per channel and 0 differing pixels. Guards reject frames where text paints 2,000 pixels or fewer.
- [x] CI uploads actual frames and difference masks when the `rust` job fails.
- [ ] Not covered: CJK and emoji with real system fonts (Noto Sans lacks them and shows the missing-glyph box), the wgpu renderer, scale factors other than 1.0, and pages other than the five listed.

## ROADMAP 073 — Triangle meshes for Scene and vector charts (2026-12-11)

Source: [brief](../team/roadmap-073/BRIEF.md), [report](../team/roadmap-073/REPORT.md), [CPU previews](../team/roadmap-073/evidence/).

- [x] Scene validates solid triangle meshes. Painter supports triangle and convex fills, joined strokes and existing clip/layer/offset scopes. See [migration M18](../guides/MIGRATION.md#m18-solid-triangle-meshes-roadmap-073) for exhaustive matches.
- [x] CPU merges covered spans before blending. wgpu resolves a 4× MSAA mesh mask in painter order. All six existing CPU goldens match byte for byte.
- [x] Gallery command counts fell from 449 to 4 (Pie), 1,374 to 3 (Donut), 367 to 15 (Line), and 669 to 7 (Area). The 200-segment polyline fell from 1,000 commands to 1. Eight PNGs cover Windows 11 light and dark.
- [x] Workspace `2371/0/15`, core `96/0/0`, CPU renderer `94/0/1`, wgpu `82/0/7`, UI all-features `976/0/2`, widgets `225/0/0`, Galleries `211/0/0` and `47/0/1`, SDK consumer `24/0/0` plus debug build, Clippy, fmt and CPU profile `3/3` passed. Explicit GPU tests `7/0/0`, including RTX 3060 Vulkan and DX12 WARP mesh parity.
- [x] Claude Opus 5.5 lead review (Scene/Painter, CPU mesh, wgpu mask and frame recording): accepted.
- [x] Follow-up (P3): translucent strokes split across meshes composite once — ROADMAP 074 groups them in one layer. [Report](../team/roadmap-074/REPORT.md)
- [x] Follow-up (P3): the wgpu mesh mask only grows — ROADMAP 074, with a GPU reuse parity test.
- [ ] Manual Traditional Chinese IME, screen reader, real-window and GPU visual checks, physical Intel/AMD GPU and Linux Mesa — `NOT_RUN`.

## ROADMAP 072 — Vector charts I (2026-12-10)

Source: [brief](../team/roadmap-072/BRIEF.md), [report](../team/roadmap-072/REPORT.md), [CPU previews](../team/roadmap-072/evidence/).

- [x] Area fills to the zero baseline and adds `AreaChartBuilder::show_grid(bool)`. Scatter maps numeric coordinates into its configured canvas and retains grid and marker-size settings.
- [x] Pie and Donut paint clockwise from noon with weighted slice colors, readable percentages and decorative legend swatches. Twelve chart stubs remain guarded.
- [x] The headless Overlay Gallery checks all four scrolled chart canvases in both modes. Eight CPU PNGs cover Windows 11 light and dark.
- [x] Workspace `2360 passed / 0 failed / 14 ignored`, UI all-features `975/0/2`, widgets `225/0/0`, Galleries `211/0/0` and `47/0/1`, SDK consumer `24/0/0`, targeted/workspace Clippy, fmt and CPU profile `3/3` passed.
- [x] Claude Opus 5.5 lead review: accepted.
- [x] ROADMAP 073 implements the P2 polygon/triangle fill follow-up for Pie, Donut and Area. [Implementation and verification](../team/roadmap-073/REPORT.md)
- [ ] Manual Traditional Chinese IME, screen reader, real-window and GPU checks — `NOT_RUN`.

## ROADMAP 071 — WCAG theme-pack follow-ups (2026-12-10)

Source: [brief](../team/roadmap-071/BRIEF.md), [report](../team/roadmap-071/REPORT.md), [token changes](../team/roadmap-071/token-changes.md).

- [x] Soft badges: status text on every `*_soft` fill reaches 4.5:1 with the painted ink (104/104 pairs; lowest Gruvbox light Warning 4.5056:1). `BadgeBuilder::build_with_theme` is additive; `build()` is unchanged.
- [x] Hover/pressed step rule holds in every pack-mode with no exclusion list (18 state tokens retuned; minimum step 1.1553:1, lowest state text 5.2553:1).
- [x] `primary` and `info` are distinct in all 26 palettes (11 info tokens moved; minimum distance 0.10196, info graphic contrast ≥ 3.0433:1).
- [x] Design System "w_full + h_full" demo paints `PrimaryForeground`, guarded by a headless test across 26 palettes.
- [x] Workspace `2353 passed / 0 failed / 14 ignored`, UI all-features `969/0/2`, Galleries `210/0/0` and `47/0/1`, SDK consumer `24/0/0`, Clippy, fmt and CPU profile `3/3` passed.
- [ ] Independent visual review of the four CPU previews, real-window and screen reader passes — `NOT_RUN`.

## ROADMAP 070 — Menu keyboard navigation and decorative labels (2026-12-10)

Source: [brief](../team/roadmap-070/BRIEF.md), [report](../team/roadmap-070/REPORT.md).

- [x] `Label::decorative` keeps presentation-only labels out of AccessKit and computed names. Labels retain their layout, paint and hit behavior. Pie and Donut keep their readable legends, and the Charts Gallery PNG matches the ROADMAP 068 baseline byte for byte. External struct literals need `decorative: false`. [Migration M17](../guides/MIGRATION.md#m17-decorative-labels-breaking-for-struct-literals-roadmap-070)
- [x] ContextMenu and DropdownMenu support host-owned keyboard focus, wrapping, typed activation and one submenu level. Overlay Gallery F6/F7 demonstrate both menus with theme rings, guarded activation and child-first dismissal.
- [x] Workspace `2349 passed / 0 failed / 14 ignored`, UI all-features `967/0/2`, Gallery packages `208/0/0` and `47/0/1`, locked SDK consumer `24/0/0`, targeted/workspace Clippy, fmt and CPU profile `3/3` passed.
- [x] Claude Opus 5.5 accepted Task B and re-reviewed Task A's data-field redesign; merged in PR #94.
- [ ] Manual Traditional Chinese IME, screen reader, real-window and GPU checks — `NOT_RUN`.

## ROADMAP 069 — IME preedit cursor, dependency hygiene, Stack extent and theme ink (2026-12-10)

Source: [brief](../team/roadmap-069/BRIEF.md), [report](../team/roadmap-069/REPORT.md).

- [ ] The M16 implementation uses grapheme ranges and a hidden preedit cursor. Normal Cargo integration is blocked because `acme-platform` needs a direct edge to the already locked `unicode-segmentation` crate. Task B is the only authorized manifest change.
- [x] Removed unused `accesskit_winit`; the lockfile loses 57 packages. The report identifies the platform value types and concrete clipboard API that still tie two crates to the runtime.
- [x] Measured a padded scrolling Stack with absolute children. The scroll extent includes trailing padding on both axes. A regression pins the existing behavior.
- [x] The watermark takes muted theme ink and supports an explicit override. Among 96 status fills in registered pack-modes, 84 use a theme token and 12 need monochrome fallback for AA. The Overlay Gallery has light/dark CPU previews.
- [ ] Normal workspace tests, Clippy and the locked SDK consumer stop at the missing dependency edge. CPU profile 3/3 and dirty-tree package audit 14/14 pass. Claude Opus 5.5 lead review pending. Manual Traditional Chinese IME, screen reader, real-window and GPU checks — `NOT_RUN`.

## ROADMAP 068 — Cascading submenus, closed Dialog hygiene and chart fidelity (2026-12-10)

Source: [brief](../team/roadmap-068/BRIEF.md), [report](../team/roadmap-068/REPORT.md).

- [x] ContextMenu and DropdownMenu support one host-selected submenu with typed parent and child actions. The Overlay Gallery exercises child activation and reopening. The low-level Menu paints a themed parent indicator.
- [x] A closed Dialog or Modal consumes no space or flex gap and exports no modal content. AccessKit focus falls back to the root when its control disappears.
- [x] Pie and Donut use slice colors for segments and legend swatches. Scatter respects dimensions and row guides. All 16 chart placeholders are guarded and the decorative pattern has an accurate label.
- [x] Workspace `2334 passed / 0 failed / 14 ignored`, workspace Clippy, fmt and CPU profile (3/3) passed. Headless previews cover the submenu in both themes and the Charts page.
- [x] Lead review P1. ContextMenu Button and Label parents and DropdownMenu Button parents expose the original name, menu popup type and expanded state. All 3 external submenu tests pass. All 3 CPU Gallery previews match their original PNGs.
- [x] Lead review P2 (resolved in ROADMAP 070 via `Label::decorative`; recorded in ROADMAP 075). Pie and Donut each export a separate visible Label named `■` per swatch. Label has no decorative hiding mechanism. Preserve the painted swatch and the readable legend when this is addressed.
- [x] Full external SDK consumer suite (24/0/0 since ROADMAP 070; recorded in ROADMAP 075): 21 passed / 1 failed / 0 ignored. The M6 migration example expects a missing focus ID to retain focus before clearing it. Task B already falls back to the root. See the [failure](../team/roadmap-068/logs/review-fix-sdk-consumer.txt).
- [ ] Low-level Menu child-panel state and hit targets, deeper submenus and submenu keyboard navigation are deferred. Claude Opus 5.5 initial review completed, fixes awaiting re-review. Manual Traditional Chinese IME, screen reader, real-window and GPU checks — `NOT_RUN`.

## ROADMAP 067 — Overlay dismissal, pointer placement, Sidebar semantics and safe Cut (2026-12-10)

Source: [brief](../team/roadmap-067/BRIEF.md), [report](../team/roadmap-067/REPORT.md).

- [x] Ctrl+X preserves the text, caret, selection and history when no clipboard is available or a write fails. Successful Cut copies the selection and remains one undo transaction.
- [x] ContextMenu accepts anchor-relative pointer coordinates and an outside-click message. The Overlay Gallery demonstrates secondary-click placement, primary item activation and Escape dismissal.
- [x] Modal accepts an opt-in backdrop-click message. Its panel blocks dismissal, and the Gallery toggle exercises the themed scrim.
- [x] Typed Sidebar navigation exports full accessible names and selected state in both collapse modes, preserving the painted labels.
- [x] Addressed both Claude Opus 5.5 lead findings. The backdrop handler preserves the Modal subtree, and the ContextMenu rustdoc describes the opt-in styling. Regression tests pin both trees. Workspace `2321 passed / 0 failed / 14 ignored`; `acme-ui --all-features` `954/0/2`.
- [ ] Lead re-review of the fixes pending. Manual Traditional Chinese IME, screen reader, real-window and GPU checks — `NOT_RUN`.

## ROADMAP 066 — x86 Intel/AMD wgpu hardening, GPU layer opacity & overlay rendering (2026-12-01)

Source: [brief](../team/roadmap-066/BRIEF.md), [report](../team/roadmap-066/REPORT.md).

- [x] `acme-render-wgpu`: x86 instance/adapter fallback (`PRIMARY | GL`, `HighPerformance -> LowPower -> None -> force_fallback_adapter`), iGPU limits (`downlevel_webgl2_defaults` + `max_non_sampler_bindings <= 4096`), capability-validated swapchains + WGSL `override surface_is_srgb`, consecutive 3-validation-error device-loss escalation, true GPU `BeginLayer`/`EndLayer` group opacity (A2), and valid `golden.rs` doctest; verified with unit tests and offscreen NVIDIA Vulkan + DX12 WARP `--ignored` pixel parity tests.
- [x] `acme-layout`: honor `TextMeasureSpec::max_lines` (`None`, `Some(0)`, `Some(n)`) across wrapping, explicit newlines, CJK, and emoji (A5).
- [x] `acme-widgets` / `acme-ui`: propagate `WidgetLayoutContext` through overlay hit testing (`build_hit_layer_with_context`, `build_hit_layer_with_context_and_scroll`), preserve Z-stacking for open `Menu`/`Popover` inside `Dialog`, paint themed modal backdrop scrim (`paint_widget_tree_with_viewport[_and_scroll]`), paint open `Menu` container/items/separators/disabled chrome from `Theme` tokens + per-item hit testing sharing `resolve_menu_geometry`, and update `ModalBuilder::backdrop` docs.
- [ ] Physical Intel/AMD GPU & Linux Mesa hardware validation; manual 注音 IME, screen reader, and real-window Gallery Modal/Menu capture — `NOT_RUN`.
- [ ] `Menu` text labels and external geometry exposure (`acme-widgets` has no `acme-text` dep and `MenuItem` items paint chrome only while `resolve_menu_geometry` stays `pub(crate)`).

## ROADMAP 065 — Audit follow-ups (2026-11-27)

Source: re-audit of `optimization-checklist-20261110.md` at `354aabe` plus a fresh
defect hunt; [brief](../team/roadmap-065/BRIEF.md), [report](../team/roadmap-065/REPORT.md).

- [x] `ModalBuilder::open`; an open Modal registers its close region through the public hit bridge; `backdrop` maps to the dialog `modal` flag.
- [x] `handle_key` ignores every key except Escape during an IME preedit (read-only fields exempt); `handle_keyboard_shortcut` reports real changes; `apps/gallery` drops a stale preedit on IME-disabled, focus loss and blur.
- [x] Scroll content extent includes trailing padding; theme JSON rejects non-hex `\u` escapes.
- [x] Four hardcoded label greys use `ColorToken::MutedForeground`; `qr_code` and twelve chart stubs carry `Placeholder:` rustdoc, enforced by `crates/acme-ui/tests/source_guards.rs`.
- [x] `LICENSE-MIT` and `LICENSE-APACHE` in every library crate, enforced by `scripts/check_package.py`; all `scripts/tests/test_*.py` run in CI.
- [x] README and status documents no longer mark IME or accessibility as Stable; one module count (204 public modules).
- [ ] Manual: Windows 注音 with Backspace/arrows during composition and after the IME is switched off mid-composition; screen reader on an open Modal; a real-window Modal through the widget bridges (no app renders one that way) — NOT_RUN.
- [x] Modal scrim and opt-in outside dismissal landed in ROADMAP 066/067. ROADMAP 068 removes closed Dialog layout space and modal accessibility content.
- [x] Overlay hit testing aligned to custom `WidgetLayoutContext` (`ROADMAP 066`); note detached overlay layout text measurement (`HYPOTHESIS`) remains unverified.
- [ ] Grapheme cursor and hidden-caret implementation in ROADMAP 069; platform dependency integration pending.
- [ ] `acme-textinput` and `acme-accessibility` depend on `acme-platform` (winit, wgpu) for input/event types and the clipboard implementation; ROADMAP 069 removes unused `accesskit_winit` and scopes the later split.
- [ ] Low-level `Menu` still needs a host-selected child panel. ROADMAP 068 adds its parent indicator and implements cascading child panels in ContextMenu and DropdownMenu.
- [x] Typed Sidebar items expose undecorated names and selected state (`ROADMAP 067`).
- [x] ROADMAP 069 resolves the watermark default from theme ink and limits monochrome status ink to fills lacking an AA token.
- [x] `action_sheet` and `image_gallery` have behaviour tests: done in ROADMAP 097, which also fixed the unused `on_select` and `columns`.
- [x] ROADMAP 068 corrects the decorative pattern label, slice colors and Scatter settings and guards the four remaining text-marker chart docs.
- [x] Ctrl+X preserves the selection on a missing clipboard or failed write (`ROADMAP 067`).
- [x] ROADMAP 069 confirms that absolute children of a padded scrolling `Stack` receive trailing padding in the scroll extent.
- [ ] `acme_render_wgpu::golden` doctest fixed (`ROADMAP 066`); remaining: wgpu `Renderer::new` accepts only a winit window behind `Any`.
- [ ] Still open from the 2026-11-10 checklist: A3 code done in ROADMAP 091 (`(0,0)` fallback) and 092 (platform adapter); screen-reader sign-off is part of E1, B1 done in ROADMAP 087 (retained Taffy tree), B3 done in ROADMAP 086 (bounded shape cache in `FontSystem`), B4 done in ROADMAP 084 (pooled layer buffers with damage regions), B6 done in ROADMAP 085 (allocation budgets gate CI; timings not gated), B5 (GPU, not measurable by the headless runner), D5, E1. C1 done in ROADMAP 090 (ADR 0007; `textarea` stays a display). C4 done in ROADMAP 089 (`CalendarDate` payload). E5 done in ROADMAP 080: chart builder contract tests. E6 done in ROADMAP 079: Gallery screenshot goldens run in CI with a bundled font. Resolved in `ROADMAP 066`: A2 (GPU layer opacity), A5 (`max_lines`). D3 done in ROADMAP 078: `wayland-scanner 0.31.11` brings `quick-xml 0.41`, so CI runs `cargo audit` with no exceptions (issue #3). D4 done in ROADMAP 075: CI runs full `cargo fmt --all -- --check` and workspace/`acme-ui` all-features Clippy with `-D warnings`.
- [x] D2: the 14 library crates are named `acmeui-*` (ROADMAP 125; see [owner decisions](owner-decisions-2026-12-15.md)).

## ROADMAP 064 — Surface finishes, segmented selection, and window lifetime (2026-11-18)

- [x] Add themed metallic and glass finishes with an opt-in solid fallback and
  a Foundation Gallery example.
- [x] Add typed SegmentedControl messages, stable item keys, disabled options,
  and an Inputs Gallery keyboard example.
- [x] Preserve runtime window requests during native close and destruction.
  Verify the sequencing with an opt-in Windows event-loop regression.
- [ ] Native screen reader, hardware DPI matrix, touch, and Traditional Chinese
  IME acceptance.

## ROADMAP 062 — WCAG AA gate across all theme packs (2026-11-17)

- [x] Every-pack gate (7 AA rows; ring/primary/status ≥ 3:1; text on hover/pressed/ghost fills ≥ 4.5; danger ink); minimal brand-preserving retune (104 values, recorded); `Button::resolve_style` paints text for the actual fill; chart marks and palette; [report](../team/roadmap-062/REPORT.md).
- [x] Follow-ups (soft badges, hover/pressed steps, primary vs info, Design System demo text token) closed in `ROADMAP 071`.
- [ ] Other packs in the real window and screen reader — NOT_RUN.

## ROADMAP 061 — Sidenav typed activation and keyboard navigation (2026-11-17)

- [x] `SidenavBuilder::on_select` / `navigate` (identical tree without a handler); Gallery F8 host (cross-section rove, skips disabled, Enter/Space confirm, Esc, guards); F6/F7/F8 mutually exclusive; `desktop`/`overlay` feature manifests fixed and checked in CI; [report](../team/roadmap-061/REPORT.md).
- [ ] Light/high-contrast and 100% scaling real-window passes, Alt+Tab blur, screen reader — NOT_RUN.

## ROADMAP 060 — Readable selected category (2026-11-17)

- [x] `Theme::selected_item_colors()` and a 7th `wcag_report` row; minimum retunes (solarized light accent_foreground; gruvbox accent light/dark); both Gallery shells paint the selected category from it with a fixed-gutter `▸`; selected ≥ 4.5:1 in all 24 pack-modes; [report](../team/roadmap-060/REPORT.md), [GUI](../team/roadmap-060/GUI.md).
- [x] 062 retuned these, as checked in ROADMAP 101:
  - solarized foreground went from 3.64/4.11 to 5.27/5.43;
  - `roadmap_062_every_pack_meets_aa_gate` gates the ring and the status colours at 3:1 and the button pairs at AA;
  - `charts/contrast_tests.rs` rejects chart marks painted with accent;
  - `gallery_unselected_and_hovered_category_text_meets_aa_all_packs` holds in every pack.
- [ ] `apps/gallery` real window and screen reader — NOT_RUN.

## ROADMAP 059 — Layout keyboard hosts polish (2026-11-16)

- [x] Snackbar release, Ctrl/Alt/Meta and auto-repeat guards, disabled-parent guard, keyboard-owner frame drawn with the `ring` token (Gallery and shared painter), zh-TW status labels, reveal margin 80 and minimal child reveal; [report](../team/roadmap-059/REPORT.md), [GUI](../team/roadmap-059/GUI.md).
- [ ] (The ring contrast was resolved in 062; see ROADMAP 101.) Inputs hosts Snackbar/frame; `focus_ring` light-theme colour; dropdown-close scroll clamp. 注音 IME, screen reader — NOT_RUN.

## ROADMAP 058 — CheckboxCards typed toggling and roving keyboard focus (2026-11-16)

- [x] Bind `on_toggle` with colon keys, add `focused`/`navigate_focus`; legacy tree unchanged. Gallery Inputs F7 host (Space toggles, repeat/modifiers ignored, reveal only when hidden), F6/F7 exclusive with RadioCards; [report](../team/roadmap-058/REPORT.md), [GUI](../team/roadmap-058/GUI.md).
- [ ] Weak focus visual on checked cards (059), ☑ glyph fallback, category contrast (060). Windows 注音 IME, screen reader, touch — NOT_RUN.

## ROADMAP 057 — Sidebar typed activation and roving keyboard navigation (2026-11-16)

- [x] Add `on_select`/`navigate`, `SidebarItem::value`/`disabled`, colon keys; legacy tree unchanged. Gallery Layout F7 host, F6/F7 mutually exclusive, reveal only when hidden; [report](../team/roadmap-057/REPORT.md), [GUI](../team/roadmap-057/GUI.md).
- [ ] Known limitation: dropdown-close scroll clamp moves content under the pointer near max scroll. Follow-ups in 059 (reveal margins), 060 (category contrast), 063 (left-aligned labels). Windows 注音 IME, screen reader, touch — NOT_RUN.

## ROADMAP 056 — NavigationMenu typed activation and roving keyboard navigation (2026-11-16)

- [x] Add `on_select`/`active_child`/`navigate`/`navigate_child`, an opt-in colon key scheme, and disabled entries that never emit; the legacy tree is unchanged. Gallery Layout host with pointer and F6/arrows/Enter/Esc; [report](../team/roadmap-056/REPORT.md).
- [ ] P2 follow-ups (scroll snap, preedit swallow and uniqueness doc are scheduled into 057); human Gallery, Windows 注音 IME, DPI/touch, GPU, screen reader — NOT_RUN.

## ROADMAP 055 — RadioCards typed selection and arrow-key navigation (2026-11-16)

- [x] Bind `on_select` to instance-keyed option Buttons (Primary/Ghost + marker), keep the passive tree without a handler, add `navigate(forward)`; Gallery Inputs demo with pointer, F6/arrows/Enter/Space/Esc; [report](../team/roadmap-055/REPORT.md).
- [ ] P2 review follow-ups (duplicate-value guard, deactivate/preedit tests, scroll-into-view, focus indicator); human Gallery, Windows 注音 IME, DPI/touch, GPU, screen reader — NOT_RUN.

## ROADMAP 054 — Calendar range highlighting (2026-11-16)

- [x] Add inclusive same-month visual ranges with reversed-endpoint normalization, build-time day validation and last-setter selection semantics; preserve passive single-day/today behavior and retained day identity through header/range changes.
- [x] Add Gallery range/clear/restore preview, measured slot alignment, pointer/theme/scale/clip tests and automated native CPU evidence; exact checks and source in [report](../team/roadmap-054/REPORT.md).
- [ ] Cross-month selection, date-cell input, month navigation and calendar accessibility semantics remain separate; human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 053 — SpeedDial directional expansion (2026-11-16)

- [x] Add Up/Down/Left/Right with existing Up default, declaration-ordered typed actions, passive fallback and retained control/focus continuity through direction and keyed instance reorders.
- [x] Add a controlled Gallery direction selector and pointer/theme/scale/clip/layout regressions; verification and automated native CPU evidence in [report](../team/roadmap-053/REPORT.md).
- [ ] Viewport anchoring and animation remain separate; human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 052 — Immediate-mode Painter, HitTestLayer, Theme JSON & backlog completion (2026-11-15)

- [x] Implement `Painter`/`Canvas`/`painter_bridge`, `HitTestLayer`/`ClickDetector`/`hit_bridge`, `HighContrastPack`, `Theme::to_json`/`from_json`, `KeyModifiers`/`KeyInput`, `LiveRegion`, `ProgressRing`, `QRCode`, charts, `DropdownMenu`, `Drawer`, `DatePicker`, `Combobox`, `SliderMarks`, `BottomNav`, `PullToRefresh`, `MobileTabBar`/`MobileDrawer`/`MobileCarousel`, and `FrameDirtyTracker`; migrate `apps/playground`, `apps/gallery`, and `apps/acme-gallery`.
- [x] Resolve all P1/P2 independent review findings (`Dialog`/`Popover`/`Table`/`DataGrid`/`Drawer`/`MobileDrawer`/clip balance/UTF-8 offsets/AA contrast/theme validation), preserve `confirm_dialog.rs`/`modal.rs`/`context_menu.rs` and `Cargo.lock`, and pass workspace/feature/consumer/package/security/CPU gates; [report](../team/roadmap-052/REPORT.md).
- [ ] Live GPU window, Windows 注音 IME, physical DPI/touch hardware, and screen-reader acceptance — NOT_RUN.

## ROADMAP 054a — ContextMenu typed item-message conversion (2026-11-14)

- [x] Prove ignored MenuItem.message / unkeyed Label regression-first; bind current item messages to instance-keyed Buttons, keep passive/disabled Labels and separators, and stabilize the dropdown Card key without public API changes.
- [x] Add conversion/focus/geometry guards and a controlled Overlay Gallery Cut/Copy/restore preview with stale-click rejection; [report](../team/roadmap-054-context-menu/REPORT.md). Execution: Codex CLI (OpenRouter nvidia/nemotron-3-ultra-550b-a55b:free) + author review.
- [ ] Human Gallery, Windows 注音 IME, physical DPI/touch, GPU, screen reader, native X11 capture and SDK CPU profile NOT_RUN.


## ROADMAP 053a — Modal typed Close conversion (2026-11-13)

- [x] Prove ignored on_close / unkeyed ✕ Label regression-first; bind current Close messages to an instance-keyed Button, keep passive Label and closable(false), and stabilize title/body/footer keys without public API changes.
- [x] Add conversion/focus/geometry guards and a controlled Overlay Gallery close/restore preview with stale-close rejection; [report](../team/roadmap-053-modal-close/REPORT.md). Execution: Codex CLI (OpenRouter nvidia/nemotron-3-ultra-550b-a55b:free) single writer + author review.
- [ ] Human Gallery, Windows 注音 IME, physical DPI/touch, GPU, screen reader, native X11 capture and SDK CPU profile NOT_RUN.

## ROADMAP 052a — ConfirmDialog typed Confirm/Cancel reachability (2026-11-13)

- [x] Prove missing Dialog content layout regression-first; include content in both layout paths and align accessibility IDs without public API changes.
- [x] Add current typed/passive control, retained focus, real geometry, Length and sibling-ID guards; [report](../team/roadmap-052-confirm-dialog/REPORT.md). Execution: Codex CLI single writer + author review. Optional Gallery preview skipped.
- [ ] Human Gallery, Windows 注音 IME, physical DPI/touch, GPU, screen reader, native X11 capture and SDK CPU profile NOT_RUN.

## ROADMAP 051 — Notification typed action/Close identity (2026-11-13)

- [x] Investigate current typed messages, distinct retained control identity/keyed reorder and optional-sibling continuity regression-first: already GREEN; preserve production conversion and existing four tests.
- [x] Add controlled Overlay Gallery action/Close/restore and stale-action guards, pointer/theme/scale/layout tests; [report](../team/roadmap-051/REPORT.md). Execution: Codex CLI single writer + author review.
- [ ] Human Gallery, Windows 注音 IME, physical DPI/touch, GPU, screen reader and native X11 CPU-window capture NOT_RUN.

## ROADMAP 050 — Collapsible typed toggle conversion (2026-11-12)

- [x] Bind current on_toggle messages to keyed header Rows only while enabled, preserving composition and host-owned open state; passive/disabled headers are excluded from retained focus without public API expansion.
- [x] Add conversion/focus and Gallery open/close/disable/enable/stale-action/theme/scale/clip/layout regressions plus native CPU evidence; exact source/checks in [report](../team/roadmap-050/REPORT.md).
- [ ] Disclosure accessibility roles, animation and generic keyboard hosting remain separate; human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 049 — Anchor typed navigation conversion (2026-11-12)

- [x] Bind existing on_navigate to instance/path-keyed Buttons for rendered parent/child links, preserving passive Label text, active marker, composition and host-owned state without public API expansion.
- [x] Add current typed-message, retained-focus/instance-reorder and Gallery pointer/theme/scale/clip/layout regressions plus native CPU evidence; exact source/checks in [report](../team/roadmap-049/REPORT.md).
- [ ] Automatic target scrolling, deeper nesting, navigation semantics and generic keyboard hosting remain separate; human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 048 — Fullscreen Close conversion (2026-11-12)

- [x] Preserve configured Close messages in instance-keyed Buttons, passive Label fallback and close_button(false); key header/body to retain body identity/focus through optional header changes, without API expansion.
- [x] Add conversion/current-message, retained focus, real layout and Gallery close/reopen/stale-message/theme/scale/clip regressions plus native CPU evidence; exact source/checks in [report](../team/roadmap-048/REPORT.md).
- [ ] Full-viewport placement, backdrop opacity painting, Escape/focus trap and human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance remain separate / NOT_RUN.

## ROADMAP 047 — Gallery toolbar paint investigation (2026-11-12)

- [x] Investigate the ROADMAP 046 toolbar clipping observation: the original first/finished PNG toolbar regions are byte-identical; expanded real-frame layout/glyph and new X11 CPU pixel comparisons do not reproduce clipping. No runtime fix is claimed.
- [x] Add toolbar paint-invariance and pointer-slot regressions through page/scroll/Tour transitions, both modes, three scales and two heights; exact local verification and native evidence in [report](../team/roadmap-047/REPORT.md).
- [ ] Human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance remain NOT_RUN; Tour spotlight/full overlay/focus behavior remains separate.

## ROADMAP 046 — Tour conversion bounds (2026-11-11)

- [x] Reject empty/invalid current steps before arithmetic or navigation conversion, retaining the keyed Elevated Card; preserve valid step content, optional callbacks and typed Previous/Next/Finish messages.
- [x] Add overflow/phantom-action, valid conversion, retained-root/layout and Gallery pointer lifecycle/theme/scale/clip regressions plus native CPU evidence; exact source/checks in [report](../team/roadmap-046/REPORT.md).
- [x] Investigate Gallery toolbar text clipping: ROADMAP 047 pixel comparison finds identical original toolbar regions and no clipping reproduction; added paint/glyph/pointer and native CPU guards. The previous differing-toolbar description is unsupported by those stored pixels; see [report](../team/roadmap-047/REPORT.md).
- [ ] Target spotlight/scroll placement, full overlay/focus behavior and human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance remain separate / NOT_RUN.

## ROADMAP 045 — PageHeader action identity (2026-11-11)

- [x] Preserve the action Row and keyed Button identities/focus when optional descriptions change or keyed headers reorder; retain existing typed messages, variants, public API and composition.
- [x] Add Gallery Save/reset/description-toggle pointer, layout/theme/scale/clip regressions and native CPU evidence; exact source and checks in [report](../team/roadmap-045/REPORT.md).
- [ ] Existing PageHeader typography/color policy and generic keyboard hosting remain separate; human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 044 — BottomNavigation typed selection conversion (2026-11-11)

- [x] Bind the existing on_select callback to instance-keyed action Buttons, preserving passive labels, selected/icon text, host-owned selection and public fields/signatures.
- [x] Cover current typed messages, retained identity/focus eligibility, real layout and Gallery pointer/theme/scale/clip behavior; exact local verification and CPU-window evidence in [report](../team/roadmap-044/REPORT.md).
- [ ] Full navigation accessibility semantics, generic keyboard host and viewport anchoring remain separate; human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 043 — AboutDialog Close message conversion (2026-11-11)

- [x] Cover converted AboutDialog controls and bind the existing on_close message to the Close Button; retain passive fallback, card/label structure, public fields/signatures and Close identity through optional-content changes.
- [x] Add a host-controlled Gallery inline-card close/restore demo, exactly-once/stale-close and theme/scale/clip/hit regressions plus native CPU pointer evidence. Exact source/checks: [report](../team/roadmap-043/REPORT.md).
- [ ] Legacy open-field visibility policy and full modal placement/focus/Escape remain separate; human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 042 — SpeedDial typed action conversion (2026-11-11)

- [x] Cover the converted SpeedDial tree and fix the existing ignored on_action callback: open configured actions become instance-keyed Buttons carrying indexed messages; passive labels, root/toggle identity and host-controlled state remain compatible.
- [x] Add Gallery open/select/close and stale-action rejection, theme/scale/clip/hit regressions and actual CPU window evidence. Exact source and checks: [report](../team/roadmap-042/REPORT.md).
- [ ] Directional expansion implemented in ROADMAP 053; animation/global overlay placement and human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance remain separate / NOT_RUN.

## ROADMAP 041 — Retained container focus and typed activation (2026-11-11)

- [x] Register existing Row/Column/Stack handlers in retained focus; expose named AccessKit Button/Focus/Click semantics and resolve exact current typed messages without coordinate synthesis or parent/child fallback.
- [x] Preserve keyed reorder/current-handler behavior and reject passive, disabled Button, missing/synthetic/foreign/partial-binding targets; add the original Gallery Focus demo with keyboard, independent child pointer, theme/scale/clip and unique hit-index regressions. See [report](../team/roadmap-041/REPORT.md) for exact verification and delivery status.
- [ ] Real platform AccessKit adapter, human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 040 — Spinner rotation and reduced motion (2026-11-11)

- [x] Replace the static foundation glyph with a themed fixed-size rotating dot composition; forward host elapsed time/reduced-motion policy through mobile_loader, retaining existing builder signatures and IDs.
- [x] Add Gallery viewport-gated scheduling and a reduced-motion toggle, preserving other timers; layout/identity/theme/clip/host-event regressions and actual CPU evidence. See [report](../team/roadmap-040/REPORT.md) for exact checks and delivery status.
- [ ] OS motion-preference detection, human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.


## ROADMAP 039 — Gallery theme-pack swatches (2026-11-11)

- [x] Show all registered pack palettes in Design System using registry colors and existing light/dark toolbar state, preserving read-only composition and stable keyed identities.
- [x] Cover registry inventory, real 360/800 px layout, mode/host-theme colors, clips and retained IDs; locked Gallery tests, strict Clippy, actual CPU profile and workspace milestone checks pass. Native light/dark evidence and exact source in [report](../team/roadmap-039/REPORT.md).
- [ ] Human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN; high-contrast packs and theme JSON import/export remain separate.

## ROADMAP 038 — DataList density (2026-11-11)

- [x] Add Compact/Default/Relaxed spacing in both orientations, preserving default geometry/content/colors; cover real layout and retained IDs across density changes and keyed instance reorders.
- [x] Add six themed Gallery comparisons, paint/clip tests and native CPU evidence; locked touched tests, strict Clippy, actual CPU profile and workspace milestone checks pass. See [report](../team/roadmap-038/REPORT.md) for exact source and delivery status.
- [ ] Human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 037 — UI minimal feature dependencies (2026-11-11)

- [x] Reproduce no-default inputs/layout build failures; declare inputs → foundations and layout → inputs, with external-consumer icon activation/Form-validation regressions and hosted minimal-feature gates.
- [x] Verify isolated inputs/layout/no-feature and full/default UI paths, Gallery and CPU evidence; see [report](../team/roadmap-037/REPORT.md) for exact source/checks and delivery status.
- [ ] Other standalone optional-feature families are not certified by this slice; human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 036 — Paper square corners (2026-11-11)

- [x] Add independent square(bool), preserve default/elevation/outline behavior, cover all corner variants, real layout and retained IDs.
- [x] Add themed/clipped Gallery comparison and automated native CPU evidence; see [report](../team/roadmap-036/REPORT.md) for exact verification/delivery status and public-field compatibility.
- [ ] Human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 035 — full sizing percentage correction (2026-11-11)

- [x] Reproduce 24000 vs 240 px root width and padded child overflow; correct Styled/Tailwind full sizing and Button.full_width to the existing fractional Percent convention, preserving explicit overrides.
- [x] Add real-layout/theme/clip Gallery evidence and behavior-change notes; see [report](../team/roadmap-035/REPORT.md) for exact verification/delivery status.
- [ ] Human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 034 — SwipeActions acceptance (2026-11-11)

- [x] Add controlled mobile swipe_actions and backend-neutral horizontal threshold state, optional keyed Archive/Delete Buttons, layout/identity tests and a 21st public mobile default contract.
- [x] Add Gallery pointer reveal/close, separate action/remove/restore, cancellation, pointer matching and F7/Enter/Delete/Escape alternative; preserve composition guard and visible-row scroll position. See [report](../team/roadmap-034/REPORT.md).
- [ ] Continuous translation/animation, general gesture/capture integration and human Gallery, Windows 注音 IME, physical DPI/multitouch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 033 — Snackbar acceptance (2026-11-11)

- [x] Extend existing toast with keyed typed action/dismiss, wrapping Unicode content, bounded real layout and retained identities; preserve duration metadata and tone icons.
- [x] Add Gallery bottom overlay with restartable expiry, independent Undo/dismiss, stale-press cancellation and click-through protection; see [report](../team/roadmap-033/REPORT.md) for local/hosted evidence.
- [ ] Global timer/overlay management, live-region semantics and animation remain separate; human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 032 — floating action button acceptance (2026-11-11)

- [x] Resume interrupted FAB work without discarding changes; support mini/normal/extended sizes, themed elevated surfaces and one typed Button action.
- [x] Add component layout/retained tests and Gallery theme/scale/clip/pointer regressions; see [report](../team/roadmap-032/REPORT.md) for verification and delivery status.
- [ ] Viewport anchoring and expandable groups remain host/follow-up work; human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 031 — render preflight and skipped-frame reliability (2026-11-10)

- [x] Reproduce dropped one-shot glyph uploads on failed surface acquisition; upload before acquire and flush skipped-frame writes.
- [x] Retry Skip/Reconfigure at a bounded deadline without requiring unrelated input; normalize background intervals and reschedule changes.
- [x] Share clip/layer structural validation across CPU/GPU before resource mutation, preserving CPU allocation budgets.
- [x] Windows real GPU/surface regression with injected Timeout/Occluded/Outdated and exact atlas readback; 275 targeted tests and strict four-crate Clippy pass.
- [x] Gallery valid-scene evidence: 36 pages × two themes × two frames; see [batch report](../team/roadmap-031/REPORT.md).
- [ ] Hosted CI and exact merged-SHA release build: current status in batch report / PR; do not infer completion from the implementation checkboxes.
- [ ] Human IME/DPI/screen-reader validation NOT_RUN; desktop capture blocked by agent-desktop host DACL validation.

## ROADMAP 030 — mobile builder contract coverage (2026-11-10)

- [x] Add named default/layout-kind/widget-and-layout-child-count contracts for all 20 public mobile modules, with a registry-driven inventory guard (historical P3 “16” count corrected: 15 mobile_* + five legacy modules).
- [x] Verify all 15 P3 Gallery examples and stable bound roots across themes/scales; run locked touched/mobile tests, strict Clippy, actual CPU profile, workspace milestone gates and native CPU smoke; see [coverage/report](../team/roadmap-030/REPORT.md).
- [ ] Legacy composite interaction/theme/runtime gaps and actual sheet dragging remain open; spinner motion implemented in ROADMAP 040, generic retained container focus/typed AccessKit activation in ROADMAP 041.
- [ ] Human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 029 — mobile sheet handle acceptance (2026-11-10)

- [x] Render a themed 36×4 rounded indicator, preserve custom width and fixed finite geometry, add retained/layout/paint tests and centered Gallery preview.
- [x] Locked touched/mobile tests, strict Clippy, actual CPU profile, workspace milestone gates and native CPU capture; see [report](../team/roadmap-029/REPORT.md).
- [ ] Drag recognition is outside this visual indicator; human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 028 — mobile action acceptance (2026-11-10)

- [x] Honour destructive/disabled states, bounded wrapping labels and stable identity; add themed Gallery actions and pointer/paint regressions.
- [x] Locked UI/Gallery/mobile tests, strict Clippy, actual CPU profile, workspace milestone gates and native CPU captures; see [report](../team/roadmap-028/REPORT.md).
- [x] Generic retained Row focus and exact typed AccessKit activation implemented in ROADMAP 041. Manual human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance remain NOT_RUN.

## ROADMAP 027 — mobile list item acceptance (2026-11-10)

- [x] Add full-width themed rows, wrapping title/detail, fixed trailing icon and stable text keys; preserve existing public fields and Row on_tap messages.
- [x] Add Gallery pointer and explicit F6 keyboard host, optional-detail/reorder demos, real-layout/retained/theme/paint-index regressions and native CPU pointer/keyboard captures.
- [x] Fix Frame→Scene dropping TextRun clips, exposed by keyboard scrolling: Scene/Gallery RED/GREEN and native toolbar pixel comparison (762 changed pixels before, 0 after). Run locked touched/mobile tests, strict Clippy, actual CPU profile and workspace milestone gates; see [report](../team/roadmap-027/REPORT.md).
- [x] Generic retained container focus and typed AccessKit activation implemented in ROADMAP 041; the Mobile page keyboard host remains Gallery-specific, and a real platform AccessKit adapter remains open.
- [ ] Manual human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 026 — mobile notification acceptance (2026-11-10)

- [x] Add responsive wrapping title/body, stable content/footer keys and separate 44 px actions; preserve the stateless builder API and semantic elevated Card.
- [x] Honour existing Card layout Style in both paths with a RED/GREEN regression. Add Gallery action/dismiss/show flows and host-owned five-second expiry with cancellation/restart tests and native timed CPU captures.
- [x] Cancel stale pointer press/hover state on asynchronous card removal; run locked widgets/UI/Gallery and mobile-only tests, strict Clippy, actual CPU profile and workspace milestone gates; see [report](../team/roadmap-026/REPORT.md).
- [ ] Manual human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 025 — mobile banner acceptance (2026-11-10)

- [x] Add full-width semantic soft status surfaces, Unicode wrapping and separate instance-keyed 44 px action/dismiss buttons; preserve the builder API.
- [x] Cover optional/public fields, four tones, narrow/wide real layout, retained IDs and Gallery pointer action/dismiss/restore; capture native CPU windows.
- [x] Locked all-feature/mobile-only UI and Gallery tests, strict Clippy, actual CPU profile and workspace milestone gates; see [report](../team/roadmap-025/REPORT.md).
- [ ] Manual human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 024 — mobile avatar acceptance (2026-11-09)

- [x] Add circular themed avatars, 32/40/56 px sizes, centered Unicode initials and an empty-name placeholder without expanding the public API.
- [x] Honour existing Label sizing and single-line alignment; paint Stack surfaces and bound aligned text to its content box. Add retained/layout/paint tests and native CPU Gallery evidence.
- [x] Locked touched/mobile-only tests, strict Clippy, actual CPU verification and workspace milestone gates; see [report](../team/roadmap-024/REPORT.md).
- [ ] Manual human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 023 — mobile chip acceptance (2026-11-09)

- [x] Add rounded semantic chip surfaces and distinct child tap/dismiss actions with instance-derived keys; preserve the builder API.
- [x] Cover optional actions, selected/empty/Unicode tags, real layout and retained identity; add Gallery filter/removal/restore demos and automated native CPU pointer captures.
- [x] Locked targeted/mobile-only tests, strict Clippy, actual CPU verification and workspace milestone gates; see [report](../team/roadmap-023/REPORT.md).
- [ ] Manual human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 022 — mobile search acceptance (2026-11-09)

- [x] Replace the placeholder Label with a real controlled TextInput, instance-derived action keys, themed rounded surface, separate search/clear actions and retained/layout regressions.
- [x] Add a keyboard/pointer/Unicode editing Gallery demo, undoable clear, composition guards, scroll clips, native CPU interaction captures and targeted/workspace gates; see [report](../team/roadmap-022/REPORT.md).
- [x] Correct TextInput style application, render baselines and stale DPI/typography shaping cache; center Gallery content-button labels. Preserve RED/GREEN evidence.
- [x] Reconcile the historical toggle/stepper/segmented Clippy blocker after the exact all-feature strict gate and current behavior suites pass; no new implementation claimed.
- [ ] Manual human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 021 — mobile loader acceptance (2026-11-09)

- [x] Audit the existing foundation spinner + optional message composition; preserve API/defaults and verify retained IDs, message omission/changes and keyed instance reorder.
- [x] Wrap long loader messages at character boundaries; make Gallery honour Label wrap/width/line-height and preserve each prepared text line's baseline offset.
- [x] Add indicator-only, short-message and narrow long-message Gallery examples, automated native CPU capture, targeted tests/strict Clippy and workspace milestone checks; see [batch report](../team/roadmap-021/REPORT.md).
- [x] Animate the foundation spinner / mobile loader through host-driven elapsed time and reduced-motion policy — completed in ROADMAP 040 with Gallery viewport scheduling; OS preference detection remains separate.
- [ ] Manual human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN.

## ROADMAP 020 — mobile determinate progress (2026-11-09)

- [x] Replace percentage-only output with a responsive themed track/fill, optional description and separate percentage text; normalize numeric edge cases.
- [x] Cover real layout, retained IDs, Gallery examples, stepper-driven updates, theme/clip/order and shaped-glyph positioning.
- [x] Correct Gallery content-label baseline alignment discovered in the automated native CPU capture; preserve RED/GREEN evidence.
- [ ] Manual human Gallery, Windows 注音 IME, physical DPI/touch, GPU and screen-reader acceptance — NOT_RUN; see [batch report](../team/roadmap-020/REPORT.md).

## ROADMAP 019 — mobile card acceptance (2026-11-08)

- [x] Audit the existing card builder; preserve title/subtitle/media ordering and elevated/outlined semantic variants.
- [x] Preserve the card text subtree's retained IDs when optional media is inserted or removed; add combination and real-layout regressions.
- [x] Add three Gallery Mobile card examples and themed, clipped surface tests; preserve parent/child paint order for interactive media.
- [ ] Manual human Gallery review, physical DPI/touch and screen-reader acceptance — NOT_RUN; see [batch report](../team/roadmap-019/REPORT.md) for automated CPU-window evidence and checks.

## ROADMAP 015 — area-based clip edges (2026-11-08)

- [x] Clip edges contribute fractional pixel area; sharp quads use the exact rect∩clip area (no double attenuation on coincident edges).
- [x] Rounded quads (fill and border) use the exact analytic rounded-quad∩clip pixel area (`clipped_quad_coverage`, ROADMAP 016 P6); images and glyphs multiply texel alpha by the clip-area mask.
- [ ] GPU renderer parity for fractional clips — NOT_RUN.

## ROADMAP 014 — AccessKit requests, analytic arcs, mobile controls (2026-11-08)

- [x] `AccessibilityAction::from_request` / `AccessibilityAdapter::handle_request`; `from_access_id` round-trips virtual ids.
- [x] Exact pixel-area coverage for corner arcs (max error 6.7e-5 vs a 512x512 reference); golden `rounded_bordered` re-blessed with measured delta.
- [x] Interactive mobile toggle, stepper and segmented control with Gallery demos and hit tests.
- [ ] Wire a real AccessKit platform adapter (e.g. accesskit_winit) to `handle_request`.
- [ ] Quiet-host CPU benchmark: the single uncontrolled run showed +12.5% median at scale 1.0.
- [x] Whole-crate `clippy -p acme-ui --all-targets -D warnings` baseline cleared (35 diagnostics, 22 files).

## ROADMAP 013 — TreeItem actions, item content walk, textinput split (2026-11-08)

- [x] TreeItem Focus/Click on every row; Expand/Collapse on rows with children; additive `AccessibilityAction::Expand/Collapse` routed as row select + arrow key.
- [x] Non-plain tree-item content walked as the item's child (unlowered; layout-ID order unchanged).
- [x] `acme-textinput/src/lib.rs` (2829 lines) split into render/caret/input/boundary and four test files; public items unchanged.
- [x] AccessKit `ActionRequest` → `AccessibilityAction` mapping and `handle_request` (ROADMAP 014); a real platform adapter is still not wired.
- [x] TreeItem presses land at the row's trailing edge (ROADMAP 014).
- [ ] Screen-reader confirmation of TreeItem actions — NOT_RUN (manual).

## ROADMAP 012 — wgpu split, atlas starvation, IME composition (2026-11-08)

- [x] `acme-render-wgpu/src/lib.rs` split into modules (lib.rs 22 lines; public paths unchanged).
- [x] Demand LRU: a glyph no longer drops when every page holds only fresh entries; starvation test un-ignored.
- [x] Preedit scrolls into view; preedit glyphs are drawn (masked in password fields); Gallery forwards the preedit cursor and clamps the candidate anchor to the field.
- [ ] Per-format allocators and mid-frame eviction of untouched pages — rejected for now (SPEC-B); revisit with measurements.
- [x] `acme-textinput/src/lib.rs` split (ROADMAP 013).
- [ ] Real Windows 注音 composition, candidate-window placement and physical DPI — NOT_RUN (manual).
- [ ] Real GPU drawing — NOT_RUN.

## ROADMAP 011 — multi-page glyph atlas (2026-11-07)

- [x] Contract (page fields, constants, `GlyphAtlasConfig`), page-granular LRU allocator, CPU pages, wgpu lazy page textures, apps on `GlyphAtlas::default()`.
- [x] wgpu upload dedup key includes page and format.
- [ ] Real GPU multi-page drawing, device-loss recovery with live pages, GPU memory/timing — NOT_RUN (no GPU; fallback adapter segfaults on this host).
- [x] Starvation when every page holds only fresh entries — fixed in ROADMAP 012.
- [ ] Per-format allocators (both formats share one (page, x, y) namespace); mid-frame eviction of untouched pages.
- [x] `acme-render-wgpu/src/lib.rs` split (ROADMAP 012).

## ROADMAP 009 — structural accessibility and exact-area CPU coverage (2026-11-07)

- [x] Virtual TreeItem / Row / ColumnHeader nodes with counts, indices, positions, selection, bounds.
- [x] CPU quad exact-area coverage (analytic + 8x8 arc supersample); DESIGN test un-ignored.
- [x] Cell bounds / layout-ID alignment — walk mirrors layout ID order (ROADMAP 010).
- [x] Tree-item content is walked and TreeItem has Focus/Click/Expand/Collapse (ROADMAP 013).
- [ ] DataGrid merged-cell spans. (Ragged rows group correctly since ROADMAP 010.)
- [x] Analytic arc area (ROADMAP 014). - [x] Area-based clip edges (ROADMAP 015).
- [x] Multi-page glyph atlas (ROADMAP 011).
- [ ] Screen-reader confirmation of TreeItem/Row/ColumnHeader — NOT_RUN (manual).

## ROADMAP 008 — interaction and accessibility follow-ups (2026-11-07)

- [x] Gallery hovered/pressed indices no longer drift after a page switch (headless tests).
- [x] TextInput `validation_message` → AccessKit invalid + description.
- [x] Table/DataGrid cells → `Role::Cell` (label/container content).
- [x] Tree item roles — virtual `TreeItem` nodes (ROADMAP 009).
- [x] Table `Row` nodes and column headers (ROADMAP 009). TextInput `description` field still not exposed.
- [x] MIGRATION.md snippets compiled by the sdk-consumer tests.
- [x] Headless benchmark smoke run in CI (no thresholds).
- [ ] Screen-reader confirmation of the new roles — NOT_RUN (manual).

## Audit reconciliation — bounded hardening (2026-11-07)

- [x] Re-verify accessibility findings: retained-bound IDs and Gallery wiring were already fixed by merged PR #8/#9; preserve the sequential compatibility APIs.
- [x] Extend retained-ID regression coverage across insertion, reorder and removal, including focus and layout bounds.
- [x] Document Rust 1.88 MSRV and 199 component source modules (excluding category `mod.rs`); module count is not a maturity claim.
- [x] Add a font-independent regression that automatic overflow eviction waits for `begin_frame` (full clear, not per-glyph LRU). Explicit `evict_stale`/`clear` stay immediate (ROADMAP 006 contract).
- [x] Inspect PR #6: already merged, including lockfile hardening; no historical branch update needed.
- [x] Reconcile with merged PR #12: preserve benchmark work, pressure/overflow-triggered frame-boundary eviction and the 600-frame lifecycle suite.
- [ ] Manual Gallery/visual, 注音 IME, physical DPI, GPU failover and screen-reader checks — NOT_RUN in this batch.

## SDK production hardening — batch-002 (2026-11-07)

- [x] Integrate PR #5 (focus navigation) and PR #6 (CPU renderer fallback).
- [x] Explicit renderer backend policy with unit tests (`RenderBackendPreference`).
- [x] `run()` reports `NoWindows` / `Renderer` failures instead of `Ok(())`.
- [x] Deterministic CPU golden pixel tests.
- [x] ROADMAP 006 bounded atlas-lifecycle follow-up: reject invalid CPU scenes before changing glyph caches; add dual-format cache/painter-order regressions (docs/team/cpu-atlas-atomic/REPORT.md). Gallery/GPU baselines and measured performance remain open.
- [x] ROADMAP 006: headless benchmark runner with statistics/JSON and methodology (docs/guides/BENCHMARKS.md); atlas lifecycle tests and deferred mid-frame eviction fix (docs/team/roadmap-006/REPORT.md). Gallery/GPU screenshot goldens and GPU timing remain NOT_RUN.
- [x] Crate metadata, external consumer example + CI job, SDK guide.
- [x] ROADMAP 007: packageable crates (check_package.py in CI), LICENSE files + cargo-deny license policy in CI, MIGRATION.md, RELEASE.md (docs/team/roadmap-007/REPORT.md). Publish, version bump and crate-name collision are owner decisions.
- [x] acme-ui test warnings removed.
- [ ] Native runtime check of fatal paths (no-window, forced CPU failure) — NOT_RUN.
- [x] ROADMAP 003: Gallery layout and accessibility use retained NodeIds (see docs/team/roadmap-003/REPORT.md).
- [x] ROADMAP 003 follow-up: V2 Showcase and Playground frame layouts use retained IDs; fix Showcase duplicate keys and Playground stale-index panic (docs/team/retained-apps/REPORT.md).
- [ ] Retained-app follow-up: native visual/physical-DPI checks for V2 Showcase and Playground; headless frame tests do not establish manual acceptance.
- [x] ROADMAP 004: keyboard focus keyed by stable identity; core control semantics (docs/team/roadmap-004/REPORT.md).
- [x] ROADMAP 005 (automated part): DPI matrix and IME geometry tests; 3 IME bugs and 2 TextInput field bugs fixed (docs/team/roadmap-005/REPORT.md).
- [ ] ROADMAP 005 (manual): 注音 sessions at 100/125/150/200 % — human sign-off still required.
- [ ] Follow-ups (hover/press drift, validation text, Table/DataGrid cells done in ROADMAP 008; Tree item roles open): preedit scroll fixed in ROADMAP 012; CPU sharp-corner coverage (ignored test).

## Retained-tree invalidation (bounded local patch)

- [x] Detect child insertion/removal/reorder and invalidate the owning node.
- [x] Propagate reconciliation layout changes to ancestors, preserving stable IDs.
- [x] Verify unchanged frames remain clean and invalid input preserves dirty state.
- [x] Run headless core tests, Clippy and the reproducible reorder example.
- [x] Guard readonly undo/redo and make selected word deletion undoable.
- [x] Wire Gallery history shortcuts and test the actual event handler flow.
- [x] Run full Windows GNU workspace check/build/tests, all features, formatting
  and changed-file Clippy validation with existing Rust 1.94.1.
- [ ] Historical patch-wide pinned Rust 1.88 / cross-platform evidence: see later team reports and current CI; this batch runs targeted Linux checks only.
- [ ] Gallery visual validation remains pending. The retained tree drives layout/accessibility IDs since ROADMAP 003.

Evidence and scope: [retained-tree-invalidation.md](../reports/retained-tree-invalidation.md).

## AcmeUI design Skill scope (2026-07-23)

- [x] Allow `acmeui-native-design` to guide general Rust, GPUI, and Web UI projects.
- [x] Route WidgetNode/wgpu/winit implementation rules only to AcmeUI-Native targets.
- [x] Preserve each non-AcmeUI project's existing component model and validation commands.

## Documentation and visual identity (2026-07-23)

- [x] Add an original, text-free README hero illustration for the declarative UI → GPU rendering story.
- [x] Clearly distinguish generated concept art from the real Gallery capture in both English and Traditional Chinese documentation.
- [x] Optimize the project-bound hero as WebP and validate its dimensions, size, and Markdown references.

## P0
- [x] Workspace and CI
- [x] Compile-time baseline
- [x] winit window
- [x] wgpu bootstrap
- [x] Resize and surface recovery
- [x] DPI coordinate types
- [x] Paint command list
- [x] Rectangle batching
- [x] Rounded rectangle and border rendering
- [x] Clip stack
- [x] Text rendering
- [x] Stable NodeId
- [x] Reconciliation
- [x] Dirty propagation
- [x] Taffy integration
- [x] Row, Column, Stack and Scroll layout
- [x] Layout snapshots
- [x] cosmic-text shaping
- [x] Glyph atlas
- [x] CJK fallback
- [x] Hit testing
- [x] Pointer events
- [x] Capture-target-bubble event propagation
- [x] Focus manager
- [x] Keyboard traversal
- [x] Label
- [x] Button
- [x] Card
- [x] Separator
- [x] ScrollView
- [x] Light and Dark theme
- [x] Gallery

## P1
- [x] TextInput (cursor, selection, clipboard, IME preedit, password)
- [x] Clipboard (arboard integration in acme-platform)
- [x] Traditional Chinese IME (architecture + Gallery demo + caret geometry wiring; **manual 注音 validation still pending**)
- [x] Tooltip
- [x] Popover
- [x] Menu
- [x] Dialog
- [x] AccessKit
- [x] acme-devtools crate (FrameMetrics, WidgetTreeDump, LayoutInspector, RenderDiagnostics)
- [x] apps/benchmark (layout, reconciliation, frame build microbenches; no CI thresholds yet)
- [x] apps/playground (interactive widget testing app)

## P2
- [x] VirtualList (virtual scrolling, visible range calculation)
- [x] Tree (hierarchical items with depth, expand/collapse, activation)
- [x] Table (columns with titles, rows of cells, header toggle)
- [x] DataGrid (sortable columns, row selection, grid role)
- [x] Animation (tween engine, easing, looping, yoyo)
- [x] Multi-window (WindowId, per-window state, close handling, tests)
- [x] Surface recreation automated test (pure state machine + atlas invalidation contract + `on_gpu_recovered` hook)

## Remaining / next
- [x] Navigation widgets (NavRail, Sidebar, TabBar, Breadcrumb)
- [x] Gallery Data category real Tree/Table/DataGrid/VirtualList demos
- [x] Real wgpu device-lost detection (`set_device_lost_callback` + uncaptured Internal/OOM)
- [x] Interactive Gallery Data/Nav demos (Tree/Table/VL/Nav state machines)
- [x] Manual validation checklists documented (`docs/guides/MANUAL_VALIDATION.md`) — **human sign-off still open**
- [ ] Manual Traditional Chinese 注音 IME validation on Windows (checklist B)
- [ ] Manual GPU device-loss recovery on Windows (checklist A)
- [ ] Manual DPI interaction at 125/150/200% Windows scaling
- [x] Glyph atlas stale detection and full-clear eviction when full (not per-glyph LRU); mid-frame eviction deferred to `begin_frame`
- [ ] Benchmark headless CI thresholds
- [x] Pixel regression: CPU-renderer text-free goldens (batch-002); Gallery screenshot goldens with a bundled font (ROADMAP 079)

## P3 — Mobile component real implementations (CBM audit 2026-07-21)

> Historical CBM task list: current `mobile_*` files now contain builders; the
> old blanket label-passthrough claim is obsolete. Unchecked items below remain
> acceptance follow-ups, not proof that the implementation is absent. Re-audit
> interaction and test coverage before marking them complete.

- [x] mobile_button — sized variants (sm/md/lg), disabled state, on_press message; 36/44/52px touch heights, Gallery page, and hit-index regression tests (2026-07-23)
- [x] mobile_card — title + subtitle + optional media slot + elevated/outlined semantic variants; retained-ID regression, layout tests and Gallery demos (ROADMAP 019). Native shadows are outside this slice; manual hardware acceptance remains NOT_RUN.
- [x] mobile_toggle — switch track + thumb, checked state, on_change; ROADMAP 014 behavior/hit/accessibility/mutation evidence preserved, historical Clippy gate reverified PASS in ROADMAP 022. Manual hardware acceptance remains NOT_RUN.
- [x] mobile_stepper — minus/plus buttons, value and min/max clamp; ROADMAP 014 behavior/hit/accessibility/mutation evidence preserved, historical Clippy gate reverified PASS in ROADMAP 022. Manual hardware acceptance remains NOT_RUN.
- [x] mobile_progress — responsive determinate bar (value/total) + optional label; numeric boundaries, retained IDs and Gallery demos/tests (ROADMAP 020). Manual hardware acceptance remains NOT_RUN.
- [x] mobile_loader — foundation spinner + optional wrapping message; retained-ID/layout/paint tests and Gallery demos (ROADMAP 021), clock-driven rotation/reduced-motion policy and Gallery viewport scheduling (ROADMAP 040); manual hardware acceptance is NOT_RUN.
- [x] mobile_search — rounded themed TextInput + search icon/action + clear button; controlled query, input marker, retained/layout/host-event tests and native CPU Gallery evidence (ROADMAP 022). Manual hardware acceptance remains NOT_RUN.
- [x] mobile_segmented — selected N-segment row and on_select; ROADMAP 014 behavior/hit/accessibility/mutation evidence preserved, historical Clippy gate reverified PASS in ROADMAP 022. Manual hardware acceptance remains NOT_RUN.
- [x] mobile_chip — compact themed tag, selected marker and optional close action; separate tap/dismiss messages, retained/layout tests and native CPU Gallery evidence (ROADMAP 023). Manual hardware acceptance remains NOT_RUN.
- [x] mobile_avatar — circular themed initials / neutral empty-name placeholder, 32/40/56 px variants; retained/layout/paint tests and native CPU Gallery evidence (ROADMAP 024). Actual image loading is outside this builder; manual hardware acceptance remains NOT_RUN.
- [x] mobile_banner — full-width themed soft alert with icon, wrapping text and optional independent action/dismiss; retained/layout/Gallery tests and native CPU evidence (ROADMAP 025). Manual hardware acceptance remains NOT_RUN.
- [x] mobile_notification — themed toast-style card with wrapping title/body, separate actions and Gallery host-owned auto-dismiss/hint; retained/layout/timer tests and native CPU captures (ROADMAP 026). The stateless component schedules no timer itself; manual hardware acceptance remains NOT_RUN.
- [x] mobile_list_item — responsive themed title/detail row with optional fixed trailing icon and on_tap; retained/layout/Gallery pointer/keyboard tests and native CPU evidence (ROADMAP 027). Framework-wide Row focus/typed semantics remain open; manual hardware acceptance is NOT_RUN.
- [x] mobile_action — themed tappable Row with bounded icon, wrapping stable label, destructive/disabled states and Gallery pointer evidence (ROADMAP 028). Generic Row focus/typed semantics and manual hardware acceptance remain open.
- [x] mobile_sheet_handle — themed 36×4 rounded visual indicator, optional custom width, fixed/finite geometry, retained/layout/Gallery tests and native CPU capture (ROADMAP 029). Actual dragging is outside this decoration; manual hardware acceptance remains NOT_RUN.
- [x] Unit tests for all public mobile modules: builder defaults, layout kind and widget/layout child counts (ROADMAP 030). Historical “16” count corrected to 20 public modules: 15 P3 mobile_* builders plus five legacy composites; this coverage does not certify their interaction/runtime completeness.

## P4 — New mobile components (gap analysis)

- [x] FloatingActionButton (FAB) — circular elevated button, mini/normal/extended; existing float_button builder, retained/layout/typed actions and native CPU Gallery evidence (ROADMAP 032). Viewport anchoring is host-owned; manual hardware acceptance remains NOT_RUN.
- [x] Snackbar — existing overlay::toast with wrapping message, optional independent action/dismiss, and Gallery bottom placement/auto-dismiss (ROADMAP 033). Stateless builder; host owns visibility/deadlines. Manual hardware acceptance remains NOT_RUN.
- [x] SwipeActions — controlled swipe-to-reveal Delete/Archive on list content, threshold state and native CPU Gallery pointer/keyboard tests (ROADMAP 034). Actions require separate activation; host owns pointer routing. Continuous translation/animation and manual hardware acceptance remain open.
- [ ] MobileTabBar — top scrollable tab strip with badge support (checked 2026-12-15: `mobile_tab_bar.rs` is a plain row of buttons, with no scrolling or badges)
- [x] MobileDrawer — side navigation drawer with overlay scrim — checked 2026-12-15: `mobile/mobile_drawer.rs`, test `mobile_drawer_scrim_fills_stack_and_dispatches_close_on_click`.
- [x] MobileCarousel — horizontal paging with dot indicators — checked 2026-12-15: button paging and clickable dots, test `mobile_carousel_renders_active_slide_and_controls`. There is no swipe paging.
- [ ] MobileRefreshIndicator — pull-to-refresh spinner overlay (extend pull_to_refresh)

## P5 — Architecture & quality improvements (CBM audit)

- [x] Correct inputs/layout optional-feature dependencies (observed during ROADMAP 036): inputs now implies foundations, layout implies inputs; isolated feature suites, public consumer regressions and hosted CI added (ROADMAP 037). Other standalone feature families remain unaudited.

- [x] Reconcile `Styled::w_full()` and related full sizing helpers with fractional `Length::Percent(1.0)`; correct Button.full_width, regressions and Gallery evidence (ROADMAP 035). Engine units unchanged; screen helpers remain parent-relative.

- [x] Decompose acme-gallery `frame()` into named phase helpers (`apps/acme-gallery/src/frame.rs`, 298 → 17 lines; 34 Scenes byte-identical) — ROADMAP 076. `apps/gallery` `frame()` 196 → 9 lines (`apps/gallery/src/frame_phases.rs`, 216 frame states byte-identical) — ROADMAP 081. `apps/acme-gallery` `render_content_painter` split into per-widget painters in `content_painter.rs` (3,496 frame states byte-identical) — ROADMAP 082.
- [ ] Increase trait abstraction (only 27 IMPLEMENTS edges across 4343 symbols)
- [x] Add Gallery "Mobile" page for all 15 P3 mobile_* builders — examples/evidence through ROADMAP 029; complete presence and retained-root inventory verified in ROADMAP 030. This does not claim demos or interaction acceptance for the five other legacy mobile composites.
- [x] Add `#[cfg(test)]` coverage for overlay/layout/chart builder conversions — charts completed in ROADMAP 080 (`charts/builder_tests.rs`: defaults, layout kind, child counts and key stability for all 20 chart builders, no font or GPU); SpeedDial converted action messages, retained toggle and real layout covered in ROADMAP 042; AboutDialog typed Close messages and optional-content identity covered in ROADMAP 043. BottomNavigation indexed typed selection and retained focus eligibility covered in ROADMAP 044. PageHeader action identity/focus through optional descriptions covered in ROADMAP 045. Tour invalid-step bounds, valid typed navigation and keyed-root layout covered in ROADMAP 046. Fullscreen Close messages, passive/hidden controls and body focus through optional header changes covered in ROADMAP 048. Anchor rendered parent/child href messages and retained focus covered in ROADMAP 049. Collapsible current typed toggle/disabled headers and retained focus covered in ROADMAP 050. Notification typed action/Close identity covered in ROADMAP 051. Modal typed Close messages, passive/hidden controls and title/body identity covered in ROADMAP 053. ContextMenu typed item messages, passive/disabled items, separators and anchor identity covered in ROADMAP 054. Other builders remain separate.
- [ ] Evaluate extracting `acme-gesture` crate for swipe/drag/long-press recognition
- [x] Document public component-module inventory in both READMEs (200 after ROADMAP 034; counted from eight category mod.rs declarations, excluding test/support modules; does not imply interactive completeness). Historical pre-SwipeActions count was 199.

## P6 — shadcn/ui alignment (2026-07-21)

> Coverage: 57/57 shadcn/ui components now mapped. 6 new components added this pass.

### Newly added (this pass)
- [x] FormField (`inputs/form_field.rs`) — label + description + error + control wrapper
- [x] ToggleGroup (`inputs/toggle_group.rs`) — single/multiple toggle selection
- [x] InputOTP (`inputs/input_otp.rs`) — individual character boxes for OTP entry
- [x] DateRangePicker (`inputs/date_range_picker.rs`) — start/end date range selection
- [x] Resizable (`layout/resizable.rs`) — draggable panel resizing (horizontal/vertical)
- [x] Sidebar (`layout/sidebar.rs`) — collapsible sidebar with variants (sidebar/floating/inset)

### Already covered (existing components map to shadcn/ui)
- [x] Accordion → foundations/accordion
- [x] Alert → foundations/alert
- [x] Alert Dialog → overlay/confirm_dialog
- [x] Aspect Ratio → foundations/aspect_ratio
- [x] Avatar → foundations/avatar
- [x] Badge → foundations/badge
- [x] Breadcrumb → layout/breadcrumb
- [x] Button → widgets/button
- [x] Calendar → foundations/calendar
- [x] Card → widgets/card
- [x] Carousel → browser/carousel
- [x] Chart → charts/* (21 chart types)
- [x] Checkbox → inputs/checkbox
- [x] Collapsible → foundations/collapsible
- [x] Combobox → inputs/combobox
- [x] Command → overlay/command_palette
- [x] Context Menu → overlay/context_menu
- [x] Data Table → widgets/datagrid
- [x] Date Picker → inputs/date_picker
- [x] Dialog → overlay/modal
- [x] Drawer → overlay/drawer
- [x] Dropdown Menu → overlay/dropdown_menu
- [x] Empty → foundations/empty_state
- [x] Form → layout/form
- [x] Hover Card → overlay/hover_card
- [x] Input → widgets/text_input
- [x] Input OTP → inputs/pin_input + inputs/input_otp
- [x] Kbd → foundations/kbd
- [x] Label → widgets/label
- [x] Menubar → desktop/menubar
- [x] Navigation Menu → layout/navigation_menu
- [x] Pagination → layout/pagination
- [x] Popover → widgets/popover
- [x] Progress → foundations/progress
- [x] Radio Group → inputs/radio
- [x] Resizable → layout/split_panel + layout/resizable
- [x] Scroll Area → layout/scroll_area
- [x] Select → inputs/select
- [x] Separator → foundations/divider
- [x] Sheet → overlay/drawer
- [x] Sidebar → desktop/sidenav + layout/sidebar
- [x] Skeleton → foundations/skeleton
- [x] Slider → inputs/slider + inputs/range_slider
- [x] Sonner → overlay/toast
- [x] Spinner → foundations/spinner
- [x] Status → foundations/status_dot
- [x] Switch → inputs/switch
- [x] Table → widgets/table
- [x] Tabs → layout/tabs
- [x] Tag → foundations/tag
- [x] Textarea → inputs/textarea
- [x] Toast → overlay/toast
- [x] Toggle → inputs/toggle_button
- [x] Toggle Group → inputs/button_group + inputs/toggle_group
- [x] Tooltip → widgets/tooltip

### Remaining enhancements
- [ ] Add Gallery page showcasing shadcn-aligned components
- [ ] Add async search to Combobox (command-style filtering)
- [x] Add same-month range mode to Calendar (inclusive visual range highlight), with validation, retained identity, equal weekday/day slots and Gallery pointer/theme/scale/clip/CPU evidence (ROADMAP 054). Cross-month selection and date-cell input remain separate.
- [ ] Add drag-and-drop reordering to Data Table
- [x] Add keyboard navigation to Sidebar and Navigation Menu — checked 2026-12-15: ROADMAP 056 and 057, tests `sidebar_navigate_wraps_and_skips_disabled` and `navigation_menu_navigate_wraps_skips_disabled_and_handles_empty_unknown`.

## P7 — Ant Design alignment (2026-07-22)

> Coverage: 70/70 Ant Design 5.x components now mapped. 7 new components added this pass.

### Newly added (this pass)
- [x] Anchor (`layout/anchor.rs`) — page anchor navigation with nested items
- [x] QRCode (`foundations/qr_code.rs`) — scannable QR code (placeholder until ROADMAP 109)
- [x] Tour (`overlay/tour.rs`) — guided tour / onboarding steps
- [x] Affix (`layout/affix.rs`) — sticky/fixed positioning wrapper
- [x] FloatButton (`overlay/float_button.rs`) — floating action button (FAB)
- [x] Notification (`overlay/notification.rs`) — desktop notification overlay
- [x] Typography (`foundations/typography.rs`) — Title/Paragraph/Text formatting

### Already covered (existing components map to Ant Design)
- [x] Button → widgets/button
- [x] Icon → foundations/icon
- [x] Typography (partial) → foundations/text_block + foundations/typography
- [x] Divider → foundations/divider
- [x] Flex → foundations/flex
- [x] Grid → layout/grid
- [x] Layout → layout/* (multiple)
- [x] Space → foundations/spacer
- [x] Splitter → layout/split_panel + layout/resizable
- [x] Breadcrumb → layout/breadcrumb
- [x] Dropdown → overlay/dropdown_menu
- [x] Menu → desktop/menubar + overlay/dropdown_menu
- [x] Pagination → layout/pagination
- [x] Steps → layout/stepper
- [x] Tabs → layout/tabs
- [x] AutoComplete → inputs/autocomplete
- [x] Cascader → inputs/cascader
- [x] Checkbox → inputs/checkbox
- [x] ColorPicker → inputs/color_picker
- [x] DatePicker → inputs/date_picker + date_range_picker
- [x] Form → layout/form + inputs/form_field
- [x] Input → widgets/text_input
- [x] InputNumber → inputs/number_input
- [x] Mentions → inputs/mentions
- [x] Radio → inputs/radio
- [x] Rate → inputs/rating
- [x] Select → inputs/select
- [x] Slider → inputs/slider + range_slider
- [x] Switch → inputs/switch
- [x] TimePicker → inputs/time_picker
- [x] Transfer → inputs/transfer
- [x] TreeSelect → inputs/tree_select
- [x] Upload → inputs/file_upload
- [x] Avatar → foundations/avatar
- [x] Badge → foundations/badge
- [x] Calendar → foundations/calendar
- [x] Card → widgets/card
- [x] Carousel → browser/carousel
- [x] Collapse → foundations/accordion + collapsible
- [x] Descriptions → foundations/descriptions
- [x] Empty → foundations/empty_state
- [x] Image → desktop/image_view + browser/lightbox
- [x] List → foundations/list
- [x] Popover → widgets/popover + overlay/hover_card
- [x] Segmented → inputs/segmented_control
- [x] Statistic → foundations/statistic
- [x] Table → widgets/table + datagrid
- [x] Tag → foundations/tag
- [x] Timeline → foundations/timeline
- [x] Tooltip → widgets/tooltip
- [x] Tree → widgets/tree
- [x] Alert → foundations/alert
- [x] Drawer → overlay/drawer
- [x] Message → overlay/toast
- [x] Modal → overlay/modal
- [x] Popconfirm → overlay/confirm_dialog
- [x] Progress → foundations/progress
- [x] Result → foundations/result
- [x] Skeleton → foundations/skeleton
- [x] Spin → foundations/spinner
- [x] Watermark → foundations/watermark

### Remaining enhancements
- [x] Real QR code rendering: `qr_code` encodes and paints a scannable code (ROADMAP 109).
- [x] Tour target highlighting: the Gallery outlines the current step's target (ROADMAP 108) and scrolls it into view on a step change (ROADMAP 111).
- [ ] Affix scroll listener (toggle fixed on scroll position)
- [x] FloatButton group (expandable multiple FABs) — checked 2026-12-15: provided by `overlay/speed_dial.rs` (ROADMAP 042 and 053), test `speed_dial_closed_shows_only_fab`.
- [x] Notification auto-dismiss timer integration: the Gallery's desktop notification now expires after its `duration_secs` (ROADMAP 105). The component stays stateless.

## P8 — MUI (Material UI) alignment (2026-07-22)

> Coverage: 60/60 MUI components now mapped. 7 new components added this pass.

### Newly added (this pass)
- [x] Backdrop (`overlay/backdrop.rs`) — overlay scrim behind modals/dialogs
- [x] SpeedDial (`overlay/speed_dial.rs`) — expandable FAB with multiple actions
- [x] ImageList (`layout/image_list.rs`) — image grid/masonry layout
- [x] AppBar (`layout/app_bar.rs`) — top application bar with title/actions
- [x] Paper (`layout/paper.rs`) — elevated surface container with elevation levels
- [x] TextField (`inputs/text_field.rs`) — multi-variant input (outlined/filled/standard)
- [x] BottomNavigation (`layout/bottom_navigation.rs`) — desktop bottom navigation bar

### Already covered (existing components map to MUI)
- [x] Autocomplete → inputs/autocomplete
- [x] Button → widgets/button
- [x] Button Group → inputs/button_group
- [x] Checkbox → inputs/checkbox
- [x] Floating Action Button → overlay/float_button
- [x] Radio Group → inputs/radio
- [x] Rating → inputs/rating
- [x] Select → inputs/select
- [x] Slider → inputs/slider + range_slider
- [x] Switch → inputs/switch
- [x] Toggle Button → inputs/toggle_button + toggle_group
- [x] Transfer List → inputs/transfer
- [x] Avatar → foundations/avatar
- [x] Badge → foundations/badge
- [x] Chip → foundations/chip
- [x] Divider → foundations/divider
- [x] Icons → foundations/icon
- [x] List → foundations/list
- [x] Table → widgets/table + datagrid
- [x] Tooltip → widgets/tooltip
- [x] Typography → foundations/typography
- [x] Alert → foundations/alert
- [x] Dialog → overlay/modal
- [x] Progress → foundations/progress
- [x] Skeleton → foundations/skeleton
- [x] Snackbar → overlay/toast
- [x] Bottom Navigation (mobile) → mobile/bottom_nav
- [x] Breadcrumbs → layout/breadcrumb
- [x] Drawer → overlay/drawer
- [x] Link → foundations/link
- [x] Menu → desktop/menubar + overlay/dropdown_menu
- [x] Pagination → layout/pagination
- [x] Stepper → layout/stepper
- [x] Tabs → layout/tabs
- [x] Box → foundations/flex
- [x] Container → layout/section
- [x] Grid → layout/grid
- [x] Stack → widgets/stack
- [x] Modal → overlay/modal
- [x] Popover → widgets/popover
- [x] Textarea Autosize → inputs/textarea
- [x] Accordion → foundations/accordion
- [x] Card → widgets/card
- [x] Toolbar → layout/toolbar

### Remaining enhancements
- [ ] Real image rendering in ImageList (currently placeholder labels)
- [x] SpeedDial directional expansion (up/down/left/right), preserving the default Up layout and current typed actions; Gallery direction selector, retained focus and layout/paint/pointer checks (ROADMAP 053). Viewport placement and animation remain separate.
- [ ] AppBar scroll-hide behavior
- [ ] TextField input masking and adornments (leading/trailing icons)
- [x] Paper square variant (no border radius), independent of elevation; real layout/retained/Gallery checks and native CPU evidence (ROADMAP 036). Existing shadow approximation and manual acceptance remain separate.

## P9 — Radix UI alignment (2026-07-22)

> Coverage: all Radix primitives + Radix Themes components now mapped. 7 new components added this pass.
> Radix emphasizes unstyled accessible primitives; our a11y layer (acme-accessibility) already covers the core.

### Newly added (this pass)
- [x] VisuallyHidden (`foundations/visually_hidden.rs`) — visually hidden but screen-reader accessible
- [x] LiveRegion (`foundations/live_region.rs`) — aria-live region for screen reader announcements
- [x] CheckboxCards (`inputs/checkbox_cards.rs`) — card-style checkbox selection group
- [x] RadioCards (`inputs/radio_cards.rs`) — card-style radio selection group
- [x] DataList (`foundations/data_list.rs`) — key-value pair data display
- [x] Inset (`layout/inset.rs`) — content inset within a surface
- [x] Code (`foundations/code.rs`) — inline and block code display

### Already covered (existing components map to Radix primitives/themes)
- [x] Checkbox → inputs/checkbox
- [x] Form → layout/form + inputs/form_field
- [x] Label → widgets/label
- [x] Radio Group → inputs/radio
- [x] Select → inputs/select
- [x] Slider → inputs/slider
- [x] Switch → inputs/switch
- [x] Textarea → inputs/textarea
- [x] Toggle → inputs/toggle_button
- [x] Toggle Group → inputs/toggle_group
- [x] Alert Dialog → overlay/confirm_dialog
- [x] Aspect Ratio → foundations/aspect_ratio
- [x] Avatar → foundations/avatar
- [x] Collapsible → foundations/collapsible
- [x] Context Menu → overlay/context_menu
- [x] Dialog → overlay/modal
- [x] Dropdown Menu → overlay/dropdown_menu
- [x] Hover Card → overlay/hover_card
- [x] Navigation Menu → layout/navigation_menu
- [x] Popover → widgets/popover
- [x] Scroll Area → layout/scroll_area
- [x] Toast → overlay/toast
- [x] Toolbar → layout/toolbar
- [x] Tooltip → widgets/tooltip
- [x] Accessible Icon → foundations/icon
- [x] Badge → foundations/badge
- [x] Callout → foundations/callout
- [x] Card → widgets/card
- [x] Container → layout/section
- [x] Em/Strong/Sub/Sup → foundations/typography (TextType)
- [x] Flex → foundations/flex
- [x] Grid → layout/grid
- [x] Heading → foundations/typography (TitleLevel)
- [x] Kbd → foundations/kbd
- [x] Link → foundations/link
- [x] Progress → foundations/progress
- [x] Quote → foundations/quote
- [x] Segmented Control → inputs/segmented_control
- [x] Separator → foundations/divider
- [x] Skeleton → foundations/skeleton
- [x] Spinner → foundations/spinner
- [x] Table → widgets/table
- [x] Tabs → layout/tabs
- [x] Text → foundations/typography
- [x] Theme → acme-theme crate

### Remaining enhancements
- [x] Wire LiveRegion politeness into the acme-accessibility tree builder (Label `live` → AccessKit live attribute; screen-reader announcement NOT_RUN)
- [x] Give VisuallyHidden an accessibility-tree treatment: exported as a Label, takes no layout space (ROADMAP 088)
- [x] RadioCards typed selection + arrow-key navigation (ROADMAP 055)
- [x] CheckboxCards keyboard navigation (arrow keys) — checked 2026-12-15: `navigate_focus` (ROADMAP 058), test `checkbox_cards_navigate_focus_wraps_and_handles_none_and_empty`.
- [x] DataList density variants (compact/default/relaxed), both orientations with default compatibility, real layout/retained regressions and Gallery comparisons (ROADMAP 038).
- [ ] Code syntax highlighting integration
- [ ] Inset clip variants (rounded corners matching parent)

## P10 — gpui-component absorption (2026-07-22)

> Absorbed strengths from longbridge/gpui-component, re-implemented in AcmeUI Native
> builder-pattern style. NO GPUI dependency added (per AGENTS.md constraint).
> No hardcoded theme colors; all components use semantic variants/tones.

### Newly added (this pass)
- [x] CopyButton (`foundations/copy_button.rs`) — copy text with idle/copied feedback state
- [x] Indicator (`foundations/indicator.rs`) — status dot (online/offline/busy/away) + ping + label
- [x] ProgressRing (`foundations/progress_ring.rs`) — circular/radial progress (complements linear)
- [x] InputGroup (`inputs/input_group.rs`) — input with prefix/suffix/leading/trailing addons
- [x] SkeletonShape (`foundations/skeleton_shape.rs`) — loading placeholder (text/circle/rect/rounded)
- [x] SliderMarks (`inputs/slider_marks.rs`) — slider with labeled tick marks
- [x] KbdCombo (`foundations/kbd_combo.rs`) — keyboard shortcut combination display (Ctrl+Shift+P)

### gpui-component strengths absorbed
- Clipboard copy-with-feedback pattern → CopyButton
- Rich status indicator (vs plain status_dot stub) → Indicator
- Circular progress variant → ProgressRing
- Input with addons (prefix/suffix) → InputGroup
- Skeleton shape variants → SkeletonShape
- Marked slider for precise selection → SliderMarks
- Keyboard shortcut display → KbdCombo

### Already covered (gpui-component components we already had)
- [x] accordion, alert, avatar, badge, breadcrumb, button, calendar
- [x] checkbox, collapsible, context_menu, date_picker
- [x] description_list → foundations/descriptions
- [x] dock → desktop/dock
- [x] dropdown_menu, form, icon, image, input, kbd, label, list, menu, modal
- [x] notification, number_input, popover, progress, radio, resizable
- [x] scrollable → layout/scroll_area
- [x] select, sidebar, skeleton, slider, switch, tab, table, text, toggle, tooltip
- [x] webview → browser/web_frame

### Remaining enhancements
- [x] CopyButton real clipboard write — ROADMAP 077: the Overlay Gallery Foundations demo writes through a host-owned seam over `acme_platform::Clipboard`; the widget stays a pure message emitter. Real-window paste into another app NOT_RUN.
- [ ] Indicator ping animation (wire to acme-animation tween)
- [x] ProgressRing SVG-style arc rendering — checked 2026-12-15: `painter.ring` and `arc_segments`, test `progress_ring_canvas_paints_track_and_arc_commands`.
- [x] InputGroup real input focus management — checked 2026-12-15: a keyed `TextInput`, test `input_group_input_is_a_flexible_text_input_between_its_addons`. Gallery editing and Tab order came in ROADMAP 102.
- [ ] SliderMarks drag interaction on marks

## P11 — Brand theme packs (2026-07-22)

> New `acme-theme::packs` module with 10 curated brand theme packs.
> Each implements the `ThemePack` trait (light + dark variants) built from real
> brand palettes via `Theme::from_colors`. No hardcoded colors in widgets —
> all flow through semantic ColorTokens. Registry: `theme_by_name(name, mode)`.

### Architecture
- [x] `Theme::from_colors(mode, colors, shadows)` constructor (shared structural tokens)
- [x] `ThemePack` trait (`name()` / `light()` / `dark()` / `theme(mode)`)
- [x] `theme_by_name(name, mode) -> Option<Theme>` dynamic registry
- [x] `available_themes() -> &[&str]` enumeration
- [x] `shadow_ladder()` helper for per-level shadow opacity

### Theme packs added (10)
- [x] Apple (`packs/apple.rs`) — macOS/iOS system blue #007AFF, rounded geometry
- [x] Windows 10 (`packs/windows10.rs`) — Fluent accent #0078D4, squared geometry
- [x] Windows 11 (`packs/windows11.rs`) — WinUI accent #0067C0, Mica rounded
- [x] Ubuntu (`packs/ubuntu.rs`) — Yaru orange #E95420 + aubergine accent
- [x] Material (`packs/material.rs`) — M3 baseline purple #6750A4, pill radii
- [x] Nord (`packs/nord.rs`) — arctic frost palette
- [x] Dracula (`packs/dracula.rs`) — vibrant dark + purple #BD93F9
- [x] Solarized (`packs/solarized.rs`) — precision light/dark #268BD2
- [x] Gruvbox (`packs/gruvbox.rs`) — retro groove warm palette
- [x] One Dark (`packs/one_dark.rs`) — Atom One Dark #61AFEF

### Validation
- [x] All 10 themes × 2 modes pass `Theme::validate()` (color range checks)
- [x] Light/dark backgrounds differ for every theme
- [x] Unknown theme names return `None`

### Remaining enhancements
- [x] Wire theme packs into Gallery theme switcher (live preview) — done in P12
- [x] Persist selected theme pack in app config — done in P12
- [ ] Add high-contrast accessibility variants per pack
- [ ] Theme pack JSON import/export (user-defined themes)
- [x] Contrast-ratio validation (WCAG AA/AAA) — done in P12 (`contrast_ratio`, `ContrastLevel`, `Theme::wcag_report`)

## P12 — Gallery theme integration, WCAG validation & design skill (2026-07-22)

### WCAG contrast validation (acme-theme)
- [x] `ThemeColor::relative_luminance()` — WCAG 2.1 luminance
- [x] `contrast_ratio(a, b) -> f32` — 1.0–21.0 contrast ratio
- [x] `ContrastLevel` enum (Aaa ≥7 / Aa ≥4.5 / AaLarge ≥3 / Fail) + `from_ratio` / `meets_aa`
- [x] `Theme::contrast()`, `Theme::wcag_report()` (7 key pairs since ROADMAP 060, incl. selected_fg/selected_bg), `Theme::meets_wcag_aa()`
- [x] Tests: black/white=21, identical=1, luminance extremes, level classification, built-in AA

### Gallery theme switcher (apps/acme-gallery)
- [x] Theme-pack cycle button in toolbar (🎨 <pack> ✓AA/⚠AA live WCAG indicator)
- [x] `current_theme()` resolves pack + light/dark via `theme_by_name`
- [x] `cycle_theme()` walks default → apple → windows10 → … (wraps)
- [x] Persistence: `load_theme_pref()` / `save_theme_pref()` → `acme-gallery-theme.conf` (gitignored)
- [x] Updated hardcoded render indices (toolbar_buttons [NodeId;3], tb_labels, content btn_idx 10)

### AcmeUI-Native design skill
- [x] `.qwen/skills/acmeui-native-design/SKILL.md` — crate architecture, component inventory,
      builder pattern, theme system + packs, WCAG, "how to add a component", AGENTS.md rules
- [x] `.gitignore` updated to commit `.qwen/skills/` (was fully ignored)

### Remaining enhancements
- [x] High-contrast accessibility theme variants — checked 2026-12-15: `HighContrastPack` light and dark, test `high_contrast_pack_name_and_variants_validate`. Line 1286 asks for a high-contrast variant of every pack, which remains open.
- [ ] Theme pack JSON import/export (user-defined themes)
- [x] Gallery: render every registered theme pack's accent/surface/text/background swatches in Design System, live light/dark with layout/identity/paint tests and native CPU captures (ROADMAP 039).
- [ ] Skill: add runnable copy-paste examples per component category
