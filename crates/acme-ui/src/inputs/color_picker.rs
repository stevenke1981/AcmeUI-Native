//! ColorPicker component — color selection with preset swatches and preview.
//!
//! When open, renders a Column with a preview Card and a grid of color swatch
//! Cards. When closed, collapses to a single Card showing the selected color name.

use acmeui_core::WidgetKey;
use acmeui_widgets::*;

/// A single color swatch preset.
#[derive(Clone, Debug)]
pub struct ColorSwatch {
    pub name: String,
    pub hex: String,
}

/// Builder for a ColorPicker component.
pub struct ColorPickerBuilder<M> {
    pub id: WidgetKey,
    pub selected: Option<String>,
    pub swatches: Vec<ColorSwatch>,
    pub open: bool,
    pub on_change: Option<M>,
    /// The message a swatch sends when clicked, from its hex (ROADMAP 234).
    /// Unset, the swatches are not clickable.
    pub on_select: Option<fn(&str) -> M>,
}

/// Create a new ColorPicker builder with default swatches.
pub fn color_picker<M: Clone + 'static>(id: impl Into<WidgetKey>) -> ColorPickerBuilder<M> {
    ColorPickerBuilder {
        id: id.into(),
        selected: None,
        swatches: default_swatches(),
        open: false,
        on_change: None,
        on_select: None,
    }
}

/// Create a color swatch preset.
pub fn color_swatch(name: impl Into<String>, hex: impl Into<String>) -> ColorSwatch {
    ColorSwatch {
        name: name.into(),
        hex: hex.into(),
    }
}

/// Default swatches covering the color spectrum.
fn default_swatches() -> Vec<ColorSwatch> {
    vec![
        color_swatch("Red", "#EF4444"),
        color_swatch("Orange", "#F97316"),
        color_swatch("Amber", "#F59E0B"),
        color_swatch("Yellow", "#EAB308"),
        color_swatch("Lime", "#84CC16"),
        color_swatch("Green", "#22C55E"),
        color_swatch("Emerald", "#10B981"),
        color_swatch("Teal", "#14B8A6"),
        color_swatch("Cyan", "#06B6D4"),
        color_swatch("Sky", "#0EA5E9"),
        color_swatch("Blue", "#3B82F6"),
        color_swatch("Indigo", "#6366F1"),
        color_swatch("Purple", "#A855F7"),
        color_swatch("Fuchsia", "#D946EF"),
        color_swatch("Pink", "#EC4899"),
        color_swatch("Gray", "#6B7280"),
    ]
}

impl<M: Clone + 'static> ColorPickerBuilder<M> {
    /// Add or replace all swatches.
    pub fn swatch(mut self, s: ColorSwatch) -> Self {
        self.swatches.push(s);
        self
    }

    /// Set the currently selected hex color.
    pub fn selected(mut self, value: Option<String>) -> Self {
        self.selected = value;
        self
    }

    /// Set whether the picker popup is open.
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }

    /// Set the message dispatched when the selection changes.
    pub fn on_change(mut self, msg: M) -> Self {
        self.on_change = Some(msg);
        self
    }

    /// Send `select(hex)` when a swatch is clicked, with that swatch's hex
    /// (ROADMAP 234). Each swatch card is then wrapped in a clickable column
    /// keyed `{id}-s{index}-select`, named by the swatch's name.
    pub fn on_select(mut self, select: fn(&str) -> M) -> Self {
        self.on_select = Some(select);
        self
    }
}

/// Parses `#RGB` or `#RRGGBB` (ROADMAP 220).
fn parse_hex(hex: &str) -> Option<acmeui_theme::ThemeColor> {
    let digits = hex.strip_prefix('#')?;
    if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |s: &str| u8::from_str_radix(s, 16).ok();
    let (r, g, b) = match digits.len() {
        3 => {
            let d: Vec<u8> = digits
                .chars()
                .map(|c| channel(&c.to_string()).map(|v| v * 17))
                .collect::<Option<_>>()?;
            (d[0], d[1], d[2])
        }
        6 => (
            channel(&digits[0..2])?,
            channel(&digits[2..4])?,
            channel(&digits[4..6])?,
        ),
        _ => return None,
    };
    Some(acmeui_theme::ThemeColor::rgb(r, g, b))
}

/// The chip's side in pixels (ROADMAP 220).
const CHIP_SIZE: f32 = 16.0;

/// A small rounded square filled with `hex`; an empty outlined square when
/// there is no colour or `hex` does not parse (ROADMAP 220).
fn chip<M: Clone + 'static>(hex: Option<&str>) -> WidgetNode<M> {
    use acmeui_widgets::style::Styled;
    let square = card::<M>()
        .padding(0.0)
        .border_radius(4.0)
        .w(acmeui_layout::Length::Px(CHIP_SIZE))
        .h(acmeui_layout::Length::Px(CHIP_SIZE));
    match hex.and_then(parse_hex) {
        Some(color) => square
            .variant(CardVariant::Plain)
            .background_color(color)
            .build(),
        None => square.variant(CardVariant::Outlined).build(),
    }
}

/// A chip beside a name (ROADMAP 220).
fn chip_row<M: Clone + 'static>(hex: Option<&str>, name: WidgetNode<M>) -> WidgetNode<M> {
    use acmeui_widgets::style::Styled;
    row::<M>()
        .gap(6.0)
        .items_center()
        .child(chip(hex))
        .child(name)
        .build()
}

impl<M: Clone + 'static> From<ColorPickerBuilder<M>> for WidgetNode<M> {
    fn from(b: ColorPickerBuilder<M>) -> Self {
        // ROADMAP 220: the picker shows the colour, named after its swatch
        // when one matches; with none it reads "No color" in the muted
        // token. It showed the raw hex, or "None", and painted no colour.
        let selected = b.selected.as_deref();
        let display = || -> WidgetNode<M> {
            match selected {
                Some(hex) => label::<M>(
                    b.swatches
                        .iter()
                        .find(|sw| sw.hex.eq_ignore_ascii_case(hex))
                        .map_or(hex, |sw| sw.name.as_str()),
                ),
                None => acmeui_widgets::style::Styled::text_color(
                    label_builder::<M>("No color"),
                    acmeui_widgets::style::ColorToken::MutedForeground,
                )
                .build(),
            }
        };

        // Closed: single Card showing the selected color.
        if !b.open {
            return card::<M>()
                .key(b.id)
                .variant(CardVariant::Outlined)
                .padding(8.0)
                .child(chip_row(selected, display()))
                .build();
        }

        // Open: preview + grid of swatches
        let preview = card::<M>()
            .variant(CardVariant::Muted)
            .padding(8.0)
            .child(chip_row(selected, display()));

        // Build rows of 8 swatches each
        let mut grid_rows: Vec<WidgetNode<M>> = Vec::new();
        let mut current_row = row::<M>().gap(4.0);
        let mut cells = 0usize;

        for (i, sw) in b.swatches.iter().enumerate() {
            let is_selected = selected.is_some_and(|s| s.eq_ignore_ascii_case(&sw.hex));
            let swatch_card = card::<M>()
                .key(format!("{}-s{}", b.id.as_str(), i).as_str())
                .padding(4.0)
                .variant(if is_selected {
                    CardVariant::Interactive
                } else {
                    CardVariant::Outlined
                })
                .child(chip_row(Some(&sw.hex), label::<M>(sw.name.clone())))
                .build();
            let swatch_card = match b.on_select {
                Some(select) => column::<M>()
                    .key(format!("{}-s{}-select", b.id.as_str(), i).as_str())
                    .on_click(select(&sw.hex))
                    .child(swatch_card)
                    .build(),
                None => swatch_card,
            };

            current_row = current_row.child(swatch_card);
            cells += 1;

            if cells == 8 {
                grid_rows.push(current_row.build());
                current_row = row::<M>().gap(4.0);
                cells = 0;
            }
        }
        if cells > 0 {
            grid_rows.push(current_row.build());
        }

        let mut grid = column::<M>().gap(2.0);
        for r in grid_rows {
            grid = grid.child(r);
        }

        column::<M>()
            .key(b.id)
            .gap(4.0)
            .child(preview)
            .child(grid)
            .build()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn color_picker_builder_defaults() {
        let cp = color_picker::<TestMsg>("cp");
        assert!(cp.selected.is_none());
        assert!(!cp.open);
        assert_eq!(cp.swatches.len(), 16);
    }

    #[test]
    fn color_picker_closed_renders_card() {
        let node: WidgetNode<TestMsg> = color_picker("cp").open(false).into();
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card variant when closed");
        };
        assert_eq!(c.variant, CardVariant::Outlined);
    }

    #[test]
    fn color_picker_open_renders_column_with_preview_and_grid() {
        let node: WidgetNode<TestMsg> = color_picker("cp").open(true).into();
        let WidgetNode::Column(col) = &node else {
            panic!("expected Column variant when open");
        };
        // preview + grid
        assert!(col.children.len() >= 2);
    }

    #[test]
    fn color_picker_selected_shows_in_preview() {
        let node: WidgetNode<TestMsg> = color_picker("cp")
            .open(true)
            .selected(Some("#EF4444".into()))
            .into();
        let WidgetNode::Column(col) = &node else {
            panic!("expected Column");
        };
        // ROADMAP 220: the preview is a red chip named after its swatch.
        let WidgetNode::Card(c) = &col.children[0] else {
            panic!("expected preview Card");
        };
        let (fill, name) = chip_and_name(&c.children[0]);
        assert_eq!(fill, Some(acmeui_theme::ThemeColor::rgb(0xEF, 0x44, 0x44)));
        assert_eq!(name.text, "Red");
    }

    /// The chip's fill and the name beside it, from a chip row.
    fn chip_and_name(node: &WidgetNode<TestMsg>) -> (Option<acmeui_theme::ThemeColor>, &Label) {
        let WidgetNode::Row(r) = node else {
            panic!("expected a chip row, got {node:?}");
        };
        let [WidgetNode::Card(chip), WidgetNode::Label(name)] = r.children.as_slice() else {
            panic!("expected chip and name");
        };
        assert_eq!(
            (chip.style.width, chip.style.height),
            (
                Some(acmeui_layout::Length::Px(16.0)),
                Some(acmeui_layout::Length::Px(16.0))
            )
        );
        let fill = chip.background_color;
        assert_eq!(
            chip.variant,
            if fill.is_some() {
                CardVariant::Plain
            } else {
                CardVariant::Outlined
            }
        );
        (fill, name)
    }

    /// ROADMAP 220: closed, the picker shows the chosen colour's chip and
    /// swatch name; an unknown hex is shown as itself; with none, an empty
    /// chip and "No color" in the muted token.
    #[test]
    fn the_closed_picker_shows_the_colour_and_its_name() {
        let closed = |selected: Option<&str>| -> WidgetNode<TestMsg> {
            color_picker("cp")
                .swatch(color_swatch("Ocean", "#2563EB"))
                .selected(selected.map(str::to_string))
                .into()
        };
        for (selected, fill, text) in [
            (Some("#2563eb"), Some((0x25, 0x63, 0xEB)), "Ocean"),
            (Some("#ABC"), Some((0xAA, 0xBB, 0xCC)), "#ABC"),
            (Some("teal"), None, "teal"),
        ] {
            let node = closed(selected);
            let WidgetNode::Card(c) = &node else {
                panic!("expected Card");
            };
            let (chip_fill, name) = chip_and_name(&c.children[0]);
            assert_eq!(
                chip_fill,
                fill.map(|(r, g, b)| acmeui_theme::ThemeColor::rgb(r, g, b))
            );
            assert_eq!(name.text, text);
        }
        let node = closed(None);
        let WidgetNode::Card(c) = &node else {
            panic!("expected Card");
        };
        let (fill, name) = chip_and_name(&c.children[0]);
        assert_eq!(fill, None);
        assert_eq!(name.text, "No color");
        assert_eq!(
            name.style.text_color,
            Some(acmeui_widgets::style::ColorToken::MutedForeground)
        );
    }

    /// ROADMAP 220: every swatch is its colour's chip beside its name, and
    /// the chosen one (matched without case) is the Interactive card.
    #[test]
    fn swatches_show_their_colour() {
        let node: WidgetNode<TestMsg> = color_picker("cp")
            .open(true)
            .selected(Some("#3b82f6".into()))
            .into();
        let WidgetNode::Column(col) = &node else {
            panic!("expected Column");
        };
        let swatches: Vec<_> = col.children[1]
            .children()
            .iter()
            .flat_map(|r| r.children())
            .collect();
        assert_eq!(swatches.len(), 16);
        for (node, sw) in swatches.iter().zip(default_swatches()) {
            let WidgetNode::Card(card) = node else {
                panic!("expected swatch card");
            };
            let (fill, name) = chip_and_name(&card.children[0]);
            assert_eq!(fill, parse_hex(&sw.hex));
            assert!(fill.is_some(), "{}", sw.hex);
            assert_eq!(name.text, sw.name);
            let chosen = sw.name == "Blue";
            assert_eq!(
                card.variant == CardVariant::Interactive,
                chosen,
                "{}",
                sw.name
            );
        }
    }

    /// ROADMAP 234: with `on_select`, each swatch is a clickable column
    /// around its card that sends the swatch's hex; without it, the grid
    /// holds the cards themselves.
    #[test]
    fn each_swatch_sends_its_hex() {
        #[derive(Clone, Debug, PartialEq)]
        enum Pick {
            Hex(String),
        }
        fn pick(hex: &str) -> Pick {
            Pick::Hex(hex.to_owned())
        }
        let mut b = color_picker::<Pick>("cp").open(true).on_select(pick);
        b.swatches = vec![
            color_swatch("Ocean", "#2563EB"),
            color_swatch("Leaf", "#16A34A"),
        ];
        let node: WidgetNode<Pick> = b.into();
        let grid = &node.children()[1];
        let row = &grid.children()[0];
        for (i, (cell, hex)) in row
            .children()
            .iter()
            .zip(["#2563EB", "#16A34A"])
            .enumerate()
        {
            let WidgetNode::Column(column) = cell else {
                panic!("{i}: expected a clickable column, got {cell:?}");
            };
            assert_eq!(
                column.key.as_ref().map(|k| k.as_str().to_owned()),
                Some(format!("cp-s{i}-select"))
            );
            assert_eq!(column.activation_message(), Some(&Pick::Hex(hex.into())));
            let [WidgetNode::Card(card)] = column.children.as_slice() else {
                panic!("{i}: expected the swatch card");
            };
            assert_eq!(
                card.key.as_ref().map(|k| k.as_str().to_owned()),
                Some(format!("cp-s{i}"))
            );
        }

        let mut b = color_picker::<Pick>("cp").open(true);
        b.swatches = vec![color_swatch("Ocean", "#2563EB")];
        let node: WidgetNode<Pick> = b.into();
        assert!(matches!(
            node.children()[1].children()[0].children()[0],
            WidgetNode::Card(_)
        ));
        assert!(color_picker::<Pick>("cp").on_select.is_none());
    }

    #[test]
    fn hex_parsing_accepts_three_and_six_digits() {
        assert_eq!(
            parse_hex("#fff"),
            Some(acmeui_theme::ThemeColor::rgb(255, 255, 255))
        );
        assert_eq!(
            parse_hex("#0A1b2C"),
            Some(acmeui_theme::ThemeColor::rgb(10, 27, 44))
        );
        for bad in [
            "", "#", "fff", "#ffff", "#ggg", "#12345", "#1234567", "#éé", "#1é234",
        ] {
            assert_eq!(parse_hex(bad), None, "{bad}");
        }
    }

    #[test]
    fn color_picker_swatch_grid_has_rows() {
        let node: WidgetNode<TestMsg> = color_picker("cp").open(true).into();
        let WidgetNode::Column(col) = &node else {
            panic!("expected Column");
        };
        let WidgetNode::Column(grid) = &col.children[1] else {
            panic!("expected grid Column");
        };
        // 16 swatches / 8 per row = 2 rows
        assert_eq!(grid.children.len(), 2);
    }
}
