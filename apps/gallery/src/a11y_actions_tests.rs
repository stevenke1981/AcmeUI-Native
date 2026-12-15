use super::*;
use accesskit::{Action, ActionRequest};

fn frame(g: &mut Gallery) {
    g.frame(FrameContext {
        window: WindowId(0),
        logical_width: 1100.0,
        logical_height: 760.0,
        scale_factor: 1.0,
    });
}

fn request(action: Action, node: NodeId) -> ActionRequest {
    ActionRequest {
        action,
        target: acmeui_accessibility::to_access_id(node),
        data: None,
    }
}

fn region(g: &Gallery, message: GalleryMessage) -> HitRegion {
    *g.button_info
        .iter()
        .find(|region| region.message == message)
        .expect("the control is on screen")
}

#[test]
fn an_accessibility_click_activates_the_target_like_the_keyboard() {
    let mut g = Gallery::new();
    frame(&mut g);
    let theme = region(&g, GalleryMessage::ToggleTheme);
    let dark = g.dark;
    assert!(g.accessibility_action(WindowId(0), request(Action::Click, theme.node)));
    assert_eq!(g.dark, !dark, "Click toggles the theme");
    assert_eq!(g.focused_target.map(|f| f.node), Some(theme.node));

    frame(&mut g);
    let density = region(&g, GalleryMessage::ToggleDensity);
    let before = g.density;
    assert!(g.accessibility_action(WindowId(0), request(Action::Click, density.node)));
    assert_ne!(g.density, before, "Click toggles the density");
    assert_eq!(g.dark, !dark, "only the target is activated");
}

#[test]
fn focus_moves_keyboard_focus_and_the_exported_tree_follows() {
    let mut g = Gallery::new();
    frame(&mut g);
    let density = region(&g, GalleryMessage::ToggleDensity);
    let dark = g.dark;
    assert!(g.accessibility_action(WindowId(0), request(Action::Focus, density.node)));
    assert_eq!(g.focused_target.map(|f| f.node), Some(density.node));
    assert_eq!(g.dark, dark, "Focus does not activate");
    frame(&mut g);
    let tree = g
        .accessibility_tree(WindowId(0))
        .expect("tree after a frame");
    assert_eq!(tree.focus, acmeui_accessibility::to_access_id(density.node));
    assert!(tree.nodes.len() > 10);
}

#[test]
fn requests_for_unknown_nodes_or_unsupported_actions_change_nothing() {
    let mut g = Gallery::new();
    frame(&mut g);
    let focused = g.focused_target;
    let dark = g.dark;
    let missing = NodeId::new(9_999_999);
    assert!(!g.accessibility_action(WindowId(0), request(Action::Click, missing)));
    assert!(!g.accessibility_action(WindowId(0), request(Action::Blur, missing)));
    let theme = region(&g, GalleryMessage::ToggleTheme);
    assert!(!g.accessibility_action(WindowId(0), request(Action::Expand, theme.node)));
    assert_eq!((g.focused_target, g.dark), (focused, dark));
    assert!(g.accessibility_enabled());
}
