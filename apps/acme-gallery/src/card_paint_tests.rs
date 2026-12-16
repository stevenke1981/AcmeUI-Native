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
