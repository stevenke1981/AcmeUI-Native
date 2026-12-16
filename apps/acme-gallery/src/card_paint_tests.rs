//! ROADMAP 193: the Gallery content painter paints Muted and Plain cards and
//! open inline dialogs as the SDK painter does, read back from the painted
//! Scene in light and dark.
use super::*;
use acmeui_core::DrawCommand;

fn context(theme: &Theme) -> WidgetLayoutContext {
    WidgetLayoutContext {
        body_font_size: theme.typography.body,
        body_line_height: theme.typography.body * theme.typography.line_height,
        label_font_size: theme.typography.label,
        control_height: 36.0,
        scale_factor: 1.0,
    }
}

/// The quads painted for `widget` laid out on its own.
fn quads(g: &mut Gallery, widget: &WidgetNode<GalleryMessage>) -> Vec<acmeui_core::QuadPrimitive> {
    let theme = g.current_theme();
    let layout = widget.to_layout_with_context(NodeId::new(1), &context(&theme));
    let snapshot = g
        .layout
        .compute_with_text(&layout, (600.0, 800.0), &mut g.fonts, 1.0)
        .unwrap();
    let mut painter = Painter::new();
    let mut index = 0;
    render_content_painter(
        &mut painter,
        widget,
        &layout,
        &snapshot,
        &theme,
        1.0,
        0.0,
        [0.0, 0.0, 600.0, 800.0],
        &mut index,
        None,
        None,
        &mut g.fonts,
        &mut g.atlas,
    );
    painter
        .finish()
        .commands()
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Quad(q) => Some(*q),
            _ => None,
        })
        .collect()
}

#[test]
fn muted_and_plain_cards_and_inline_dialogs_paint_as_the_sdk_does() {
    let mut g = Gallery::new();
    for dark in [false, true] {
        g.dark = dark;
        let theme = g.current_theme();
        let c = theme.colors;

        let muted: WidgetNode<GalleryMessage> = card()
            .variant(CardVariant::Muted)
            .child(label("Muted"))
            .build();
        let [q] = &quads(&mut g, &muted)[..] else {
            panic!("dark={dark}: one Muted card quad");
        };
        assert_eq!(q.color, theme_color(c.muted), "dark={dark} Muted fill");
        assert_eq!(q.border_width, 0.0, "dark={dark} Muted border");

        let plain: WidgetNode<GalleryMessage> = card()
            .variant(CardVariant::Plain)
            .child(label("Plain"))
            .build();
        let [q] = &quads(&mut g, &plain)[..] else {
            panic!("dark={dark}: one Plain card quad");
        };
        assert_eq!(q.border_width, 0.0, "dark={dark} Plain border");

        // ROADMAP 227: a modal dialog paints its panel as well; only the
        // overlay pass of a dismissible modal painted it before.
        for modal in [false, true] {
            let mut inline = acmeui_widgets::dialog::<GalleryMessage>("d", label("Body"));
            inline.open = true;
            inline.modal = modal;
            inline.width = Length::px(200.0);
            inline.height = Length::px(100.0);
            let inline = WidgetNode::Dialog(inline);
            let [q] = &quads(&mut g, &inline)[..] else {
                panic!("dark={dark} modal={modal}: one dialog panel");
            };
            assert_eq!(q.color, theme_color(c.surface_overlay), "dark={dark} panel");
            assert_eq!(
                (q.border_width, q.border_color),
                (1.0, theme_color(c.border)),
                "dark={dark} panel border"
            );
            assert_eq!(
                (q.rect.size.width.get(), q.rect.size.height.get()),
                (200.0, 100.0),
                "dark={dark} panel size"
            );
        }

        // A closed dialog paints nothing, even at a fixed size.
        let mut closed = acmeui_widgets::dialog::<GalleryMessage>("d", label("Body"));
        closed.open = false;
        closed.width = Length::px(200.0);
        closed.height = Length::px(100.0);
        assert!(
            quads(&mut g, &WidgetNode::Dialog(closed)).is_empty(),
            "dark={dark}: closed"
        );
    }
}

/// ROADMAP 232: a spacing token is its name beside a Primary bar of its
/// real width, starting where every token's bar starts.
#[test]
fn a_spacing_token_is_a_bar_of_its_width() {
    let mut g = Gallery::new();
    let theme = g.current_theme();
    let mut starts = Vec::new();
    for px in [2, 16, 40] {
        let token = g.spacing_demo("px   ", px);
        let WidgetNode::Row(row) = &token else {
            panic!("expected a Row");
        };
        assert_eq!(row.style.align_items, Some(acmeui_ui::AlignItems::Center));
        let [WidgetNode::Label(name), WidgetNode::Card(_)] = row.children.as_slice() else {
            panic!("expected a name and a bar: {:?}", row.children);
        };
        assert_eq!(name.text, format!("px {px}px"));
        let [bar] = &quads(&mut g, &token)[..] else {
            panic!("{px}: one bar quad");
        };
        assert_eq!(bar.color, theme_color(theme.colors.primary));
        assert_eq!(
            (bar.rect.size.width.get(), bar.rect.size.height.get()),
            (px as f32, 8.0)
        );
        starts.push(bar.rect.origin.x.get());
    }
    assert!(
        starts.iter().all(|&x| x == starts[0] && x >= 96.0),
        "{starts:?}"
    );
}

/// ROADMAP 231: a swatch is a 12 px chip filled with its token beside a
/// label holding only its name, so layout measures what is painted and the
/// accessible name is the name.
#[test]
fn a_swatch_is_a_token_chip_beside_its_name() {
    use acmeui_widgets::style::ColorToken;
    let mut g = Gallery::new();
    for dark in [false, true] {
        g.dark = dark;
        let theme = g.current_theme();
        let swatch = g.swatch(ColorToken::MutedForeground, "Muted Fg");
        let WidgetNode::Row(row) = &swatch else {
            panic!("expected a Row");
        };
        assert_eq!(row.style.align_items, Some(acmeui_ui::AlignItems::Center));
        let [WidgetNode::Card(_), WidgetNode::Label(name)] = row.children.as_slice() else {
            panic!("expected a chip and a name: {:?}", row.children);
        };
        assert_eq!(name.text, "Muted Fg");
        let [chip] = &quads(&mut g, &swatch)[..] else {
            panic!("dark={dark}: one chip quad");
        };
        assert_eq!(
            chip.color,
            theme_color(theme.colors.muted_foreground),
            "dark={dark}"
        );
        assert_eq!(
            (chip.rect.size.width.get(), chip.rect.size.height.get()),
            (12.0, 12.0),
            "dark={dark}"
        );
    }
}
