# Changelog

## Unreleased

Nothing yet.

## v0.3.0 — prepared 2026-12-15, gathered 2026-12-16 (not tagged, not published)

Owner decision D5. The workspace and its 14 internal dependency versions are `0.3.0`. The release consists of every section below, down to the `v0.2.3` heading. Upgrade with [MIGRATION.md](guides/MIGRATION.md), from M1 to its latest entry. The tag commands are in [RELEASE.md](guides/RELEASE.md) section 7. No tag has been created and nothing is published to crates.io. The sections through ROADMAP 216 were headed "Unreleased - …" until ROADMAP 217 gathered them under this heading; their text is unchanged. Later batches merged before the tag are added here.

- **Breaking:** `TextInputState::move_cursor_to_offset` takes a character offset (Unicode scalar values), not a byte offset; a caret inside a grapheme cluster still snaps to its start. [Migration M26](guides/MIGRATION.md#m26-character-cursor-offsets-breaking-behaviour-030)
- `DESIGN_SYSTEM_VERSION` stays `"0.2.0"`: it versions the design-system contract, not the crates.
- MIGRATION gains M21 to M26 for the breaking changes of ROADMAP 125 to 129 and this one; each compiled snippet runs in `examples/sdk-consumer`.

### ROADMAP 237

- **Inputs send their new value:** `on_value` on `select`, `multi_select`, `tree_select`, `cascader`, `autocomplete`, `mentions`, `transfer`, `tag_input`, `number_input`, `rating`, `time_picker`, `slider` and `range_slider`. Sliders follow a press and its drag. `on_toggle` on the five that open says when to open or close them.
- **Behaviour:** most of these inputs stored `on_change` or `on_select` and never sent it. They now send it when `on_value` is not set.
- **`Canvas::on_pointer`:** new. A canvas can build messages from the pointer position; `HitRegistry` sends them, and `pointer_messages` serves hosts with their own routing.
- **IME:** the candidate window follows a caret that the application measures while it paints. With Microsoft Bopomofo it opened at the mouse. The manual sign-off is still open.
- **Migration:** MIGRATION M59.

### ROADMAP 236

- **`FrameReuse`:** new in `acmeui-widgets`. A host that reports hover and scroll with `paint_only` can paint the next frame from the last layout, as the Gallery does.
- **`Painter::is_visible_within` and `TextStyle::ink_margin`:** new. Together they tell a host that text is out of sight before it shapes the text.
- **`GlyphDraw`:** its documentation now says that `x`, `y`, `width` and `height` are physical pixels, as both renderers read them. It said logical.
- **Migration:** MIGRATION M58, ADR 0009.

### ROADMAP 235

- **CPU renderer:** a frame redraws only the rectangle that changed since the last one, and a full redraw is faster. Pixels are unchanged. Real Gallery pages, layout and paint included: hover 21 to 149 times faster, scrolling 5 to 21, an unchanged frame 9 to 66.
- **Layout and text:** an unchanged tree is neither measured nor laid out again, and an edit measures only new or changed text. A new `FontSystem::measurement_id` identifies what text is measured with. Glyphs without a bitmap are not rasterized again.
- **Retained tree:** reconciling unchanged siblings builds no maps (1,359 → 1 allocation for 1,011 widgets).
- **`qr_code`:** encoded symbols are cached, at most 32 and 256 KiB per thread. A value stays in memory until newer ones replace it.
- **Gallery:** off-screen content is not painted, and hover and page scrolling reuse the last layout.
- **Fixes:** a mesh with huge coordinates no longer paints outside its layer's area.
- **Migration:** MIGRATION M57.

### ROADMAP 234

- **`tabs` `on_select`:** a new `on_select(fn(usize) -> M)`; each tab button sends `select(index)`. Before, tabs sent nothing. Unset, they behave as before.
- **`color_picker` `on_select`:** a new `on_select(fn(&str) -> M)`; each swatch card is wrapped in a clickable column keyed `{id}-s{index}-select` that sends `select(hex)`. Before, clicking a swatch did nothing: `on_change` was stored but never attached, and it still is not. Unset, the tree is unchanged.
- **Gallery:** the Foundations interaction section adds tabs and a four-colour picker that select on click, and the Gallery's hit regions accept the swatch columns.
- **Migration:** MIGRATION M56.

### ROADMAP 233

- **`radio_cards` and `checkbox_cards`:** option titles are Subtle buttons, and the chosen or checked one uses the theme's selected colours (`selected(true)`), with its check icon and toggled state as before. Before, a chosen title was a filled Primary button and every other title a Ghost button, whose border boxed the title inside the card's outline. Ghost buttons themselves are unchanged. The tree is unchanged.

### ROADMAP 232

- **Gallery spacing grid:** each spacing token is its name, in a 96 px column, beside a Primary bar of the token's real width. Before, each token was one label ending in `px` "━" characters. The bar's length depended on the glyph width rather than the token's size, the bar painted as missing-glyph boxes in fonts without "━", and the names were padded with spaces. Gallery only.

### ROADMAP 231

- **Gallery colour swatches:** each swatch is a 12 px chip filled with its colour token, beside a label holding only the name. Before, a swatch was one label with the text `"\x01{token}|{name}"`, which the Gallery painters split into a chip and a name. Layout measured the whole text, so the gap after each swatch grew with its token name, such as after "Muted Fg", and the accessible name was the raw text. The painters' swatch parsing and `resolve_swatch_color` are removed. Gallery only.

### ROADMAP 230

- **Centred rows:** `input_group`, `mobile_stepper` and `zoom_view` centre their rows, so the prefix and suffix, the stepper value and the zoom percentage line up with the input or buttons. Before, they sat at the top of the row.
- **`lightbox`:** the top bar's spacer takes the free room, so the close button sits at the right, as the code comment said. Before, it sat at the left after a zero-width spacer. The tree is unchanged.
- **Gallery:** every row that sets a button beside a label centres them, and a test now checks every page.

### ROADMAP 229

- **Word wrap:** `LabelWrap::Word` and `TextWrapMode::Word` break between words, and break a word only when it is wider than the line, instead of letting it overflow. Before, an over-long word overflowed the line. Chinese text still breaks between characters, and `Character` is unchanged. The Gallery painters match.
- **Components:** `mobile_loader`, `mobile_banner`, `mobile_action`, `mobile_list_item`, `mobile_notification`, `toast` and `property_grid` wrap their text with `Word`. Before, they used `Character`, so English text broke inside words, such as "Pleas / e wait".
- **Migration:** MIGRATION M55.

### ROADMAP 228

- **`mobile_banner`:** the icon and text are centred on the row, so they line up with the 44 px action and dismiss buttons. Before, they sat at the top of the row the buttons made taller. The tree is unchanged.
- **Gallery:** the custom sheet handle demo row is centred.

### ROADMAP 227

- **Gallery modal panel:** the Gallery's content painter draws the panel of an open modal dialog. Before, it left modal panels to the overlay pass, which runs only for a dismissible modal, so the Overlay page's modal showed its title, close button and text with no panel. The SDK painter was not affected.

### ROADMAP 226

- **`settings_page` rows:** each row centres its items, and its label takes the free room, so the control sits at the end. Before, the control followed its label.
- **`settings_page` group titles:** a 13 px muted heading. Before, it looked like a row label. The tree is unchanged.

### ROADMAP 225

- **`tabs` selection:** each tab button shows and reports whether it is selected, in the theme's selected colours. Before, every tab was the same Secondary button with no selected state, and only the Underlined variant's 1 px Border line marked the selected tab.
- **`tabs` styles:** Underlined and Pill tabs are Subtle buttons and Segmented ones Secondary; the Underlined line is 2 px.
- **`tabs` settings:** `size()` sets the button size and `full_width()` shares the row equally; both were ignored. The tree is unchanged.

### ROADMAP 224

- **`app_bar`:** its items are centred on the 64 px bar, and the title is 18 px and takes the free room, so the actions sit at the end. Before, the title sat at the top at body size and the actions followed it. The tree is unchanged.

### ROADMAP 223

- **`breadcrumb` links:** Subtle buttons of the breadcrumb's `size()` (default Small), reported as navigation items; a linked last item is the current one and keeps its plain label. Before, links were Secondary buttons, `size()` was ignored, and a linked last item read "[label]".
- **`breadcrumb` row:** centres its items, so links and plain labels share a line, and the separator uses MutedForeground. The tree is unchanged.
- **`form` help text:** uses MutedForeground, at 12 px as before. Before, it used Foreground, although its comment said muted.

### ROADMAP 222

- **`tree_select` selection:** reads as its path from the root, for example "Documents / Taxes", as cascader's does; a value in no node reads as itself. Before, any selection read "Selected". The placeholder uses MutedForeground. The tree is unchanged; only the label's text and colour change.
- **`mentions` input:** fills the row beside the "@" (`flex_1`, at least 120 px), and the row centres its items. Before, the unsized input collapsed to zero width, so only the "@" showed.

### ROADMAP 221

- **`file_upload` hint and `text_field` helper text:** use the MutedForeground token, as other secondary text does. Before, they used Foreground. The helper text is still read and is still the input's description; the tree is unchanged.

### ROADMAP 220

- **`color_picker` paints colours:** the closed card, the open preview and every swatch show a 16 px chip filled with the colour (`#RGB` or `#RRGGBB`) beside its name. Before, nothing was painted in a colour: the card showed the raw hex or "None", and swatches were name-only cards.
- **Names:** a selected hex that matches a swatch (ignoring case) is shown by the swatch's name; any other value as itself; no value as "No color" in MutedForeground. Choosing a swatch also ignores case.
- **Gallery:** the Inputs catalog shows the picker open with Ocean chosen.
- **Migration:** each card holds a Row of the chip and the name, not a Label (MIGRATION M54).

### ROADMAP 219

- **`gauge` and `progress_ring` tracks:** use the Border token, as the slider's track does. Before, they used Muted, which in the light theme is almost the page background.
- **`progress_ring` percentage:** centred in the ring, in a column of the ring's size keyed `{key}_label`, at a quarter of the ring's size (10 to 24 px). Before, the stack placed the label on the ring's top-left.
- **Migration:** the ring's second child is a Column holding the label (MIGRATION M53).

### ROADMAP 218

- **`gauge` shows its value:** a column as wide as `size` holds the dial, the percentage at 18 px and, when set, the label in MutedForeground. Before, the value and label were only in the accessible name.
- **Dial canvas:** only as tall as the arc (63 px at size 120); the hub sits on its bottom edge. Before, it was square and its lower third was empty.
- **Migration:** a gauge is a Column keyed `{id}_chart`; the dial canvas keeps the `{id}_gauge` key and accessible name (MIGRATION M52).

### ROADMAP 217

- **CHANGELOG:** the sections from ROADMAP 216 down to the `v0.2.3` heading are gathered under the v0.3.0 heading as `### ROADMAP N` sections, and an empty `## Unreleased` heading sits above it (RELEASE.md section 7, step 7). Their text is unchanged.

### ROADMAP 216

- **`accordion` titles:** start at the left edge (`TextAlign::Left`), as a collapsible's header. Before, the chevron and title were centred in the full-width button. The tree, keys and messages are unchanged.

### ROADMAP 215

- **`tag` `on_remove(msg)`:** makes the tag removable, and its close control sends `msg`. A tag made with only `removable()` still sends nothing.
- **`accordion` `on_toggle(fn(usize) -> M)`:** each section's title sends `toggle(index)`; the host flips that section's `open`.
- **`drawer` `on_open(msg)`:** the closed indicator becomes a 32 px square Secondary button with the Menu icon that sends `msg`. Its accessible name is "Open {title}", or "Open drawer" without a title. An open drawer ignores it.
- **Gallery:** the Foundations page gains an "Accordion and Tag — typed messages" section with host-owned state, and the Overlay drawer's indicator opens it.
- **Migration:** `AccordionBuilder` and `DrawerBuilder` gain public fields (MIGRATION M51).

### ROADMAP 214

- **Gallery card painting:** the default card radius is `radii.md` and an Outlined card fills with `surface`, as the SDK `painter_bridge` does. Before, the Gallery used `radii.sm` and `background`. Both Gallery painters change; the SDK is unchanged.
- **Goldens:** `design_system_dark.png` (the theme pack rows) and `foundations_light.png` (two Surface Finishes tiles) are re-blessed.
- **Gallery tests:** five tests that encoded the old fill now expect `surface`, and one checks the default radius.

### ROADMAP 213

- **`timeline` markers:** a plain column with 6 px padding holds a dot in the kind's colour: Default MutedForeground, Success, Warning, Danger and Info tokens. Before, a Foreground dot sat in a card whose variant came from the kind, so Success and Danger both drew a blue focus-like border and no marker showed its kind.
- **Descriptions and timestamps:** use the MutedForeground token.
- **Migration:** each item's first child is a Column, not a Card (MIGRATION M50).

### ROADMAP 212

- **`result`:** the status icon sits in a 56 px round badge (a Plain card on the status's soft token, radius 28) over a centred column, with an 18 px title and a muted subtitle. Before, the icon was in an Interactive card stretched to full width with a focus-like blue border, and the column was not centred as its doc says.
- **`empty_state`:** centred, as its doc says, with a MutedForeground description.
- **`key_value`:** the key uses the MutedForeground token.
- **Not changed:** the trees. `descriptions` keys stay as they are; their Muted tile already sets them apart.

### ROADMAP 211

- **`mobile_list_item`:** the row centres its children vertically, so the trailing icon sits on the row's middle, and the detail uses the MutedForeground token. Before, the icon sat at the top beside the title, and the detail was the title's colour.
- **Gallery:** `swipe_actions` content reuses the list item, so `mobile_start_light.png` is re-blessed for the muted detail line only.
- **Not changed:** the tree.

### ROADMAP 210

- **`radio_cards` and `checkbox_cards` with a handler:** the option title button aligns its text left, over its description. Before, the full-width title was centred and did not line up with the left-aligned description.
- **Not changed:** the tree (only the button's `style.text_align`); options without a handler were already left-aligned labels.

### ROADMAP 209

- **`statistic`:** the title and description use the MutedForeground token, and the value with its prefix and suffix is 24 px, vertically centred. Its comments already called for a muted title and a large value, but every part was body text.
- **`metric_card`:** the card is padded 12 px, its label muted and its value 20 px; the text touched the card's edge.
- **`quote`:** the author is muted, set apart from the quoted text.
- **Not changed:** the tree.

### ROADMAP 208

- **`fullscreen` header:** the spacer grows (`flex_1`) and the header centres its children vertically, so the close control (×) sits at the right end. Before, the spacer was an empty 0-wide row and the × sat at the top-left, the same problem as the ROADMAP 182 taskbar.
- **Not changed:** the tree.

### ROADMAP 207

- **`icon_button`:** its width and height equal its size's control height (Sm 30, Md 36, Lg 42), with no padding and the icon centred, as the file's "a compact square button" doc says. Before, it had no fixed width, so a column stretched it to full width with the icon alone in the middle.
- **Not changed:** the tree.

### ROADMAP 206

- **Gallery LineChart example:** the first line uses `categories` (Jan-May) and a series named "Actual", with the same values; the legend reads "Actual" and "Target". Before, it used unnamed `points`, so the legend read "Series 1", not matching the "Actual and target" title. Gallery only.

### ROADMAP 205

- **`tree` layout (both paths):** each visible node is a synthetic row, at least 24 px high, its content centred vertically and padded left by depth x `indent`, holding the node content's layout. Before, each visible node was an empty 24 px leaf.
- **SDK painter and hit test:** paint each node's content in its row in visible order; buttons in the content are clickable, and children of collapsed nodes are not. Both skipped Tree before.
- **Unbounded trees:** a `viewport_height` of 0 lays out every visible node instead of only the overscan (at most 4 rows).
- **New public API:** `Tree::visible_tree_nodes()` returns references to the tree's own nodes with their depth, in `visible_nodes()` order; accessibility needs the original nodes to match retained bindings by address.
- **Accessibility:** IDs are taken row by row in layout order, the row's then its content's; a content root reads its own layout rect.
- **Gallery:** paints the tree, and the Data page shows one with muted chevrons. Selection and hover painting, and selecting by clicking a row, need a message API and are left to the owner.
- **Migration:** MIGRATION M49.

### ROADMAP 204

- **`table` and `datagrid` layout:** each row cell takes its column's width in both layout paths, so the layout itself is a grid. Before, only header cells had widths; row cells stacked at the row's left edge, and the painter and hit test derived positions from the column widths.
- **SDK painter:** paints the header cells too, so a canvas or button in a header shows.
- **Gallery:** a new `paint_grid` paints the headers and each row's cells on their own layouts (the flat cell list was mapped onto the header-and-row layout, stacking "Ada / Engineer / Lin"). The Data page's Table section shows a 3 x 3 Name, Role, Status table with muted headers.
- **Not changed:** the tree; only the row cells' layout `width` changes from Auto to the column width.

### ROADMAP 203

- **`pagination` current page:** its text is "3" in the Primary colour, and it reports `current: page`. Before, it read "[3]".
- **Layout:** the row centres its children vertically and spaces them 8 px apart (they sat at the row's top edge, 4 px apart).
- **Behaviour change:** code matching the "[3]" text should read `access.current` instead. The tree is unchanged. Page numbers are still not clickable; a per-page message is a public API decision left to the owner.

### ROADMAP 202

- **`stepper`:** steps are joined by a 14 px muted ChevronRight; the current step is Primary text and still reports `current`; later steps are MutedForeground; finished steps stay plain. Before, a `separator()` (0 wide in a row, so invisible) sat between steps, and a ChevronRight marked the current step, so the frame read "Cart › Pay Done".
- **Migration:** the children alternate step, chevron, step, so n steps have 2n - 1 children (MIGRATION M48).

### ROADMAP 201

- **Gallery ScrollView painting:** children are painted inside the viewport's `with_clip`, as the SDK `painter_bridge` does. Before, they were painted past the viewport: the "40 px viewport" example showed all three lines, and the inner Line 1-8 ran over the next section's "Sidebar" heading.
- **Not changed:** the Gallery's inner ScrollViews still have no scroll offset of their own and start at the top. Gallery only.

### ROADMAP 200

- **Gallery surface swatches:** Background, Surface and Overlay are Outlined cards filled with the `Background`, `Surface` and `SurfaceOverlay` tokens. Before, they were stood in for by an Outlined, an Elevated (with a shadow) and an Interactive card (with a blue focus ring, looking selected); the third was named "Elevated".
- **Foundations "Surface Colors":** its two swatches change the same way. Gallery only; the SDK is unchanged.

### ROADMAP 199

- **`data_list` item labels** ("Name", "Role"): use the MutedForeground token in both orientations; values stay plain. Before, labels and values were the same plain text.
- **Gallery DataList examples:** the Outlined card has 12 px padding and a 4 px gap; the title and content touched the border.
- **Not changed:** the tree. The `descriptions` keys are still plain text, left for a later change.

### ROADMAP 198

- **`radio_cards` and `checkbox_cards` descriptions:** use the MutedForeground token, as secondary text, like the list and image view descriptions. Before, they were the same colour as the title.
- **Not changed:** the tree. Both use a new `pub(crate)` helper, `foundations::icon::option_description`, beside `marked_label`; it is not public API.

### ROADMAP 197

- **`anchor` links with `on_navigate`:** full-width, left-aligned buttons; the current link stays Primary and the others are Ghost. Before, they were default Secondary buttons with centred text, so a child link's "  · " prefix did not read as an indent.
- **Not changed:** links without `on_navigate` (labels), and each button's text, key, navigation semantics and message; the tree is unchanged.

### ROADMAP 196

- **`image_gallery` placeholders:** the Muted card is 100% wide and high, so it fills its thumbnail, and centres its label on both axes. Before, the thumbnail column had a fixed size but the card was only as tall as its label: a small box at the top of each cell over blank space.
- **Not changed:** the tree.

### ROADMAP 195

- **`modal` header:** the header row uses `justify_between`, so the close control sits at its right end. Before, it sat right after the title text.
- **Not changed:** the tree (the header is still [title row, close]).

### ROADMAP 194

- **`command_palette`, `confirm_dialog` and `modal`:** the content column has 16 px padding on every side. Before, neither the column nor the `dialog` (whose SDK layout sets only width and height) added any, so the title, search field and commands touched the panel's edge.
- **Not changed:** the tree. The inset is the overlay module's `pub(crate)` constant `DIALOG_INSET`, not public API.

### ROADMAP 193

- **Gallery card painting:** a Muted card fills with the `muted` token, and Plain and Muted cards draw no border, as the SDK `painter_bridge` does. Before, Muted filled with `surface` like Plain, and both drew a 1 px border.
- **Gallery inline dialogs:** an open dialog with `modal: false` draws the SDK's `surface_overlay` panel with a large radius and a 1 px border. Before, only its content was drawn, so a fixed-size dialog looked like a blank area.
- **Both Gallery painters** (`content_painter.rs` and the test `render_content` in `main.rs`) take the border width from `card_default_border_width`. `foundations_light.png` is re-blessed: only the two Plain tiles in "Surface Finishes" lose their border.
- **Not aligned yet:** the default card radius (SDK `radii.md`, Gallery `radii.sm`) and the Outlined background (SDK `surface`, Gallery `background`); both would change many golden pixels.

### ROADMAP 192

- **`backdrop` content:** it sits in a filling column (`{id}_content`) that centres it on both axes over the scrim. Before, it was a direct child of the stack, drawn at the top-left over the content beneath (in the Gallery, "Loading" overlapped "Page behind").
- **Gallery:** removed a catalog comment saying `backdrop` draws no scrim and the theme has no scrim token; neither is true since ROADMAP 128.
- **Migration:** the extra column is MIGRATION M47.

### ROADMAP 191

- **`drawer` closed indicator:** the Menu icon sits centred in a 32 x 32 Muted tile with a 6 px radius. Before, it was a Muted card with 4 px padding, stretched by its column into a full-width bar.
- **Not changed:** the tree (one keyed card holding a Menu icon). The indicator has no message and cannot open the drawer; an `on_open` message is a public API decision left to the owner.

### ROADMAP 190

- **`about_dialog` app icon:** the first letter of the name sits centred in a 48 x 48 Muted tile with a 12 px radius and a 20 px font, like an avatar. Before, it was an Interactive card stretched to the dialog's width, with a focus-like blue border, so it looked like a text field holding "A".
- **Version:** uses the MutedForeground token.
- **Not changed:** the number and order of children (icon, name, version, description, credits, Close).

### ROADMAP 189

- **`dropdown_menu` trigger:** it ends with a vector chevron, down when closed and up when open, like the combobox, and reports its expanded state. Before, callers wrote "▾" or "▴" into the label, which showed as a missing-glyph box in fonts without those characters.
- **Gallery:** the dropdown label is "Actions", and the modal hint reads "Close with the Close button or click the enabled backdrop." (it used "✕").
- **Not changed:** the arrow characters in the Chinese keyboard hints; the golden font has no Chinese, and system fonts draw them at run time. The trigger tree change is MIGRATION M46.

### ROADMAP 188

- **`notification` buttons:** the action button and the close control share one right-aligned row (`{id}_actions`), 8 px apart. Before, each was a direct child of the card, stretched to its full width and stacked.
- **Close control:** a Subtle icon button. Before, it was a default-style full-width ×.
- **No buttons:** a notification without an action or a close message adds no row.
- **Not changed:** the button keys and order. The tree change is MIGRATION M45.

### ROADMAP 187

- **`speed_dial` toggle:** the + / × toggle is a 56 x 56 round button with a 28 px radius, like a float button, in every direction. Before, it was a normal-size primary button, stretched into a full-width bar in the up and down directions.
- **Not changed:** the action buttons, and the toggle's `speed_dial_fab` key.

### ROADMAP 186

- **`float_button` square shape:** `FloatButtonShape::Square` rounds its corners at 8 px, like Ant Design's square FloatButton. Before, its radius was 0, so it read as a stray block. The circle shape is unchanged.
- **Golden:** `mobile_start_light.png` is re-blessed; only the square FAB's two top corners changed.

### ROADMAP 185

- **`navigation_view` divider:** a decorative canvas draws a 1 px Border-token line between the navigation and the content, as tall as the view. Before, the divider was an empty column, which the painter does not fill, so nothing showed.
- **`navigation_view` `style`:** the Tab style stacks the navigation above a horizontal Border line and the content. Before, `style` was never applied.
- **Spacing:** the parts are 8 px apart.
- **Migration:** the divider is a canvas, and the Tab style is a column (MIGRATION M44).

### ROADMAP 184

- **`image_view` placeholder:** the card fills the `width` x `height` viewport with 8 px padding and centres its content. Before, the unpadded Outlined card hugged its text and left the rest of the viewport blank.
- **Icon:** a muted 20 px Image icon sits above the label.
- **Description:** 12 px caption text in MutedForeground. Before, it matched the title and touched the border in a 160 px frame.
- **Not changed:** `fit` is still not applied; nothing draws the image yet.
- **Migration:** the card holds the icon before the label (MIGRATION M43).

### ROADMAP 183

- **`markdown_view` blockquotes:** a `> ...` quote is a Muted card with 8 px padding and MutedForeground text, like a callout. Before, it was an Outlined card with no padding, so the text touched its border.
- **Tree:** unchanged; a card holding a label.

### ROADMAP 182

- **`taskbar` `height`:** the taskbar is at least `height` tall with its content centred. Before, `height` was never applied.
- **`taskbar` tray:** the spacer before the tray grows, so the tray sits at the right end. Before, the spacer had no width and the tray followed the window buttons.
- **`taskbar` buttons:** the window buttons are centred in the row.
- **Not changed:** the default height 40 is below the content's height, so the default taskbar looks the same.

### ROADMAP 181

- **`descriptions` `column`:** `column(n)` lays every n label-value pairs out in one row, 16 px apart; the last row may be short. Before, `column` was never applied and each pair had its own row.
- **Default:** `column(1)`, the default, keeps the old tree. `column(0)` counts as 1.
- **Gallery:** the descriptions sample uses `.column(2)`.
- **Migration:** with `column(n > 1)` the pairs sit in an extra row layer (MIGRATION M42).

### ROADMAP 180

- **`status_tray` `size`:** the size sets each indicator's text size and padding: Xs caption − 2 with padding 2, Sm caption − 1 with 2, Md caption with 3, Lg caption + 2 with 4, Xl caption + 4 with 5. The vector icon follows the text size. Before, `size` was never applied.
- **Not changed:** the default Md matches the old look, so the Gallery is unchanged.

### ROADMAP 179

- **`hero` `centered`:** a centred hero centres its content. Before, `centered` defaulted to true and the docs said a centred column, but the content was left-aligned. `.centered(false)` keeps it left-aligned.
- **`link` `underline`:** a static link with `underline(true)` draws an underline. Before, `underline` was never applied. A clickable link is a Ghost button, which has no underline style, so it is unchanged.
- **Gallery:** the primitives catalog adds a plain and an underlined static link.
- **Behaviour change:** a hero without `.centered(false)` is now centred, which is its default.

### ROADMAP 178

- **`accordion` titles:** each title leads with a chevron, as collapsible's: down when open, right when closed. Before, a title gave no sign whether its section was open.
- **`accordion` content:** the open content sits in an 8 px inset. Before, it sat flush under the title.
- **Not changed:** the title text is still centred, because button centres its label. A section still has no toggle message.

### ROADMAP 177

- **`list_item` `on_click`:** an enabled item sends `on_click`. Before, `on_click` was never applied.
- **`list_item` `disabled`:** a disabled item sends nothing and draws its text in the disabled token. Before, `disabled` was never applied.
- **`list_item` selection:** a selected item reports itself selected.
- **`list_item` description:** the description is muted.
- **`list` `size`:** the size sets each item's padding: Sm 2, Md 4, Lg 6, Xl 8. Before, `size` was never applied.
- **Gallery:** the list adds a disabled item.

### ROADMAP 176

- **`about_dialog` and `bottom_sheet`:** when closed, each is an empty keyed column that takes no space. Both default to closed, yet drew their whole content whether open or not, because `open` was never applied. drawer, mobile_drawer and lightbox already show only a closed state.
- **Behaviour change:** callers that never call `.open(true)` now see nothing. The Gallery's demos already call it. See MIGRATION M40.

### ROADMAP 175

- **`tag` fill:** it is a small rounded box (radius 4), padded by size (Sm 2, Md 4, Lg 6). Before, it was a row with no fill, so only the text showed.
- **`tag` `tone`:** the box uses the tone's soft pair, as badge does; Neutral uses Secondary. `tone` was never applied before.
- **`tag` `color`:** the box fills with `color`, and the text uses a readable contrasting ink. `color` was never applied before.
- **`tag` remove button:** it is Subtle XS.
- **Not changed:** the remove button still sends no message, because `tag` has no `on_remove`.

### ROADMAP 174

- **`dock` tabs:** each tab is a small card. The active tab is Muted and marked selected; the other tabs have muted text. Before, the tabs were bare labels with no active mark.
- **`dock` closable panels:** a closable panel's tab adds a Subtle XS Close button. Its accessible name is "Close <panel title>", and it sends `on_close`. Before, `closable` and `on_close` were never applied.
- **`dock` content:** the active panel's content sits in an Outlined box with 8 px padding.

### ROADMAP 173

- **`callout`:** a Muted panel with 12 px padding. Before, it was an unpadded Plain card, so the text touched its edge.
- **`notice`:** an Outlined box with 8 px padding, for the same reason.
- **`chip`:** a Muted pill (radius 999, padding 4). It was a bare label.
- **`kbd`:** the 12 px label sits in a small Outlined key box (radius 4, padding 4). It was a bare label.
- **`kbd_combo`:** each key is a `kbd` box, joined by "+". Before, it printed "[Ctrl]" brackets in place of key boxes.
- **`avatar`:** a Muted circle (radius half its size) with the initials centred. Before, it was a Plain card, which paints nothing, with the initials in its corner.
- **Gallery:** the `chip` and `kbd` demos sit in rows so the column does not stretch them across the page.

### ROADMAP 172

- **`progress` track:** it is now a drawn track: Border, filled to the value. Before, it was a row of a card and an empty column, which paint nothing, so only the "64%" label showed.
- **`progress` `tone`:** the fill uses the tone's colour, through the same `tone_tokens` as badge. `tone` was never applied before.
- **`progress` label:** the label follows the track, and the track has an accessible label "Progress 64%".
- **Not changed:** `animated` still needs per-frame redraw support.

### ROADMAP 171

`size` is now applied by four inputs that stored it but never used it. Md, the default, is unchanged.

- **`switch`:** the pill runs from 24 x 14 (Xs) to 52 x 28 (Xl).
- **`number_input` and `password_input`:** the steppers and the toggle use `icon_button`'s control-to-button size map.
- **`form_message`:** the text and icon run from 11 / 12 px (Xs) to 16 / 18 px (Xl).
- **Not changed:** `checkbox_cards.columns` (default 2, never applied) waits on an owner decision, because applying it changes every existing layout. `text_field.variant` needs renderer support.

### ROADMAP 170

- **Gallery toolbar:** the labels are plain text: "Dark" / "Light", "{pack} · AA" (or "· AA fail") and "Info". Before, "☀", "🌙", "🎨", "✓" and "⚠", which the Gallery font lacks, drew as boxes on every page.
- **Gallery toolbar source:** the layout and the painter build the labels from one `toolbar_labels()`; each kept its own copy before.
- **Golden frames:** the five frames are re-blessed. They differ only in the toolbar text row.

### ROADMAP 169

- **`icon_button` selected:** `selected`, never applied, draws the button Primary and reports it pressed. An unselected icon button keeps its variant and reports no toggle state: a plain `bool` cannot tell an ordinary button from an unpressed toggle.
- **`multi_select` chips:** chosen options are Muted chips, as in `tag_input`; they were unpainted rows.
- **`multi_select` placeholder:** the placeholder is muted.
- **`multi_select` disabled:** `disabled`, never applied, mutes the chips and keeps the list closed.

### ROADMAP 168

- **`tag_input` chips:** each tag is a Muted chip holding its text and a subtle XS remove button. The remove button keeps its name and message. Before, each tag was an unpainted row, so its text and remove button sat apart.
- **`tag_input` placeholder:** the placeholder shown with no tags is muted.
- **`tag_input` `max_tags`:** when non-zero, it disables the input once reached. It was never applied.
- **`toggle_button`:** it reports its pressed state to assistive technology, not only by colour.
- **Gallery:** `toggle_button` sits in a row, so the column no longer stretches it across the page.

### ROADMAP 167

- **`search_input` field:** it fills its row, as in `input_group`. Before, an auto-width row shrank it to nothing and only the icon showed.
- **`search_input` fields:** it now applies `disabled`, and carries `on_input` as the field's change marker.
- **`textarea` size:** it fills its width and is at least `rows` lines tall (20 px a line, plus padding, at least one line).
- **`textarea` text:** the placeholder, and all text when disabled, uses MutedForeground. `rows` and `disabled` were never applied.

### ROADMAP 166

- **`rating` value:** a value above `max` is clamped. It read "9 of 3" and showed "9/3".
- **`rating` size:** the stars follow `size`: 12, 14, 16, 20 or 24 px from Xs to Xl. They were always 16 px.
- **`rating` messages:** the row sends `on_change` unless `readonly`; neither field was applied before. `on_change` still cannot say which star was chosen: a public API decision.

### ROADMAP 165

- **`pin_input` cells:** each cell is a 40 x 48 box with its digit centred, as in `input_otp`. Empty cells hold nothing; before, they shrank to their padding around an empty label.
- **`pin_input` disabled:** it now applies `disabled`, outlining every cell and muting its digits.
- **`pin_input` messages:** `on_change` and `on_complete` still wait on the value-message API decision.

### ROADMAP 164

- **`password_input` field:** it now fills its row, so its box is painted. Before, an auto-width row shrank it to nothing.
- **`password_input` mask:** a hidden password shows one "•" per character instead of six dots whatever the value. An empty field therefore shows its placeholder, and the field is always marked as a password while hidden.
- **`password_input` toggle:** it draws the Eye icon, or EyeOff while the password is shown, instead of "👁", which the Gallery font lacks. It keeps its "Show password" name and toggled state.

### ROADMAP 163

- **`number_input` range:** it now applies `min`, `max` and `disabled`.
  - `min` and `max` are ordered; non-finite values fall back to 0 to 100.
  - The value is shown clamped to that range, centred in a cell at least 32 px wide. A non-finite value shows `min`.
- **`number_input` steppers:**
  - They are Minus and Plus icon buttons, still named "Decrease" and "Increase"; they were "−" and "+" text buttons.
  - Each one is disabled at its bound, and both are disabled when the input is disabled.
- **`number_input` messages:** `on_change` and `step` are still unused. A stepper message that carries the new value needs a public API decision.

### ROADMAP 162

- **`slider` and `range_slider` drawing:** both are now a drawn, full-width track, 20 px tall.
  - The track uses Border, the fill uses Primary, and each thumb is a Surface circle with a Primary ring.
  - Disabled, the fill and the rings use MutedForeground.
  - Before, they were built from rows and cards with empty labels, so they drew nothing at all.
- **`slider` accessible label:** "Slider — value (min to max)".
- **`range_slider` values:** it now applies `min`, `max` and `disabled`.
  - `min` and `max` are ordered; non-finite values fall back to 0 to 100.
  - The low and high values are clamped to that range and ordered.
  - The labels show the clamped values.
- **`range_slider` accessible label and clicks:** its label is "Range — low to high (min to max)", and the track sends `on_change` unless disabled.
- **`on_change`:** it is still one message, so it cannot carry the new value: a public API decision.

### ROADMAP 161

- **`select` list:** the option list is shown only with `.open(true)` on an enabled select. Before, it was always shown, whatever `open` said.
- **`select` trigger:**
  - It is an outlined field keyed `{id}_trigger`, with the caret on the right: ChevronDown while closed, ChevronUp while open.
  - It reports its text as its name and whether the list is shown as its expanded state.
  - The placeholder, and a disabled select, use MutedForeground.
- **`select` options:** each option row reports its name and selected state. The selected option shows a check mark, and the others keep an empty slot of the same width.
- **Unchanged:** `on_select` is still one message for every option, so it cannot tell which option was chosen. A per-option message is a public API decision.

### ROADMAP 160

- **`switch` drawing:** the switch is now a drawn 36 × 20 pill.
  - On: a Primary track with a PrimaryForeground thumb on the right.
  - Off: a MutedForeground track with a Surface thumb on the left.
  - Before, it was built from cards, and they painted only a thin bar: the thumb held an empty label, which has no width.
- **`switch` accessibility:** like `checkbox` since ROADMAP 139, the row reports the check box role, its label as its name and its on state, and the visible label is decorative. There is no switch role yet.
- **`switch` clicks:** the row sends `on_click` unless the switch is disabled. Before, the message was stored but never sent.

### ROADMAP 159

- **`property_grid` rows:** each row has two cells 12 px apart.
  - The name takes 40 % of the width, in MutedForeground, and wraps.
  - The value takes the rest.
  - Before, the two labels touched, as in "Width1280".
- **`.alternating_rows(true)`:** the default. Every second row is now a muted card; the flag was stored but never applied. With `false`, every row is a padded column.

### ROADMAP 158

- **`markdown_view` inline markup:** headings, list items, blockquotes and paragraphs now show their inline markdown without the markers, so the markers are no longer painted or read aloud.
  - `**strong**`, `__strong__`, `*em*` and `_em_` keep their text.
  - `` `code` `` keeps its content verbatim.
  - `[text](url)` keeps its text.
  - A backslash escapes the next punctuation mark.
  - These stay as typed: unmatched markers, `_` inside a word (`snake_case`), a closer after a space, and fenced code blocks.
  - Labels have one weight and style, so emphasis is not drawn, and links are not clickable.
- **`markdown_view` lists:** `* ` and `+ ` start list items too, and each bullet is 6 px from its text.

### ROADMAP 157

- **`scatter_chart` with `.axis_labels(true)`:** the x axis now has ticks of 1, 2 or 5 times a power of ten, the same rule the y axis uses since ROADMAP 144.
  - Each tick is labelled under its own vertical gridline. The ends sit at the plot edges and the other labels are centred.
  - Where the ticks are closer than their text, only the ends are labelled; every gridline is still drawn.
  - Before, the x axis showed only its min and max.
  - `.show_grid(false)` also turns the vertical gridlines off.

### ROADMAP 156

- **Gallery tour spotlight:** while a step is shown, the Gallery dims the tour's target row around the current target with the `scrim` token, then outlines the target in the ring colour as before. The dimmed area is the union of the three targets, padded past the ring. The rest of the page and the tour's own step controls are not dimmed.

### ROADMAP 155

- **`IconName::Image`:** a new icon, Lucide `image`. `IconName::ALL` now lists 35 icons.
- **Closed `lightbox`:** it draws the Image icon in MutedForeground instead of a "📷" label.
- **`input_otp`:**
  - Each cell is an outlined 40 × 48 card with its digit centred.
  - An empty cell is the box alone. Before, it was an unbordered stack with a "□" label, which was both a missing glyph and read aloud.
- **`pie_chart` and `donut_chart` legends:** the markers are drawn 10 px swatches in each slice colour instead of "■" labels, and each legend row centres its swatch. This re-blesses the `charts_meshes_light` golden.

### ROADMAP 154

- **`IconName::Refresh`:** a new icon, Lucide `refresh-cw`. `IconName::ALL` now lists 34 icons.
- **`StatusIndicator::vector_icon(IconName)`, with the new `vector_icon` field:**
  - The chip draws the icon in its ink token before the label, and reads as the label alone.
  - Without it, an empty `icon` string no longer leaves a leading space.
  - The Gallery tray uses Success, Refresh and Error icons instead of "●" / "↻" / "✕".
  - See MIGRATION M30.
- **`pull_to_refresh`:** the indicator is the Refresh icon while refreshing and the ArrowDown icon otherwise, both in MutedForeground. It replaces "↻" / "↓" labels.

### ROADMAP 153

Window chrome and resize grips draw vectors instead of glyphs that the golden font lacks:

- **New icons:** `IconName::Maximize` (Lucide `square`), `MoreHorizontal` (`ellipsis`) and `MoreVertical` (`ellipsis-vertical`). `IconName::ALL` now lists 33 icons. See MIGRATION M29.
- **`window_controls` and `title_bar`:** minimize and maximize are icon-only Minus / Maximize buttons instead of "─" / "□", like close. Their names, "Minimize" and "Maximize", are unchanged.
- **`resize_handle` and `resizable` handles:** they draw a three-dot grip in the MutedForeground token, sized to the 4–6 px track, instead of "║" / "═" / "⋮" / "⋯" labels that overflowed it. The `resizable` grip is centred in its track.
- **`drag_region`:** it draws the MoreHorizontal icon in the MutedForeground token instead of a "⋯" label.

### ROADMAP 152

The current item in navigation lists no longer carries a "▸ " text marker; selection is shown by colour and reported as state. See MIGRATION M28.

- **`sidebar` and `sidenav` with `on_select`:**
  - Labels have no "▸ " prefix and no four-space pad. The four spaces aligned the unselected labels with the marker, and that alignment depended on the font. Every label now starts at the button's left padding.
  - The current item keeps the primary variant.
  - `sidenav` items report selected through `with_navigation_item`, as `sidebar` items already did. They are named by their plain label.
- **`anchor` links:**
  - The active link has no "▸ " prefix, and the other links have no two-space pad.
  - As a button, the active link uses the primary variant and reports selected.
  - As a passive label, the active link uses the Primary text colour and reports `AccessCurrent::Location`.
  - A nested link can be the active one too, and its indent is "  · " instead of "    · ".
- **Unchanged:** the legacy trees without `on_select`, which are the `sidebar` labels (still with the pinned "▸ " text) and the `sidenav` cards.

### ROADMAP 151

- **`time_picker` steppers:** they are icon-only ChevronUp / ChevronDown buttons instead of "▲" / "▼". Their names ("Increase hour", "Decrease minute" and so on) are unchanged.
- **Open `time_picker` row:** it centres its children, so the ":" sits level with the values instead of at the top.

### ROADMAP 150

These widgets now draw icons instead of disclosure glyphs that the Gallery's golden font (Noto Sans) lacks:

- **`IconName::ChevronUp`:** a new icon, Lucide `chevron-up`. `IconName::ALL` now lists 30 icons. See MIGRATION M27.
- **`combobox`:** the toggle is an icon-only button. It draws ChevronDown when closed and ChevronUp when open, instead of "▾" / "▴". Its names, "Show options" and "Hide options", are unchanged.
- **`navigation_menu`:** a parent with children draws a trailing ChevronDown icon. Its label and name are now "Products" instead of "Products ▾". The active child no longer has a "▸ " prefix; it keeps the primary colours and reports selected to assistive technology.
- **`stepper`:**
  - The active step's arrow is the ChevronRight icon instead of a "▶" label.
  - The row centres its children, so the arrow sits level with the labels.
  - `StepperBuilder::build()` now requires `M: 'static`, as `From<StepperBuilder<M>>` already did. See MIGRATION M27.

### ROADMAP 149

These widgets now draw icons instead of glyphs the Gallery's golden font (Noto Sans) lacks:

- **Arrow buttons:** the `date_picker` month arrows, the `transfer` move buttons and the `pagination` page arrows are icon-only buttons with Chevron icons instead of "◀" / "▶" and "◂" / "▸". Their names are unchanged.
- **`date_range_picker`:** it draws the Calendar icon and a ChevronRight separator instead of "📅" and "→".
- **`mobile::search_bar`:** it draws the Search icon in the MutedForeground token instead of "🔍".
- **`copy_button`:** in its copied state it draws the Check icon. The default copied label is now "Copied" instead of "Copied ✓".

### ROADMAP 148

- **Todo audit:** `docs/status/todos.md` had 17 open items that earlier ROADMAPs had already finished. Each is now ticked, with the ROADMAP that finished it.
- **Stale doc:** the `checkbox_cards` option doc still said checked options show "☑" and unchecked ones "☐"; since ROADMAP 137 they show a check icon or an empty box of the same size.
- **No code or API changes.**

### ROADMAP 147

These glyphs no longer render as missing-glyph boxes:

- **`rating`:** stars are drawn, solid Warning for given stars and a MutedForeground outline otherwise, instead of "★" / "☆".
- **`carousel`:** the arrows draw the ChevronLeft and ChevronRight icons instead of "◀" / "▶". Their "Previous slide" and "Next slide" names are unchanged.
- **`select`:** the caret is the ChevronDown icon instead of "▾".
- **`search_input`:** it draws the Search icon instead of "⌕".
- **`indicator`:** it draws a dot in the status colour instead of a colour emoji:
  - **Online:** a solid Success dot.
  - **Busy:** a solid Danger dot.
  - **Away:** a solid Warning dot.
  - **Offline:** a MutedForeground ring.
  - **Ping:** a halo around the dot, instead of an appended "◌".
  - **Accessibility:** the row is now named by its label and status, for example "Syncing, Online", and the label is decorative. Before, the emoji was read aloud, as in "green circle".
- **Kept for plain-text contexts:** `IndicatorStatus::glyph()`.

### ROADMAP 146

- **Marks:** `radio`, `carousel` page dots and `timeline` bullets now draw their marks on a canvas instead of "●" / "○" text glyphs, which most UI fonts lack and the Gallery showed as missing-glyph boxes.
  - **Radio:** a selected radio draws a Primary ring around a dot, and an unselected one a MutedForeground ring. Both inks keep at least 3:1 contrast against surfaces and backgrounds in every theme.
  - **Carousel:** the current page is a solid Primary dot and the others are rings.
  - **Timeline:** bullets are solid Foreground discs.
  - **Accessibility:** the marks are decorative, so names and states are unchanged.
- **`mobile_carousel` page buttons:** each now shows its page number, `1`, `2`, ..., instead of a glyph. The Primary variant and the "Slide N, current" name still mark the current page, and the name contains the visible number.
- **Radio rows:** they centre the mark and the label vertically.

### ROADMAP 145

- **Scrims:** `drawer` and `mobile_drawer` scrims now paint the translucent `scrim` token, as `backdrop` does since ROADMAP 128. Before, they used the opaque `surface_overlay`, which hid the page behind an open drawer.
- **Closed indicators:** both draw the vector Menu icon instead of a "☰" label, which most fonts showed as a missing-glyph box.
- **Closed `mobile_drawer` height:** it now reserves its handle's height. A stack's children are absolutely positioned, so the closed stack had collapsed and its handle overlapped the content after it.

### ROADMAP 144

- **Value-axis ticks:** with `.axis_labels(true)`, `bar_chart`, `line_chart`, `area_chart` and `scatter_chart` now label value ticks of 1, 2 or 5 times a power of ten, and each label sits on its own gridline.
  - **Range:** the value range widens to the nearest ticks. A `value_range` you set on bars or lines is kept as given, with only its ends labelled. Scatter x ranges snap to ticks too.
  - **Gridlines:** bars draw them. Lines draw one per tick instead of their single mid line. Area and scatter follow the ticks instead of quarters.
- **Value labels:** they now centre on the inner plot edges. Before, they sat at the canvas edges, about 12 px from the plotted extremes.
- **Short charts:** where the ticks are closer than a caption, only the end ticks are labelled, but every tick keeps its gridline.
- **Flat range:** its one gridline is mid-height rather than NaN.
- **Unchanged:** charts without axis labels.

### ROADMAP 143

- `area_chart` and `scatter_chart` gain `.axis_labels(bool)`, off by default, which is also a public field.
  - **Area:** the value range beside the plot and each point's label under it. With labels on, the points sit at the centres of equal slots, as line points do since ROADMAP 138.
  - **Scatter:** the y range beside the plot and the x range under it, with the min at the plot's left edge and the max at its right.
  - **Edge cases:** an empty scatter stays a bare canvas with no "inf" ranges. A single value shows one label.
- Both charts then build a column keyed by the chart id around their canvas, which keeps its `{id}_chart` or `{id}_scatter` key and summary. The captions are decorative.
- The Gallery Charts page turns both on and drops the ranges it had written into the section titles.

### ROADMAP 142

- Close, dismiss and remove buttons draw the Lucide Close icon on an empty label instead of a "✕" text label. They keep their names ("Close", "Dismiss", "Remove …"). This covers:
  - lightbox, title_bar and window_controls;
  - alert, banner and tag;
  - tag_input and mobile_banner;
  - mobile_drawer, drawer, fullscreen and modal;
  - notification and toast.
- The passive modal and fullscreen close, and multi_select's tag close, are decorative Close icons instead of "✕" labels.
- In the Gallery, the dismiss button showed a missing-glyph box, because the bundled font has no "✕". It now shows the icon.

### ROADMAP 141

- **`text_field` error:** a decorative warning icon in the danger colour beside the plain message, instead of a "⚠ " prefix. The message is still read as the input's validation description.
- **`form_field` error:** a warning icon named "Error" beside the plain, readable message. It is now a row instead of a "⚠ Required" label.
- **`form_message().with_icon(true)`:** draws the tone's named vector icon ("Notice", "Info", "Success", "Warning", "Error") instead of an "ℹ / ✓ / ⚠ / ✕" label.

### ROADMAP 140

- `result`, `notification`, `toast` and `mobile_banner` draw a named Lucide status icon instead of a "✓ / ✔ / ✕ / ✗ / ⚠ / ℹ / i / !" text glyph:
  - success, warning, error and info use the circle-check, triangle, circle-x and circle-i icons;
  - a primary toast uses a check.
- Each icon is a canvas named for assistive technology ("Success", "Error", "Warning", "Info"; "Notice" and "Done" for neutral and primary toasts), because the status is not in the text beside it.
- `result`, `notification` and `toast` draw the icon in the status colour.
  - A new test checks that the success, warning, danger, info and primary colours keep 3:1 non-text contrast on surface and background in every theme pack.
  - `mobile_banner` icons use the text colour, because several themes' status colours fall under 3:1 on the soft banner backgrounds.
- `NotificationType::icon_char` and `MobileBannerTone::icon_char` are unchanged. They are no longer drawn.

### ROADMAP 139

- **`checkbox`:**
  - The row is now a check box for assistive technology: `AccessRole::CheckBox`, named by its label and reporting checked. Its label text is decorative.
  - It now sends `on_click` unless disabled. Before, the message was stored but never sent.
  - The indicator card holds a check icon, or an equal blank, instead of a "✓" label.
- **`AccessRole::CheckBox`:** new. The accessibility bridge reports it as a check box with its toggled state. `AccessRole` is `#[non_exhaustive]`, so this is additive.
- **Passive `mobile_chip`** (no `on_tap`): a selected chip draws a check icon beside the plain text instead of a "✓ " prefix. It is now a row, not a label.
- **Passive `bottom_navigation`** (no `on_select`): each item is a row named by its label, with a vector icon and a decorative label, instead of "ⓘ ▣ Label" text. The selected item reports the current page and its label is underlined, a cue that is not colour alone.

### ROADMAP 138

- `bar_chart` and `line_chart` gain `.axis_labels(bool)` and `.legend(bool)`, both off by default. Each is also a public field of the same name.
- With either one on, the chart builds a column keyed by the chart id around its canvas. The canvas keeps its `{id}_chart` key and accessible summary. The column holds:
  - the value range (max at the top, min at the bottom) beside the plot;
  - the category labels under it;
  - a wrapping legend of colour swatches and names: series names, or the category names for a one-series bar chart.
- All captions are decorative (`Label::decorative`), because the canvas' accessible label already summarises the data.
- With axis labels on, line points sit at the centres of equal category slots and the plot uses a fixed 12 px side inset, so each label sits under its bar group or point.
- Charts without them are unchanged: still a single canvas, painted as before.

### ROADMAP 137

- Selection glyphs leave the painted text:
  - `checkbox_cards`, `radio_cards` and `slider_marks` buttons show the plain title and draw a Lucide check icon when chosen. `checkbox_cards` drops the "▸" focus prefix; the focused card is still the interactive variant.
  - `mobile_segmented` segments are plain and report pressed, as `segmented_control` does; the selected one no longer reads "▣ … (selected)".
  - The passive (no-callback) `checkbox_cards` and `radio_cards`, and the open `multi_select` dropdown, show a decorative check icon, or an equal blank, beside the plain label instead of "☑ / ☐", "◉ / ○" or "✓ ".

### ROADMAP 136

- Every intra-doc link resolves: `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` and `cargo doc -p acmeui-ui --all-features --no-deps` are warning-free. Their 36 unresolved links, in acmeui-core, -theme, -style, -widgets, -ui, the Gallery and the playground, now point at real items. CI checks both on Ubuntu.

### ROADMAP 134

- Line and bar chart data API. `ChartSeries::new(name, values)` is a named series with one value per category. `line_chart` and `bar_chart` gain:
  - `.series(..)` to add a series;
  - `.categories(..)` to label the categories; they default to the points' or bars' labels;
  - `.points(..)` / `.bars(..)` to add data in bulk;
  - `.value_range(min, max)` to fix the scale.
- Points or bars form the first series, and each further series takes the next palette colour (primary, success, info, warning, danger). Several bar series are grouped by category; a single series still colours each bar in turn.
- Negative values now draw below a zero line; they used to be clamped (line) or skipped (bar). A non-finite value is missing: the line breaks there and no bar is drawn.
- The accessible label summarises the data, for example "Bar chart, 2 series over 4 categories: North 47 to 93; South 58 to 80". It used to say only "BarChart — 4 bars".
- The Gallery Charts page shows a two-series bar chart and an actual-versus-target line chart.

### ROADMAP 133

- The 24 placeholder components are **experimental**: the 0.3.0 compatibility promise does not cover them, and any release may change or remove them. They are the 12 `browser` placeholders (`audio_player`, `code_viewer`, `document_viewer`, `embed`, `map_view`, `media_grid`, `pdf_viewer`, `rich_text`, `url_preview`, `video_player`, `web_frame`, `web_preview`) and the 12 `charts` placeholders (`box_plot`, `bubble_chart`, `candlestick_chart`, `funnel_chart`, `heatmap`, `histogram`, `parallel_coordinates`, `radar_chart`, `radial_bar`, `timeline_chart`, `treemap`, `waterfall`). Their module and constructor docs say so, and [SDK guide section 7](guides/SDK_GUIDE.md#experimental-components) lists them. No API changes.

### ROADMAP 132

- `qr_code()` gains `.error_correction(QrErrorCorrection)`: level `L`, `M` (the default, as before), `Q` or `H`. The encoding mode is chosen automatically for the whole value: numeric for digits, alphanumeric for upper-case letters, digits and ` $%*+-./:`, otherwise UTF-8 bytes, so a numeric or upper-case value needs a smaller code. The capacity follows the level (2,953 bytes at L, 2,331 at M, 1,663 at Q, 1,273 at H), and a value that does not fit says so with the level in its accessible label.
- The Gallery Foundations page adds a level-H code in alphanumeric mode beside the existing one.

### ROADMAP 131

- **Breaking:** icons are Lucide 1.91.0 vector drawings (ISC; notice in `crates/acme-widgets/assets/lucide/LICENSE`). `IconName` moves to acmeui-widgets (still `acmeui_ui::IconName`), gains Filter, Save, Edit, Share, Home and Delete, and is non-exhaustive. `IconSet` (default `Lucide`) and `paint_icon` draw an icon; `scripts/gen_lucide_icons.py` regenerates the geometry from the vendored SVGs.
- **Breaking:** `Button::leading_icon` / `trailing_icon` take an `IconName`; the layout reserves their room and `Button::content_layout` places them with the label. `command_bar().action` takes an `IconName`. `Canvas` gains `decorative`, which keeps it out of the accessibility tree. [Migration M20](guides/MIGRATION.md#m20-vector-button-icons-breaking-roadmap-131)
- `icon()` is a decorative canvas in the theme foreground (or its fixed colour, which it previously ignored). icon_button, bottom navigation, float button, speed dial, sidebar, mobile action, list item, chip and search draw vector icons, so no accessible name carries a glyph; an icon-only button is named after its icon. The bottom navigation reports its current item instead of ▣/▢ markers, and a selected chip reports itself pressed.
- command_bar: the search input fills the room beside the actions (at least 120 px); unsized, it collapsed to zero width and its placeholder painted over the first action.

### ROADMAP 130

- **Breaking:** acmeui-widgets `Label` gains `decoration` (acmeui-style `TextDecoration`: `None`, `Underline` or `Strikethrough`), set with `LabelBuilder::underline()` / `strikethrough()`. Hosts draw it in the text colour along acmeui-text's `TextLayout::line_extents()`, with `TextDecoration::line_rect`.
- `text()` with `TextType::Delete` or `Underline` draws a line instead of painting `~~` or `_` markers. `TextType::Mark` is a keyed `WarningSoft` chip like inline code instead of `==` markers.

### ROADMAP 129

- **Breaking:** the `badge` `build()`, `alert` and `banner` `build_default()` / `From`, and `watermark()` default builders now emit theme tokens resolved at paint time, so they follow the current theme. Before, they fixed colours from `Theme::light()`. `build_with_theme`, `build(&theme)` and `watermark_with_theme` still fix a theme's colours.
- **Breaking:** `WatermarkBuilder::color` is a `ColorToken`. acmeui-style `ColorToken` gains `SuccessSoftForeground`, `WarningSoftForeground`, `DangerSoftForeground` and `InfoSoftForeground`, resolved by the new `Theme::readable_ink`.
- acmeui-widgets `Label::text_color_in(theme)` resolves a label's ink and scales its alpha by `Styled::opacity`, which label text used to ignore. The Gallery hosts use it.

### ROADMAP 128

- **Breaking:** acmeui-theme `ColorTokens` gains `scrim` (`SCRIM_LIGHT` 40%, `SCRIM_DARK` 60%, `SCRIM_HIGH_CONTRAST` 80% black in the built-in packs) and optional `success_foreground`, `warning_foreground`, `danger_foreground` and `info_foreground`. Theme JSON reads and writes them.
- **Breaking:** acmeui-style `ColorToken` gains `Scrim` and the four status foreground tokens. A status foreground token is the theme's own colour, or else `Theme::contrasting_foreground` (new) of the fill.
- `backdrop` paints the theme's scrim over its whole area; it was transparent. `status_tray` chips use theme tokens, so they follow the current theme. `resolve_tone` prefers a theme's own status foreground.

### ROADMAP 127

- **Breaking:** `carousel` sends `on_prev` and `on_next` in place of one `on_change`, and `zoom_view` sends `on_zoom_in` and `on_zoom_out` in place of `on_zoom_change`.
- `action_sheet` gains `on_cancel`; Cancel sent nothing before.
- `command_bar().id(..)` keys the bar, `{id}_search` and `{id}_action_{n}`; without it the keys are unchanged.
- `accordion().id(..)` keys the column and `{id}_title_{n}`, and each title reports expanded through the new `AccessState::expanded` (`Styled::access_expanded`).

### ROADMAP 126

- **Breaking:** acmeui-style `Style` gains `access: Option<Box<AccessState>>` (role hint, name, checked, selected, current, value) with `Styled` setters, and `WidgetNode::access_state()` reads it. The accessibility bridge reports it.
- acmeui-ui components report state instead of glyph-prefixed names:
  - `radio` is a named radio button reporting checked, and sends its `on_click`; `radio_group` is a radio group.
  - `rating` reads "Rating" with value "3 of 5", and `carousel` dots read "Slides" with value "1 of 2".
  - The active `stepper` step reports current, and `date_range_picker` glyphs are decorative.
  - `toggle_group` items are pressed toggle buttons that send `on_select`.
  - `button_group` is a radio group, and `taskbar` windows are pressed toggle buttons.

### ROADMAP 125

- **Breaking:** the 14 library crates are renamed to `acmeui-*` (owner decision D2): `acmeui-core`, `acmeui-ui`, `acmeui-widgets` and so on, with Rust paths `acmeui_core::` and so on. Depend on the new names and update imports. Directories stay `crates/acme-*`, and the apps keep their names.

### ROADMAP 124

- Showcase Gallery: assistive-technology focus inside the desktop notification pauses its countdown, as the pointer does. Moving focus out, or a key or press that releases it, resumes it with the time that was left.
- acme-ui: `notification` action and close button keys carry the notification id instead of `notif_action` and `notif_close`.

### ROADMAP 123

- acme-ui: `paragraph(..).ellipsis(true)` counts grapheme clusters. Its byte slice panicked on any Chinese paragraph over 80 bytes. acme-ui now depends on the workspace's `unicode-segmentation`.
- acme-ui: inline `code` and `text(..).code()` are a small keyed chip without literal backticks, and `code` honours its variant. `text()` secondary and disabled text take the muted ink.

### ROADMAP 122

- Showcase Gallery: the Layout desktop catalog shows an interactive `command_bar`, whose actions report the last one to Gallery state, and the native catalog adds `native_template`. 8 real gaps remain.
- Found, not changed: button `leading_icon` and `trailing_icon` are stored but never painted, and `command_bar` uses fixed keys. Both are API decisions.

### ROADMAP 121

- Showcase Gallery: a Design System "Catalog — native platform adaptation and templates" section shows `native_button_for` for six platform profiles side by side, `native_button`, `default_template` and `native_template_for`. A test checks each button's height against its profile. 10 real gaps remain.

### ROADMAP 120

- acme-ui: twelve browser components that only render a card with a label carry `Placeholder:` module docs, checked by `source_guards`. They are `audio_player`, `code_viewer`, `document_viewer`, `embed`, `map_view`, `media_grid`, `pdf_viewer`, `rich_text`, `url_preview`, `video_player`, `web_frame` and `web_preview`.
- acme-ui: an open `lightbox` lays out as a keyed column instead of a zero-height stack, so later content no longer draws over it. `carousel`, `lightbox` and `zoom_view` button keys carry their id instead of fixed strings.
- Showcase Gallery: an Overlay "Catalog — media and browser components (static previews)" section shows `carousel`, `lightbox` and `zoom_view`. 14 real gaps remain, with 24 placeholders listed apart.

### ROADMAP 119

- acme-ui: each `button_group` item button reports whether it is selected, so assistive technology can read and change the selection. Before, the selected item was only drawn in a different card.
- Showcase Gallery: an Inputs "Catalog — selection and transfer inputs" section shows 7 components, with an interactive `button_group`. Every input constructor is now shown; 30 real gaps remain.

### ROADMAP 118

- acme-ui: `taskbar` button keys carry the taskbar id (`<id>_start`, `<id>_item_<i>`). Before, fixed keys gave two taskbars one retained identity. The active window item is exposed as selected, where before only its colour showed it.
- Showcase Gallery: a Layout "Catalog — desktop components (static previews)" section shows 10 desktop components; 42 real gaps remain.

### ROADMAP 117

- acme-accessibility: a Dialog is named by its title for assistive technology. Before, every dialog was unnamed.
- acme-ui: `confirm_dialog` and `command_palette` show their title as the first content label, as `modal` does. Before, the title was set on `Dialog` alone, which paints no title, so it was invisible.
- Showcase Gallery: both dialogs join the Overlay catalog as open, modeless inline previews; 53 real gaps remain.

### ROADMAP 116

- acme-ui: an open `hover_card` lays the card out under its trigger. Before, both sat in a zero-height stack: the card covered the trigger, and later content drew over both.
- Showcase Gallery: catalog entries for `hover_card`, `bottom_nav`, `bottom_sheet`, `pull_to_refresh`, `search_bar`, `section` and `resizable`; 55 real gaps remain.

### ROADMAP 115

- acme-ui: `accordion` keys each section title `accordion-title-<index>`. Before, every title shared one key, and so one retained identity.
- acme-ui: `skeleton_shape` lays out at its width and height, with a radius for its shape. Before, it dropped the size and painted nothing.
- Showcase Gallery: a Foundations "Catalog — primitives, typography and lists" section shows 22 components, and the `textarea` entry is captioned as a read-only placeholder.
- Showcase Gallery: the inventory lists the 12 placeholder charts apart, and a test requires every `Placeholder:` constructor to be listed or captioned. 63 real constructors remain.

### ROADMAP 114

- acme-ui: the `password_input` eye toggle is named "Show password", exposes whether the password is shown as its toggled state, follows `disabled`, and sends `on_toggle_visibility`. Before, it was named only "👁" and was never wired.
- Showcase Gallery: an Inputs "Catalog — input components (static previews)" section shows 22 input components. The inventory no longer counts `.name(` method calls; it now lists 98 constructors.

### ROADMAP 113

- acme-ui: `image_list` lays its items out `cols` to a row as muted placeholder tiles showing the alt text. Before, each item was a label in a zero-size stack that painted nothing, and `cols` was ignored.
- Showcase Gallery: a Layout "Catalog — layout components" section shows 15 layout components; the Gallery inventory drops to 117 constructors.

### ROADMAP 112

- acme-ui: `divider` and `labeled_divider` draw full-width rules in the `Border` token; `divider` used to paint nothing. The `skeleton` card fills its sized column instead of laying out with zero height.
- Showcase Gallery: a Foundations "Catalog — display components" section shows 23 display components. A Gallery test keeps an inventory of the 134 acme-ui constructors still without Gallery evidence.

### ROADMAP 111

- Showcase Gallery: a tour step change scrolls its target into view once, by the smallest amount that shows it 16 px inside the viewport. The user's own scrolling afterwards is left alone.

### ROADMAP 110

- Showcase Gallery: the pointer over the desktop notification pauses its countdown. Moving away or leaving the window resumes it with the time that was left, and the status line says "Countdown paused" while paused.

### ROADMAP 109

- acme-ui: `qr_code` paints a scannable QR code (Model 2, byte mode, level M, versions 1 to 40, up to 2,331 UTF-8 bytes) instead of a decorative pattern. Modules are whole pixels inside the four-module quiet zone, dark on light in every theme. The accessible label is `QR code: {value}`. The builder API is unchanged.
- Dev only: `rqrr` 0.10 decodes the painted codes in tests (acme-ui and the Gallery).

### ROADMAP 108

- Showcase Gallery: each tour step now targets a keyed card. The Gallery outlines the current step's target in the ring colour, and the outline follows Previous, Next, Finish and Restart.

### ROADMAP 107

- acme-widgets: the `painter_bridge` card fill now resolves the card's `Styled::bg` token against the active theme first, then the fixed `background_color`, then the variant surface. Before, a `card(..).bg(token)` compiled but was ignored. The Gallery painters do the same.
- acme-ui: `focus_ring` fills with the `Ring` token, and `page_header` descriptions use `MutedForeground`. Neither reads `Theme::light()` colours any more.

### ROADMAP 106

- acme-ui: text in the static `link`, `diff_viewer`, `search_bar` and `drag_region` now takes its colour from the active theme, so dark mode and other theme packs recolour it. These components used to read colours from `Theme::light()`. They now set theme tokens through the existing `Styled::text_color`, as `hero` and `section` already do.
- Showcase Gallery: the Foundations page shows link and diff text whose colour follows the theme.

### ROADMAP 105

- Showcase Gallery: a desktop notification shown again with "Show notification" now dismisses itself after the component's `duration_secs`, which defaults to 5 seconds.
  - The Gallery owns the deadline, as it does for the mobile notification and the snackbar. Close cancels it.
  - The status line also counts expirations.

### ROADMAP 104

- acme-ui: choice buttons that paint their state as a glyph are now named by their plain text and expose the choice as a toggle. This covers `radio_cards`, `checkbox_cards` and `slider_marks` (for example "◉ Pro", "☑ Email", "▣ 50").
- acme-ui: the `combobox` toggle is named "Show options" or "Hide options".
- acme-ui: twelve passive glyphs that decorate nearby text are now decorative labels: the select arrow, search icons, markdown bullet, drawer handles, the passive modal and fullscreen "✕", the drag grip, the date-range arrow, the multi-select chip "✕" and the lightbox placeholder.
- Showcase Gallery: a new test checks that no clickable node on any page is named only by glyphs.

### ROADMAP 103

- Showcase Gallery: assistive technology `SetValue` (UIA ValuePattern) now edits the exported text fields. Before this, the fields advertised `SetValue` but the Gallery refused every request.
  - Each `EditHost` records the layout node of the input it paints, which is the exported node.
  - A `SetValue` replaces the whole text through the edit engine, as one undoable edit. It cancels any composition first, and an empty value clears the field.

### ROADMAP 102

- Showcase Gallery:
  - The Inputs page has an editable `text_field` and an `input_group` with an Open button.
  - The Mobile search's private host became a shared `EditHost`, configured by input key, placeholder and action buttons.
  - Tab walks the page's hosts in order, and Shift+Tab goes backwards.
  - A press or a lost window focus blurs the other hosts. F6–F8 and an active card or segment host keep their keys.

### ROADMAP 101

- acme-accessibility: every exported node with bounds advertises `ScrollIntoView`, so on Windows it exposes UIA ScrollItemPattern. Screen readers can bring text below a scrolled viewport into view. Text still does not advertise `Focus`.
- Showcase Gallery: `ScrollIntoView` and the assistive-technology focus ring also work for nodes without a hit region. They fall back to the open popover panel rectangles and to each page node's layout rectangle, recorded every frame while assistive technology is active.

### ROADMAP 100

- `Button::with_accessible_name` / `Button::accessible_name`: a name for assistive technology that does not change what is painted. The accessibility bridge prefers it over the navigation label and the painted label.
- `IconName::accessible_name`: a short English name for controls that paint only an icon.
- acme-ui: 27 components whose buttons paint only a glyph now name them. Examples: the close, dismiss and remove buttons (with the tag text), previous and next, first and last page, the steppers, zoom, the window controls, the transfer arrows, `icon_button`, `float_button`, the speed-dial toggle, carousel dots and icon-only bottom navigation. Screen readers no longer read "✕" or "◀".

### ROADMAP 099

- Showcase Gallery: popover panels (the context-menu submenu and the dropdown list) are reachable by assistive technology. Their exported controls carry the painted rectangles, and an AT click activates them. Before this change, the controls had no bounds and their hit regions used the detached panel layout IDs, so an AT click found nothing.

### ROADMAP 098

- `toast` messages are live regions. Danger and Warning tones are assertive; the other tones are polite.
- The showcase Gallery exports its visible snackbar as a second subtree under the root. Every snackbar ID has `1 << 60` set, so it can never repeat a page ID. Undo and Dismiss activate through assistive technology, and focus leaves with the snackbar.

### ROADMAP 097

- `action_sheet` wires `on_select`: an enabled action sends `on_select(index)`, where `index` counts every added action. Disabled actions render as disabled buttons and send nothing. Destructive actions use the `Danger` button variant; they used `Primary` before. Before this change no action sent a message.
- `image_gallery` honours `columns`: thumbnails wrap into rows of `columns`. They used to share a single row.
- The showcase Gallery's Mobile page shows both components.

### ROADMAP 096

- The showcase Gallery outlines the control that assistive technology focused, in the theme's ring colour with the medium radius plus the 2 px gap. Page controls move with the scroll and are clipped to the viewport. A pointer press or key press releases that focus and its ring.

### ROADMAP 095

- Linux (and the BSDs) build AccessKit's AT-SPI adapter (`accesskit_winit` features `accesskit_unix` and `async-io`), so Gallery trees reach Orca over D-Bus instead of a no-op adapter. The zbus stack is a dependency only on those targets.
- The workspace uses `resolver = "3"`, so locking prefers dependency versions that support `rust-version` 1.88. `uuid` is locked to 1.26.1; 1.29 needs Rust 1.89.

### ROADMAP 094

- The showcase Gallery (`apps/acme-gallery`, package `acme-ui-gallery`) opts in to platform accessibility. It builds its tree only once assistive technology asks for one. Click and Activate run the same activation as a pointer click. Focus lands only on exported nodes and is forgotten when the node leaves the tree. ScrollIntoView scrolls page controls into the viewport, and the page body is exported under the Gallery's scroll offset.
- `acme-platform`: an application that returns no tree for the first assistive-technology request gets a redraw, so its next frame sends the tree.

### ROADMAP 093

- Exported `Label` nodes carry their text as the AccessKit value as well as the label. AccessKit platform adapters name a Label from its value, so UI Automation showed every text element with an empty name.
- The original Gallery's Anatomy diagram draws its box lines as decorative labels and gives screen readers one hidden sentence instead.

### ROADMAP 092

- Runtime windows can expose their accessibility tree to the platform: Windows UI Automation and macOS NSAccessibility through `accesskit_winit` 0.29; other targets get a no-op adapter ([ADR 0008](adr/0008-platform-accessibility-adapter.md)).
- New `Application` methods, all with defaults:
  - `accessibility_enabled` (default `false`)
  - `accessibility_tree`, called when assistive technology asks and after each presented frame while it is active
  - `accessibility_action`, which receives requests on the UI thread in arrival order
- The runtime scales the tree's root from logical to physical pixels. Apps that do not opt in keep the old window creation path.
- The original Gallery opts in. Click and Activate move keyboard focus to the target and use Enter activation.

### ROADMAP 091

- `AccessibilityAdapter` no longer presses at `(0, 0)` when a Click, Activate, Expand or Collapse target has no bounds. That press could hit whatever control sits in the top-left corner. Such a request now yields only the focus change.
- New `route_action_checked` and `handle_request_checked` return `RoutedAction { events, missing_bounds }`, so a host can log the target or activate it another way.

### ROADMAP 090

- `text_field` and `input_group` embed the foundation `TextInput` keyed `{key}__input`, as `mobile_search` does, instead of a Label that only looked like an input ([ADR 0007](adr/0007-text-entry-components.md)).
  - New builder methods: `value` and `readonly` on both, plus `disabled` and `on_input` on `input_group`. `text_field`'s `disabled` and `on_change` now reach the input.
  - The `text_field` label becomes the input's accessible name. An error marks the input invalid, with the message as its description. The visible copies are decorative.
  - `TextFieldSize::Small` gives a 32 px input.
  - `input_group` fills its parent's width.
  - Hosts own editing by the input key.
- `textarea` is documented as a read-only multi-line display (`Placeholder:`): `acme-textinput` edits a single line, and `on_input` is never sent.
- The builders gain public fields (`value`, `readonly`, `disabled`, `on_input`), which breaks code that builds them with a struct literal. No code in this repository does that.

### ROADMAP 089

- `DatePicker` reports the full picked date: new `CalendarDate { year, month, day }` (displays as `YYYY-MM-DD`) and `on_select_date(fn(CalendarDate) -> M)`. Each day cell's click and keyboard activation send that cell's date. It takes precedence over `on_select_day`, which carries only the day and is kept.
- `DatePickerBuilder` gains the public field `on_select_date`; code that builds it with a struct literal must add the field (no such code in this repository).

### ROADMAP 088

- A label whose font size is zero, negative or NaN lays out as a hidden slot: no size, no gap, no wrap position. `VisuallyHidden` and `LiveRegion` (both font size 0) no longer take a 16 px line and a gap. They are still exported to the accessibility tree with their text and live level.

### ROADMAP 087

- `LayoutEngine` keeps its Taffy tree between calls and matches nodes by `NodeId`. Unchanged subtrees keep Taffy's layout cache; nodes that left the tree are removed. Snapshots are identical to a new engine's. A repeated frame of 500 nodes drops from 4,149 to 1 allocation and from about 2.5 ms to 0.17 ms. Reuse one engine per view to benefit.
- Text leaves are still re-measured on every `compute_with_text` call, because the `FontSystem`, its default family or the scale can change between calls; their shaping is cached since ROADMAP 086.
- `LayoutEngine` is now a struct with a private field instead of a unit struct: code that wrote `LayoutEngine` as a value must use `LayoutEngine::new()` or `LayoutEngine::default()` (no such use in this repository).
- A first layout (new engine) is about 5–9 % slower on the benchmark's balanced trees, from maintaining the `NodeId` map.

### ROADMAP 086

- `acme-text` keeps a bounded cache of shaped layouts in `FontSystem`. Repeated `shape` and `measure` calls with the same text, style, width, wrap mode and scale reuse the layout instead of shaping again. New `FontSystem::shape_cache_hits()`. A steady frame of 50 labels drops from 100,680 to 680 allocations.

### ROADMAP 085

- `acme-benchmark --check-budgets` fails when a case allocates more than its budget (baseline + 10 %, zero stays zero). CI runs it in the CPU evidence workflow and through `cargo test` on every platform. Timings are not gated.

### ROADMAP 084

- The CPU renderer reuses layer buffers across frames and composites only the region a layer drew. Output is unchanged; a steady frame with layers no longer allocates.

### ROADMAP 083

- `acme_text::FontSystem::shape_calls` counts shaping runs, including those inside `measure`, `shape_with_ellipsis` and layout text measurement.
- `acme-benchmark` JSON schema v2 records allocation events and bytes per call, with new cases for layout frame situations, text measurement and CPU layers.

### ROADMAP 079

- `acme_text::FontSystem::with_fonts` builds a font system from given font files only, without host fonts. `FontSystem::shape` returns an empty layout instead of panicking when no font face exists.
- Gallery screenshot goldens: five fixed Gallery frames rendered by the CPU renderer with a bundled Noto Sans are compared with PNG fixtures in CI.

### ROADMAP 074

- wgpu keeps a grow-only mesh mask instead of reallocating it when mesh extents change. Translucent strokes longer than one mesh now composite once. No API changes.

### ROADMAP 073

- Scene and Painter support anti-aliased solid triangle meshes, convex fills and joined strokes. Custom renderers must handle meshes. See [migration M18](guides/MIGRATION.md#m18-solid-triangle-meshes-roadmap-073).

### ROADMAP 070

- `acme_widgets::Label` gains a `decorative` flag. Add `decorative: false` to existing struct literals, or use `label_builder("■").decorative().build()` to omit a painted label from accessibility. [Migration M17](guides/MIGRATION.md#m17-decorative-labels-breaking-for-struct-literals-roadmap-070)

### ROADMAP 069

- IME preedit event and text-input cursors now use `acme_core::PreeditCursor` with extended grapheme indices. Hidden cursors suppress the composition caret. See [migration M16](guides/MIGRATION.md#m16-ime-preedit-cursor-breaking-roadmap-069).

### Audit follow-ups (ROADMAP 065, 2026-11-27)

- `ModalBuilder::open(bool)` (default `false`, like `ConfirmDialog`). A Modal
  could not open through the widget paint and hit bridges before; it now opens,
  and `backdrop` maps to the dialog's `modal` flag (blocks pointer input beneath
  the panel; no scrim is painted yet).
- `acme_textinput::handle_key` ignores every key except Escape while an IME
  preedit is active, so editing keys no longer change committed text under a
  composition. Hosts must clear the preedit when the IME is disabled or focus
  is lost. Read-only fields are not guarded. Manual 注音 validation is pending.
- `acme_textinput::handle_keyboard_shortcut` returns `true` only when the state
  or the clipboard changed (copy without a selection or clipboard, and paste
  into a read-only field or without clipboard text, now return `false`).
- A scroll container's content extent includes its trailing padding, so
  `ScrollMetrics::content_width`/`content_height` grow by the right/bottom
  padding when the content overflows. Content that fits is unchanged.
- Theme JSON rejects `\u` escapes that are not four hex digits (for example
  `\u+041`).
- `qr_code` and twelve chart stubs are documented as `Placeholder:`; the QR
  pattern is decorative and cannot be scanned.
- Every library crate ships `LICENSE-MIT` and `LICENSE-APACHE`.

### ScrollView sizing in constrained columns

- A `ScrollView` with an explicit pixel height keeps its preferred height by
  default, including inside another scroll view. The parent handles the
  overflow. Flex growth, percentage height, and the default automatic
  viewport can shrink to fit. Explicit `flex_shrink` and `min_h` styles take
  precedence.

### Surface finishes and segmented selection (2026-11-18)

- Added opt-in `SurfaceFinish` swatches and painting for metallic, glass, and
  solid surfaces. The Gallery demonstrates theme colors and high-contrast fallback.
- Added controlled selection, stable item keys, disabled options, and arrow-key
  navigation for `SegmentedControl`. The Gallery demonstrates scoped keyboard
  input and reports the selected period.

### Runtime window opening with owner windows (2026-11-17)

- `WindowRequest::Open { token, config, owner }` opens a new top-level window
  at runtime from any window's request batch. Start-up windows and runtime
  windows share one window + renderer initialisation path. With `owner` set,
  Windows creates an owned window (always above its owner, minimizes and is
  destroyed with it, no own taskbar button); other platforms ignore ownership.
  Without `config.position` an owned window is centred over its owner.
- `Application::window_opened(token, WindowId)` and
  `Application::window_open_failed(token, String)` report each open in request
  order; a successfully opened window has a redraw pending.
- `WindowRequest::RequestRedraw` marks the carrying window dirty and redraws it
  (for cross-window state changes).
- `Application::window_closed(WindowId)` is called after a window is removed via
  `WindowRequest::Close`, an unvetoed close request, or OS destruction. Closing
  any window but the last keeps the event loop running.
- A user close dispatch drains pending requests while the window is still
  live. A successful unowned replacement keeps the event loop running when
  the previous final window closes. After OS destruction, requests queued by
  `window_closed` are drained from surviving windows.
- `WindowConfig` now derives `PartialEq`. All new trait methods have no-op
  defaults; code that matches `WindowRequest` exhaustively must handle the two
  new variants.

### Immediate-mode Painter, HitTestLayer, Theme JSON & widget completion (ROADMAP 052, 2026-11-15)

- Added immediate-mode `acme_core::Painter`, `acme_widgets::Canvas`, and
  `painter_bridge`, plus `HitTestLayer` / `ClickDetector` and `hit_bridge`,
  migrating `apps/playground`, `apps/gallery`, and `apps/acme-gallery` off
  `Frame`/`scene_from_frame` with matching canvas hover/press hit indices.
- Added `HighContrastPack`, zero-dependency `Theme::to_json` / `Theme::from_json`
  with UTF-8-safe escape parsing and spacing/radius/typography validation,
  `KeyModifiers`/`KeyInput` (`acme-platform`), `LiveRegion` (`acme-accessibility`),
  `FrameDirtyTracker`, and UTF-8 boundary clamping in `acme-textinput`.
- Added `ProgressRing`, `QRCode`, chart painter migrations, `DropdownMenu`,
  `Drawer`, `DatePicker`, `Combobox`, `SliderMarks`, `BottomNav`, `PullToRefresh`,
  and P4 mobile builders (`MobileTabBar`, `MobileDrawer`, `MobileCarousel`).

### Close-request veto hook (2026-11-13)

- `Application::close_requested(&mut self, WindowId) -> bool` (default `true`) is
  consulted after `PlatformEvent::WindowCloseRequested` is delivered. Returning
  `false` keeps the window open (title-bar close, Alt+F4, taskbar close) so an
  application can confirm unsaved changes and close later with
  `WindowRequest::Close`. Existing applications are unaffected.

### Gallery theme-pack previews (ROADMAP 039, 2026-11-11)

- Design System now shows accent, surface, text and background swatches for
  every registered theme pack. The existing toolbar light/dark toggle updates
  all previews. Colors come directly from each pack; application theme cycling
  and the SDK API are unchanged.

### DataList density (ROADMAP 038, 2026-11-11)

- `data_list().density(DataListDensity::Compact | Default | Relaxed)` controls
  item and label/value spacing in both orientations. Default preserves the
  original geometry; typography, content and keys are unchanged. Gallery's
  Data page compares all six variants. See ADR 0004 for exact spacing values.

### Minimal UI feature dependencies (ROADMAP 037, 2026-11-11)

- `acme-ui` now declares `inputs → foundations` and `layout → inputs`.
  Selecting either `inputs` or `layout` with `default-features = false` now
  brings in its required icon/Form-validation modules and compiles. The default
  and full feature sets are unchanged. CI tests both minimal selections using
  existing suites and external consumer regressions.

### Paper square corners (ROADMAP 036, 2026-11-11)

- `PaperBuilder::square(bool)` forces zero corner radius independently of the
  existing elevation. Default false retains the previous radius, padding,
  children and outlined/elevated variant. External `PaperBuilder` struct
  literals must add `square: false` (or use `paper()` and setters); see ADR 0003.

### Full sizing percentage correction (ROADMAP 035, 2026-11-11)

- `Styled::{w_full,h_full}`, Tailwind `{w,h}::{full,screen}` and
  `Button.full_width` now use `Length::Percent(1.0)` (100% of the containing
  content box). Previously `100.0` made a 240 px root 24000 px wide. Existing
  explicit width/height overrides still apply; the layout engine's fractional
  unit is unchanged. Callers compensating for the old overflow should remove
  those workarounds. `screen()` remains a parent-relative alias for `full()`;
  no viewport-relative length unit is introduced.

### Multi-page glyph atlas (ROADMAP 011, 2026-11-07)

- `acme-core`: `ATLAS_PAGE_EDGE` (2048) and `ATLAS_MAX_PAGES` (8);
  `GlyphDraw::atlas_page`; `GlyphFormat` derives `Hash`. **Breaking** for
  `GlyphDraw` struct literals (MIGRATION M14).
- `acme-text`: `GlyphAtlasConfig`, `GlyphAtlas::with_config` and `Default`
  (2048² × 4 pages), `page_count`, `max_pages`, `page_evictions`;
  `AtlasUpload::page` and `PreparedGlyph::atlas_page` (**breaking** for
  literals). A full page opens the next; `begin_frame` evicts at most one
  least-recently-used stale page instead of clearing everything. Mid-frame
  eviction stays deferred. `GlyphAtlas::new` stays single-page; page edges are
  clamped to 2048; placement no longer moves the cursor after a failed glyph.
  Whitespace is no longer counted in `atlas_full_glyphs`.
- `acme-render-cpu`: per-page, lazily allocated atlases for pages `< 8`;
  whole-scene preflight unchanged; goldens unchanged.
- `acme-render-wgpu`: lazy 2048² page textures per format replace the two eager
  4096² atlases; uploads deduplicated by (page, format, rect) — the old key
  ignored page and format; text batches split per page in painter order.
  Real GPU drawing and device loss are NOT_RUN.
- Apps and the SDK consumer use `GlyphAtlas::default()`; new end-to-end test
  (`acme-textinput/tests/multipage_e2e.rs`) and benchmark case
  `text/atlas_pressure_multipage`.

### Accessibility walk mirrors layout IDs (ROADMAP 010, 2026-11-07)

- `acme-accessibility`: the sequential and bound walks consume IDs in exactly
  layout's order (tree rows, table header leaves and header row, cell leaves,
  row containers), so TreeItem, ColumnHeader, Row and cell nodes read their own
  layout rects, and widgets after a Tree/Table/DataGrid no longer read another
  node's rect. Sequential-path IDs equal layout IDs for lowered nodes; nodes
  layout does not lower (cell content, Dialog content, VirtualList children,
  Tooltip/Popover wrappers) take virtual IDs >= 2^56 and have no rect. Ragged
  rows group by their own cells; `column_count` covers the widest row; grids
  whose rows changed after `build()` keep the flat fallback.

### Structural accessibility and exact-area CPU coverage (ROADMAP 009, 2026-11-07)

- `acme-accessibility`: `Tree` exposes one virtual `TreeItem` per visible item
  (level, expanded, selected, position/size among visible siblings, bounds from
  the tree rect). `Table`/`DataGrid` cells are grouped into `Row` nodes under a
  header `Row` of `ColumnHeader`s; the table carries row/column counts (the
  header row counts as row 0), rows and cells carry indices, row/header bounds
  come from the table rect, and unselected rows/cells state `selected=false`
  when the selection mode can select them. Malformed grids keep the 008 flat
  layout. Retained-path virtual nodes use IDs from `2^56`, disjoint from
  retained (< `2^48`) and layout synthetic IDs. Sequential-path IDs of widgets
  after a Tree/Table/DataGrid shift by the virtual nodes inserted.
- `acme-render-cpu`: quad coverage is pixel area (analytic for sharp edges and
  corners, 8x8 supersample for pixels crossed by a rounded-corner arc); border
  coverage is outer minus inner area. `rounded_bordered.ppm` golden re-blessed
  (188 px, max channel diff 12). Clip edges remain pixel-centre snapped.

### Interaction and accessibility follow-ups (ROADMAP 008, 2026-11-07)

- `acme-accessibility`: a `TextInput` with `validation_message` is now
  `Invalid::True` and exposes the message as its AccessKit description
  (the `invalid` flag alone still marks it invalid, without description).
  Table and DataGrid cells get `Role::Cell` when their content is a label or
  container; controls inside cells keep their own role and actions. Tree items
  are unchanged: `Tree` exposes no per-item widget yet (see ROADMAP 008 report).
- Gallery: a pointer press no longer survives a page switch or a hit-list
  change, so a release cannot activate a different widget; hover is
  re-resolved from the pointer each frame.
- `examples/sdk-consumer/tests/migration_snippets.rs` compiles the MIGRATION.md
  after-form snippets (11 tests, M4/M10 have no library API). Fixed the M5
  snippet (undefined `snapshot`) and the M2 parsing table (`from_env_value`
  returns `Err`; only `from_env` warns and falls back to `Auto`).
- CI `CPU renderer evidence`: release `acme-benchmark --quick` smoke run,
  `benchmark.json` stored in the artifact. No thresholds.

### Packaging, licenses, migration (ROADMAP 007, 2026-11-07)

- Added `LICENSE-MIT` and `LICENSE-APACHE` (the workspace already declared
  `MIT OR Apache-2.0`) and `docs/guides/LICENSES.md`. `deny.toml` gains a
  `[licenses]` allow list of the 9 licenses actually used; CI runs
  `cargo deny check bans licenses sources`.
- Internal dependencies use `[workspace.dependencies]` with `path` + `version`,
  so every library crate packages; apps are `publish = false`. CI runs
  `scripts/check_package.py` (per-crate `cargo package --no-verify`).
- New `docs/guides/MIGRATION.md` (0.2.0 to the next release) and
  `docs/guides/RELEASE.md` (checklist, publish order, version drift; proposes
  0.3.0 — not applied).
- Correction: the v0.2.0 entry below says `route_action` returns `Option`; the
  code changed to `Vec` the next day (`229ca22`). Not listed before: `RenderBatch.clip`
  changed from `Option<[u32; 4]>` to `Option<[f32; 4]>`, and `Application` gained
  default methods `background_tick` / `background_poll_interval` (see MIGRATION.md).

### Audit reconciliation (PR #13, 2026-11-07)

- Added a font-independent allocator regression for frame-boundary overflow
  eviction, and multi-frame retained accessibility identity/focus/bounds
  coverage across insertion, reorder and removal. Retained binding already
  existed; the legacy sequential accessibility APIs are unchanged.
- Reconciled STATUS/todos, Rust 1.88 MSRV and the English/Traditional Chinese
  source inventory (199 category modules, not 199 fully interactive widgets).
- No atlas behavior change: `evict_stale` and `clear` remain immediate explicit
  operations, as defined by ROADMAP 006.

### Benchmarks and atlas lifecycle (ROADMAP 006, 2026-11-07)

- **Behaviour change (`acme-text` `GlyphAtlas`):** automatic eviction no longer
  clears the atlas in the middle of a frame once any glyph was used in it; that
  overwrote texels of glyphs already handed out, so glyphs in one
  `PreparedText` could overlap. A glyph that does not fit mid-frame is now
  dropped for that frame (`atlas_full_glyphs`), and `begin_frame` evicts
  entries idle for more than 60 frames after an overflow or above 75 % fill.
  `atlas_generation` therefore bumps at frame start, possibly earlier than
  before. `clear()` also resets a pending eviction request.
- `apps/benchmark` is headless (no window, no GPU device): warm-up plus sampled
  min/median/p95/mean, `--quick`, `--json PATH` (schema v1 with git SHA, rustc,
  OS/arch, profile, CPU), retained-tree and CPU-render cases. The `--window`
  path was removed. Methodology: `docs/guides/BENCHMARKS.md`; no FPS targets or
  CI thresholds.
- New atlas lifecycle tests (`crates/acme-text/tests/atlas_lifecycle.rs`):
  600-frame Latin/CJK/emoji rotation on a 256x256 atlas, explicit clear,
  hot-set accounting, deferred-eviction regression. Known limitation (ignored
  test): a glyph is dropped while every entry was used within 60 frames.

### Retained IDs in remaining apps (2026-11-07)

- V2 Showcase and Playground frame layouts now consume retained identities,
  with complete sequential fallback when reconciliation or binding fails.
- Showcase sidebar keys are unique and category pages have separate identities.
- Playground preserves its legacy layout styles/measurement and fixes obsolete
  child indices that made its real frame panic on a leaf node.
- Added real-builder/frame, stable-ID, layout/hit parity and fallback regressions.
  Native visual, physical-DPI, IME and screen-reader acceptance remains separate.

### Focus, semantics, DPI/IME automation (ROADMAP 004-005, 2026-11-07)

- Gallery keyboard focus is keyed by stable identity (retained node + message).
  Fixes an Enter/Space index-out-of-bounds panic after switching to a page with
  fewer controls, and focus drift on page/tree/table changes. Accessibility
  focus follows keyboard focus; `AccessibilityAdapter::clear_widget_focus` added.
- Accessibility semantics: TextInput name/value/`PasswordInput` (password text
  never exposed), disabled/read-only/invalid, `SetValue` only when editable;
  Buttons expose `Click` only when enabled; TabBar children are `Tab` with
  selected state; selected NavRail item; modal dialogs.
- Text input: `move_cursor_to_offset` snaps to a grapheme boundary (a mid-char
  offset made caret geometry panic); committed text clears the preedit; Escape
  cancels an active composition before blurring; new `scroll_caret_into_view`.
- Gallery TextInput: the field was laid out one line (21 px) tall, clipping text
  to a ~5 px band; it now reserves the theme control height. Overflowing text
  scrolls so the caret and IME candidate rect stay inside the field.
- Automated DPI evidence at 1.0/1.25/1.5/1.75/2.0: Gallery logical layout and IME
  caret drift measured 0.0 px on every page; CPU renderer exact physical-pixel
  mapping; mixed 注音/ASCII caret geometry. **Manual 注音 IME and Windows DPI
  sessions remain NOT validated.**

### Retained IDs in the app path (ROADMAP 003, 2026-11-07)

- `acme-widgets`: `retained_binding` (`bind_retained`, `RetainedBinding`,
  `SyntheticIds`, `SYNTHETIC_ID_BASE`) and `WidgetNode::to_layout_with_binding`.
  Layout node IDs come from the `RetainedTree` and survive reorder/insert/remove;
  synthetic rows/cells use IDs from `1 << 48`. `to_layout_with_context` output is
  byte-identical to before (single shared layout body).
- `acme-accessibility`: `update_with_binding` / `build_tree_update_with_binding`
  give AccessKit nodes the same stable IDs and read bounds from the bound layout.
  `update` is unchanged.
- Gallery: the retained tree is no longer a shadow. Sidebar category buttons had
  duplicate empty keys, so every reconcile failed and the retained tree was never
  populated; they are now keyed `category:{i}`. Frames bind retained IDs for
  layout and accessibility and fall back to sequential IDs (logged once) on a
  reconcile error or partial binding.
- Evidence: 8 Gallery tests over every page (zero binding mismatches, identical
  computed rects to the sequential path, stable IDs across frames and category
  switches, accessibility bounds equal layout rects).

### SDK production hardening (batch-002, 2026-11-07)

- Merge the CPU software renderer with GPU fallback (PR #6) and focus-navigation
  hardening (PR #5).
- `acme-platform`: add `RenderBackendPreference` (`ACME_RENDER_BACKEND` =
  `auto` | `gpu` | `cpu`, trimmed and case-insensitive). Invalid values now log a
  warning and fall back to `auto`; previously a value such as ` cpu` was ignored.
- **Breaking (0.x):** `PlatformError` gains `NoWindows { reasons }` and
  `Renderer(String)`. `run()` now returns `Err` when no window can be created or
  the loop stops on an unrecoverable renderer failure, instead of `Ok(())`. A
  recorded renderer error takes precedence over an event-loop error. Normal
  close of the last window still returns `Ok(())`.
- `acme-render-cpu`: deterministic, text-free golden pixel regression tests
  (`tests/golden.rs`, six 64x64 PPM fixtures, tolerance 2 per channel; regenerate
  with `ACME_BLESS_GOLDEN=1`).
- Packaging: crate descriptions, repository, rust-version, keywords and
  categories; new standalone `examples/sdk-consumer` built in CI against the
  workspace lockfile; new `docs/guides/SDK_GUIDE.md`.
- `acme-ui`: remove all 21 test-only dead-code warnings by exercising each
  component's message wiring (14 new tests); inline format arguments flagged by
  Clippy in touched files.
- Not verified: native windows, injected GPU device loss, 注音 IME, DPI
  125/150/200%, screen readers. See `docs/team/sdk-hardening/REPORT.md`.

### Core invalidation and text editing

- Invalidate a parent's structure, layout, paint and semantics after child insertion,
  removal or reorder, preserving keyed node IDs.
- Propagate layout invalidation to ancestors after reconciliation changes a node's
  kind, focusability, disabled state or children. Unchanged frames remain clean.
- Add regression coverage and a headless `reconcile_dirty` example.
- Preserve text-input readonly state and history during undo/redo; record selected
  Ctrl+Backspace/Delete as undoable edits and clear obsolete redo branches.
- Wire Gallery Ctrl+Z, Ctrl+Y and Ctrl+Shift+Z; ignore key-release shortcuts.
- Windows GNU / Rust 1.94.1 workspace check/build/tests and formatting passed;
  Clippy has no changed-file warnings. Pinned Rust 1.88, cross-platform and
  Gallery visual gates remain pending. See
  [the validation report](reports/retained-tree-invalidation.md).

> **Note (2026-12-15):** the `v0.2.0` to `v0.2.3` headings below were never released. No git tag or package exists for them, and the workspace version stayed `0.2.0` throughout ([RELEASE.md](guides/RELEASE.md) section 2). Their text is kept as written; the next release is `v0.3.0` above.

## v0.2.3 — Interactive Gallery demos + manual validation checklists (2026-07-20)

### Interactive Data / Nav (Gallery state on app, rebuild each frame)
- Tree: expand/collapse + selection (click, chevron, ←/→); state in `tree_expanded` bits
- Table: header sort (reorders row data), row select + highlight
- VirtualList: independent wheel scroll when pointer over list viewport
- NavRail / TabBar: click selection via `on_click` messages
- Hit testing respects page scroll (`HitRegion.scrolled` + clip rect)

### Manual validation docs (honest)
- Added `docs/guides/MANUAL_VALIDATION.md` for GPU device-loss and 注音 IME
- Both checklists status: **NOT YET MANUALLY VALIDATED**
- STATUS links to checklist; no false “manual done” claims

### Verification
- Workspace fmt/clippy/test green

## v0.2.2 — Gallery demos, navigation widgets, device-lost detection (2026-07-20)

### Gallery Data demos
- Real Tree / Table / DataGrid / VirtualList pages with in-category tabs
- Custom paint paths for Tree visible nodes, Table/DataGrid header+rows, VirtualList labels

### Navigation widgets
- `NavRail`, `Sidebar`, `TabBar`, `Breadcrumb` with builders, `to_layout`, a11y roles, devtools kinds
- Gallery Navigation category demos all four widgets

### Device-lost detection (wgpu 29)
- `device_lost_flag: Arc<AtomicBool>` shared with callbacks
- `set_device_lost_callback` marks lost; `on_uncaptured_error` marks lost on Internal/OutOfMemory (Validation logged only)
- Handlers re-registered after successful `on_device_lost`
- Tests: flag→DeviceLost mapping; `#[ignore]` adapter/device smoke

### Misc
- Fixed flaky `frame_metrics_begin_end_frame_records_timing` (1ms sleep)

### Verification
- Workspace fmt/check/clippy `-D warnings` clean; ~341 unit tests pass (2 ignored)

## v0.2.1 — Recovery + IME caret hardening (2026-07-20)

### Surface / device recovery truth
- Extracted pure `resolve_surface_action` state machine (suspended / device_lost / acquire outcomes) — GPU-free unit tests cover all transitions
- Added `Renderer::gpu_epoch()`; increments after successful device recovery
- Added `Application::on_gpu_recovered(window)` hook; Gallery and Playground clear CPU `GlyphAtlas` to prevent blank text after GPU atlas rebuild
- Added `atlas_clear_forces_reupload_after_recovery` contract test in `acme-text`
- Replaced checkbox-only surface recovery claim with behavioral tests (real hardware device loss still manual)

### IME caret geometry wiring
- Added `Application::ime_cursor_area() -> Option<[f32; 4]>` (app-authoritative)
- Added `resolve_ime_cursor_area(app_rect, mouse)` — mouse is fallback only
- `TextInputState::ime_caret_area` now subtracts `scroll_offset`
- Gallery returns field-relative caret rect (origin + padding + caret)
- **Does not claim** Traditional Chinese 注音 manual validation

### Docs truthfulness
- Corrected `todos.md` IME and surface-recovery checkboxes
- Renamed misleading "Manually Validated" STATUS section to "Automated Only (manual still pending)"
- Removed stale final.md claims (Tree/Table unimplemented, empty `windows()` iterator)

### Verification
- 331 unit tests pass workspace-wide; fmt/check/clippy `-D warnings` clean

## v0.2.0 — Agent Improvement Pack v0.2 (2026-07-20)

### P0-03: Renderer Buffering & Batching
- **Persistent quad/glyph buffers**: Double-buffered with 1.5× auto-grow, frame ring alternates between buffers each frame, avoids per-frame re-allocation
- **Clip-based batching**: Quads grouped by clip rect → one scissored draw call per clip group; text runs grouped by `(AtlasFormat, scissor)`
- **`RenderStats` struct**: Tracks `quad_count`, `glyph_count`, `draw_calls`, `buffer_grows`, `bytes_uploaded`, `atlas_hit_rate`; `summary()` display method
- **Atlas upload dedup**: Per-frame `HashSet<region>` tracks already-uploaded atlas regions
- **Upgraded logging**: `eprintln!` → `tracing::warn!`

### P0-04: Unified Platform Event Model
- **9 additive `PlatformEvent` variants**: `ImePreeditDetailed`, `ImeCommitDetailed`, `ImeEnabled`, `ImeDisabled`, `PointerButtonDetailed`, `FocusChanged`, `CursorEntered`, `CursorLeft`, `FileDropped`
- **IME + WindowId**: `WindowId` field on ImePreeditDetailed/ImeCommitDetailed; `Application::set_ime_cursor_area()` trait method
- **Pointer tracking**: `PointerButtonDetailed` with `x`, `y`, `button`, `pointer` fields; shift/control/alt/meta modifier tracking on all pointer events
- **Right/middle mouse**: Right button → `button: 2`, middle → `button: 1`

### P0-01: Unified Node Identity
- **`LayoutNode.id`** changed from `u64` to `NodeId` (public `NodeId::new(u64)` constructor, `Hash`/`Eq`/`Ord`)
- **`LayoutSnapshot.rects/scroll`**: `HashMap<u64, _>` → `HashMap<NodeId, _>`; `get(&self, NodeId)` and `scroll_metrics(&self, NodeId)` accept the new type
- **`WidgetNode::to_layout()`**: Signature changed from `(&mut u64)` to `(NodeId)` — caller provides identity
- **`RuntimeNode<M>`**: Added with `id`, `widget`, `children` fields; `WidgetNode::compile(&mut u64)` for future retained-tree pipeline
- **Gallery/Playground magic numbers eliminated**: Both apps compute layout IDs structurally via `extract_gallery_ids()` / `extract_playground_ids()` — no more `snapshot.get(7)`

### P0-02: Intrinsic Text Layout
- **`measure_text()`**: Extracted text shaping into reusable `acme_layout::measure_text(text, fonts, font_size, scale) -> ShapedText`
- **`PositionedGlyph` / `ShapedText`**: Cache-friendly types containing `glyphs`, `width`, `height`, `text`, `font_size`
- **`render_text_input()` cache**: Stores `TextLayout` keyed by rendered text; auto-invalidates on text change
- **Label widget**: `font_size` and `cached: Option<ShapedText>` fields; `label_with_size()` builder

### P0-05: Accessibility Runtime Integration
- **`AccessibilityAdapter`**: Per-window bridge; `update(root, snapshot)` rebuilds tree, `tree_ref()` current tree, `route_action(&AccessibilityAction) -> Option<PlatformEvent>`
- **`AccessibilityAction`**: `Focus`, `Click`, `SetValue`, `ScrollIntoView`, `Activate` — each maps to a `PlatformEvent`
- **Focus management**: `focus_widget(target_id)` tracks focused node; `build_tree_update()` produces AccessKit `TreeUpdate`
- **Gallery integration**: Adapter initialized in `new()`, called in `frame()`
- **27 tests** in acme-accessibility (9 new adapter tests)

### P1-01: Theme V2
- **11 new public types**: `SurfaceTokens`, `TextTokens`, `BorderTokens`, `SemanticColor`/`SemanticTokens`, `Typeface`/`TypographyScale`, `SpacingScale`, `RadiusScale`, `ControlDimensions`/`ControlSizes`, `Density`, `Elevation`, `ThemeV2`
- **Theme integration**: `pub v2: ThemeV2` on existing `Theme` struct; `light_v2()`, `dark_v2()`, `high_contrast()` constructors
- **Validation**: Test checks all tokens are present

### P2-01: TextInput Hardening
- **Data safety**: `cursor`/`selection` fields made private; accessors `cursor()`, `selection()`, `has_selection()`; debug assertions in all mutations
- **Undo/redo**: `EditTransaction` stack (max 50), `undo()`, `redo()`, `clear_history()`
- **Mouse selection**: `move_cursor_to_offset()`, `set_selection_range()`, `select_word_at_offset()` (double-click word select via `UnicodeSegmentation`)
- **Extended keyboard**: Shift+arrows (extend selection), Ctrl+arrows (word boundary), Ctrl+Backspace/Delete (word delete), Shift+Home/End
- **Placeholder/readonly/invalid**: Placeholder text in muted color; `readonly` blocks all mutations; `invalid` shows danger border
- **IME caret area**: `ime_caret_area(fonts, style, scale) -> [f32; 4]`
- **Horizontal scrolling**: `scroll_offset: f32`, text rendered at `content_x - scroll_offset`
- **96 tests** (+36 new)

### P1-02: Widget Visual States + Module Refactor
- **Module restructure**: `acme-widgets/src/` split into `foundations/`, `inputs/`, `navigation/`, `overlay/`, `data/`, `prelude.rs`, `visual_state.rs`, `overlay_manager.rs`
- **`VisualState` enum**: 8 states — Default, Hover, Pressed, FocusVisible, Selected, Disabled, Loading, Invalid
- **Button**: `ButtonVariant` (Primary/Secondary/Ghost/Danger), `ButtonSize` (XS/S/M/L), loading/full_width/leading_icon/trailing_icon; pressed uses separate theme token
- **Card**: `CardVariant` (Plain/Outlined/Elevated/Interactive/Muted); separate struct
- **Input**: Builder with label/description/placeholder/clearable/readonly/password/invalid/validation
- **OverlayManager**: Layer-based stacking (Main/Floating/Modal/Tooltip/Drag/Debug), push/raise/dismiss/top_of
- **14 new theme tokens**: button_*_bg, button_hover/pressed, card_*, input_*, disabled_bg
- **118 widget tests**

### P1-03: Gallery Templates
- **8-category sidebar**: Foundations, Inputs, Navigation, Overlay, Data, Patterns, Accessibility, Stress Tests
- **Component page template**: Anatomy, Variants, Sizes, States, Density, Light/Dark, Keyboard, Accessibility, Traditional Chinese
- **4 reference templates**: Settings (sidebar+content), Dashboard (KPI+insight), IDE Layout (rail+sidebar+editor), SpeakType (recording UI)
- **Theme/density toggle**: Light/Dark toggle, Compact/Comfortable, focus ring visibility
- **Screenshot mode**: `ScreenshotConfig` with configurable width/height/theme/density
- **No magic numbers**: All layout IDs from `extract_gallery_ids()` structural walk

### P2-02: Data Widgets Productionization
- **VirtualList**: `visible_range()` viewport query, `VariableHeightCache`, scroll anchoring via `save_anchor()`/`restore_anchor()`
- **Tree**: Expand/collapse keyed by `WidgetKey`, Arrow/Home/End navigation, typeahead, `visible_nodes()` viewport
- **Table**: Column resize (clamped to min/max), sort toggle with direction, row/cell selection modes, viewport row virtualization, sticky header, `TableState::Normal/Empty/Loading/Error`
- **DataGrid**: Frozen rows/cols, cell merge (colspan/rowspan), bidirectional viewport virtualization, row numbers
- **10 new theme tokens**: `table_header_bg`, `table_row_*_bg`, `table_sticky_header_shadow`, `tree_indent_guide`, `tree_expand_chevron`, `datagrid_gridline`, `datagrid_frozen_shadow`

## v0.1.0 — Milestone 4 (2026-07-19)
- Tree, Table, DataGrid widgets (struct + tests)
- PlatformKey extended: ArrowLeft/Right, Backspace, Delete, Home, End
- TextInput keyboard shortcuts: arrow navigation, shortcuts (Ctrl+A/C/V/X)
- IME Gallery demo
- Multi-window test
- Surface/device recreation
- Devtools + Accessibility: match arms for Tree/Table/DataGrid
- 211 unit tests total

## v0.1.0-rc3 — Milestone 3 (2026-07-18)
- Clipboard (arboard), Tooltip, Animation (tween engine), Multi-window (WindowId)
- TextInput (cursor, selection, clipboard, IME), VirtualList, Popover, Menu, Dialog
- 174 unit tests total

## v0.1.0-rc2 — Milestone 2 (2026-07-17)
- acme-devtools (FrameMetrics, WidgetTreeDump, LayoutInspector)
- acme-accessibility (AccessKit TreeUpdate, focus, 17 tests)
- benchmark app, playground app
- 68 unit tests total

## v0.1.0-rc1 — Milestone 1 (2026-07-15)
- Windows winit application lifecycle + wgpu Gallery window
- Typed DPI geometry, keyed retained tree, reconciliation, hit testing
- Taffy Row/Column/Stack/Scroll layout
- Semantic Light/Dark themes, Label/Button/Card/Separator/ScrollView
- cosmic-text shaping, CJK/emoji, glyph atlas, GPU text rendering
- Batched rectangles, rounded corners, borders, DPI-aware clips
- 35 unit tests, Gallery smoke screenshot
