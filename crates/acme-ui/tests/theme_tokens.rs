//! ROADMAP 106: text that used colours read from `Theme::light()` now carries
//! theme tokens, resolved against the active theme when painted.
#![cfg(all(feature = "foundations", feature = "mobile"))]

use acmeui_ui::WidgetNode;
use acmeui_ui::foundations::diff_viewer::{DiffLineKind, diff_line, diff_viewer};
use acmeui_ui::foundations::drag_region::drag_region;
use acmeui_ui::foundations::link::link;
use acmeui_ui::mobile::pull_to_refresh::pull_to_refresh;
use acmeui_ui::mobile::search_bar::search_bar;
use acmeui_ui::style::ColorToken;

type Msg = ();

/// (text, fixed colour set, token) of every label in `node`.
fn labels(node: &WidgetNode<Msg>, out: &mut Vec<(String, bool, Option<ColorToken>)>) {
    if let WidgetNode::Label(label) = node {
        out.push((
            label.text.clone(),
            label.color.is_some(),
            label.style.text_color,
        ));
    }
    for child in node.children() {
        labels(child, out);
    }
}

fn all(node: impl Into<WidgetNode<Msg>>) -> Vec<(String, bool, Option<ColorToken>)> {
    let mut out = Vec::new();
    labels(&node.into(), &mut out);
    out
}

fn token_of(node: impl Into<WidgetNode<Msg>>, text: &str) -> Option<ColorToken> {
    let found = all(node);
    let (_, fixed, token) = found
        .iter()
        .find(|(t, _, _)| t == text)
        .unwrap_or_else(|| panic!("{text:?} in {found:?}"));
    assert!(!fixed, "{text:?} has a fixed colour");
    *token
}

/// The first canvas in `node` is decorative and paints only `token`, in the
/// light and the dark theme.
fn assert_first_icon_paints(node: &WidgetNode<Msg>, token: ColorToken) {
    fn first_canvas(node: &WidgetNode<Msg>) -> Option<&acmeui_ui::Canvas<Msg>> {
        match node {
            WidgetNode::Canvas(c) => Some(c),
            _ => node.children().iter().find_map(first_canvas),
        }
    }
    let icon = first_canvas(node).expect("an icon canvas");
    assert!(icon.decorative);
    for theme in [acmeui_theme::Theme::light(), acmeui_theme::Theme::dark()] {
        let mut painter = acmeui_core::Painter::new();
        icon.paint_into(
            &mut painter,
            acmeui_core::Rect::new(0.0, 0.0, 16.0, 16.0),
            &theme,
        );
        let ink = acmeui_ui::painter_bridge::theme_color(token.resolve(&theme));
        let drawn = painter.finish();
        assert!(!drawn.commands().is_empty());
        assert!(drawn.commands().iter().all(|c| match c {
            acmeui_core::DrawCommand::Mesh { color, .. } => *color == ink,
            acmeui_core::DrawCommand::Quad(q) => q.color == ink || q.border_color == ink,
            _ => true,
        }));
    }
}

#[test]
fn links_use_the_primary_and_disabled_tokens() {
    assert_eq!(
        token_of(link::<Msg>("a", "Docs").build(), "Docs"),
        Some(ColorToken::Primary)
    );
    assert_eq!(
        token_of(link::<Msg>("a", "Docs").disabled(true).build(), "Docs"),
        Some(ColorToken::DisabledForeground)
    );
}

#[test]
fn diff_lines_use_status_and_muted_tokens() {
    let mut numbered = diff_line("kept", DiffLineKind::Unchanged);
    numbered.line_number = Some(7);
    let view = || {
        diff_viewer::<Msg>("diff")
            .show_line_numbers(true)
            .line(diff_line("new", DiffLineKind::Added))
            .line(diff_line("old", DiffLineKind::Removed))
            .line(numbered.clone())
    };
    assert_eq!(token_of(view(), "+"), Some(ColorToken::Success));
    assert_eq!(token_of(view(), "-"), Some(ColorToken::Danger));
    assert_eq!(token_of(view(), "7"), Some(ColorToken::MutedForeground));
    assert!(all(view()).iter().all(|(_, fixed, _)| !fixed));
}

#[test]
fn the_search_bar_and_drag_grip_use_muted_and_foreground_tokens() {
    // ROADMAP 149: the search icon is a decorative canvas painting the
    // muted token in the active theme, not a "🔍" label.
    assert_first_icon_paints(&search_bar::<Msg>("q").into(), ColorToken::MutedForeground);
    assert!(
        all(search_bar::<Msg>("q"))
            .iter()
            .all(|(t, _, _)| t != "🔍")
    );
    assert_eq!(
        token_of(search_bar::<Msg>("q"), "Search…"),
        Some(ColorToken::MutedForeground)
    );
    assert_eq!(
        token_of(search_bar::<Msg>("q").value("maps"), "maps"),
        Some(ColorToken::Foreground)
    );
    // ROADMAP 153: the drag grip is the MoreHorizontal icon in the muted
    // token, not a "⋯" label.
    assert_first_icon_paints(
        &drag_region::<Msg>("grip").into(),
        ColorToken::MutedForeground,
    );
    assert!(
        all(drag_region::<Msg>("grip"))
            .iter()
            .all(|(t, _, _)| t != "⋯")
    );
    // ROADMAP 154: the pull indicator is a muted icon, idle and refreshing.
    for refreshing in [false, true] {
        let node: WidgetNode<Msg> = pull_to_refresh::<Msg>("ptr").refreshing(refreshing).into();
        assert_first_icon_paints(&node, ColorToken::MutedForeground);
    }
}

#[test]
fn the_tokens_follow_the_theme() {
    // The point of a token: dark resolves differently from light.
    let (light, dark) = (acmeui_theme::Theme::light(), acmeui_theme::Theme::dark());
    for token in [
        ColorToken::MutedForeground,
        ColorToken::Primary,
        ColorToken::Foreground,
    ] {
        assert_ne!(token.resolve(&light), token.resolve(&dark), "{token:?}");
    }
}
