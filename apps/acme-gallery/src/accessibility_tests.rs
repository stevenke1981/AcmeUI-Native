use super::*;
use accesskit::{Action, ActionRequest, Role};

fn frame(g: &mut Gallery) {
    g.frame(FrameContext {
        window: WindowId(1),
        logical_width: 1100.0,
        logical_height: 760.0,
        scale_factor: 1.0,
    });
}

fn request(action: Action, node: NodeId) -> ActionRequest {
    ActionRequest {
        action,
        target: acme_accessibility::to_access_id(node),
        data: None,
    }
}

fn node_of(g: &Gallery, message: GalleryMessage) -> NodeId {
    let index = g
        .button_info
        .iter()
        .position(|region| region.message == message)
        .expect("the control is on screen");
    g.hit_nodes[index]
}

/// A Gallery whose assistive-technology tree has been asked for and built.
fn exported() -> (Gallery, accesskit::TreeUpdate) {
    let mut g = Gallery::new();
    frame(&mut g);
    assert!(
        g.accessibility_tree_update().is_none(),
        "no tree before AT asks"
    );
    frame(&mut g);
    let tree = g
        .accessibility_tree_update()
        .expect("tree after the next frame");
    (g, tree)
}

fn find(tree: &accesskit::TreeUpdate, node: NodeId) -> &accesskit::Node {
    let id = acme_accessibility::to_access_id(node);
    &tree
        .nodes
        .iter()
        .find(|(existing, _)| *existing == id)
        .expect("node exported")
        .1
}

#[test]
fn frames_skip_the_tree_until_assistive_technology_asks() {
    let mut g = Gallery::new();
    frame(&mut g);
    frame(&mut g);
    assert!(g.accessibility.adapter.tree_ref().is_none());
}

#[test]
fn sidebar_controls_are_named_buttons_at_their_hit_rectangles() {
    let (g, tree) = exported();
    let mut checked = 0;
    for (index, region) in g.button_info.iter().enumerate() {
        let GalleryMessage::SelectCategory(_) = region.message else {
            continue;
        };
        let node = find(&tree, g.hit_nodes[index]);
        assert_eq!(node.role(), Role::Button);
        assert!(node.label().is_some_and(|label| !label.is_empty()));
        let bounds = node.bounds().expect("bounds");
        let [x, y, w, h] = region.rect.map(f64::from);
        assert_eq!(
            (bounds.x0, bounds.y0, bounds.x1, bounds.y1),
            (x, y, x + w, y + h)
        );
        checked += 1;
    }
    assert!(checked >= 8, "{checked} sidebar buttons");
}

#[test]
fn an_accessibility_click_activates_the_control_and_focuses_it() {
    let (mut g, _) = exported();
    let target = node_of(&g, GalleryMessage::SelectCategory(3));
    assert!(g.accessibility_request(&request(Action::Click, target)));
    assert_eq!(g.selected_category, 3);
    frame(&mut g);
    let tree = g.accessibility_tree_update().expect("tree");
    assert_eq!(tree.focus, acme_accessibility::to_access_id(target));
}

#[test]
fn focus_requests_only_land_on_exported_nodes() {
    let (mut g, tree) = exported();
    let category = g.selected_category;
    assert!(!g.accessibility_request(&request(Action::Focus, NodeId::new(u64::MAX / 2))));
    assert_eq!(
        g.accessibility_tree_update().expect("tree").focus,
        tree.focus
    );

    let target = node_of(&g, GalleryMessage::SelectCategory(1));
    assert_ne!(category, 1);
    assert!(g.accessibility_request(&request(Action::Focus, target)));
    assert_eq!(
        g.accessibility_tree_update().expect("tree").focus,
        acme_accessibility::to_access_id(target)
    );
    assert_eq!(
        g.selected_category, category,
        "focus alone does not activate"
    );
}

#[test]
fn focus_inside_a_page_returns_to_the_root_when_the_page_goes_away() {
    let (mut g, tree) = exported();
    let root = tree.tree.as_ref().expect("full tree").root;
    let in_page = g
        .button_info
        .iter()
        .position(|region| region.scrolled)
        .map(|index| g.hit_nodes[index])
        .expect("a control in the page");
    assert!(g.accessibility_request(&request(Action::Focus, in_page)));
    let other = if g.selected_category == 0 { 1 } else { 0 };
    g.dispatch_message(GalleryMessage::SelectCategory(other));
    frame(&mut g);
    let tree = g.accessibility_tree_update().expect("tree");
    assert!(
        !tree
            .nodes
            .iter()
            .any(|(id, _)| *id == acme_accessibility::to_access_id(in_page)),
        "the control left with its page"
    );
    assert_eq!(tree.focus, root, "the focus left with it");

    assert_eq!(g.accessibility.focus, None, "the dropped node is forgotten");
}

#[test]
fn the_page_body_is_exported_where_it_is_painted_after_scrolling() {
    let (mut g, _) = exported();
    g.scroll = 120.0_f32.min(g.max_scroll);
    assert!(g.scroll > 0.0, "the first page scrolls");
    frame(&mut g);
    let tree = g.accessibility_tree_update().expect("tree");
    let scroll_view = find(&tree, g.accessibility.scroll_view.expect("scroll view"));
    assert!(
        scroll_view.transform().is_none(),
        "the viewport itself stays put"
    );
    for child in scroll_view.children() {
        let node = &tree
            .nodes
            .iter()
            .find(|(id, _)| id == child)
            .expect("child")
            .1;
        assert_eq!(
            node.transform().copied(),
            Some(accesskit::Affine::translate((0.0, -f64::from(g.scroll))))
        );
    }
    assert!(!scroll_view.children().is_empty());
}

#[test]
fn scroll_into_view_brings_a_page_control_into_the_viewport() {
    let (mut g, _) = exported();
    let [_, top, _, height] = g.viewport_clip;
    let (index, rect) = g
        .button_info
        .iter()
        .enumerate()
        .filter(|(_, region)| region.scrolled && region.rect[1] + region.rect[3] > top + height)
        .map(|(index, region)| (index, region.rect))
        .next_back()
        .expect("a page control below the viewport");
    let node = g.hit_nodes[index];
    assert!(g.accessibility_request(&request(Action::ScrollIntoView, node)));
    let painted = rect[1] - g.scroll;
    assert!(
        painted >= top - 0.5 && painted + rect[3] <= top + height + 0.5,
        "{painted}"
    );
    assert!(
        !g.accessibility_request(&request(Action::ScrollIntoView, node)),
        "already visible"
    );
}

#[test]
fn unsupported_actions_and_non_controls_change_nothing() {
    let (mut g, tree) = exported();
    let category = g.selected_category;
    let root = tree.tree.as_ref().expect("full tree").root;
    let root = NodeId::new(root.0);
    assert!(!g.accessibility_request(&request(Action::Click, root)));
    let target = node_of(&g, GalleryMessage::SelectCategory(2));
    assert!(!g.accessibility_request(&request(Action::Expand, target)));
    assert_eq!(g.selected_category, category);
}
