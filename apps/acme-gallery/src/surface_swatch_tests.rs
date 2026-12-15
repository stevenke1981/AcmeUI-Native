//! ROADMAP 200: the surface swatches are filled with the token they name,
//! not stood in for by card variants.
use super::*;
use acmeui_widgets::style::ColorToken;

#[test]
fn surface_swatches_fill_with_their_tokens() {
    let g = Gallery::new();
    for (name, token) in [
        ("Background", ColorToken::Background),
        ("Surface", ColorToken::Surface),
        ("Overlay", ColorToken::SurfaceOverlay),
    ] {
        let WidgetNode::Card(c) = g.color_card(name, token) else {
            panic!("{name}: expected a card");
        };
        assert_eq!(c.variant, CardVariant::Outlined, "{name}");
        assert_eq!(c.style.background, Some(token), "{name}");
        assert!(
            matches!(&c.children[..], [WidgetNode::Label(l)] if l.text == name),
            "{name}"
        );
    }
}
