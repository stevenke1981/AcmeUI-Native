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
        target: acmeui_accessibility::to_access_id(node),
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
    let id = acmeui_accessibility::to_access_id(node);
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
    assert_eq!(tree.focus, acmeui_accessibility::to_access_id(target));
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
        acmeui_accessibility::to_access_id(target)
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
            .any(|(id, _)| *id == acmeui_accessibility::to_access_id(in_page)),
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

fn render(g: &mut Gallery) -> acmeui_core::Scene {
    g.frame(FrameContext {
        window: WindowId(1),
        logical_width: 1100.0,
        logical_height: 760.0,
        scale_factor: 1.0,
    })
}

/// Outlined quads in the theme's ring colour.
fn rings(g: &Gallery, scene: &acmeui_core::Scene) -> Vec<[f32; 4]> {
    let ring = acmeui_widgets::painter_bridge::theme_color(g.current_theme().colors.ring);
    scene
        .commands()
        .iter()
        .filter_map(|command| match command {
            DrawCommand::Quad(quad)
                if quad.border_width == 2.0
                    && quad.border_color == ring
                    && quad.color == acmeui_core::Color::TRANSPARENT =>
            {
                let r = quad.rect;
                Some([
                    r.origin.x.get(),
                    r.origin.y.get(),
                    r.size.width.get(),
                    r.size.height.get(),
                ])
            }
            _ => None,
        })
        .collect()
}

fn press(x: f32, y: f32) -> PlatformEvent {
    PlatformEvent::PointerButton {
        window: WindowId(1),
        pressed: true,
        x,
        y,
        button: 0,
        pointer: 0,
        shift: false,
        ctrl: false,
        alt: false,
    }
}

fn outset([x, y, w, h]: [f32; 4]) -> [f32; 4] {
    [x - 2.0, y - 2.0, w + 4.0, h + 4.0]
}

#[test]
fn assistive_focus_is_outlined_in_the_ring_colour() {
    let (mut g, _) = exported();
    let before = {
        let scene = render(&mut g);
        rings(&g, &scene)
    }
    .len();
    let index = g
        .button_info
        .iter()
        .position(|region| region.message == GalleryMessage::SelectCategory(2))
        .expect("sidebar item");
    let rect = g.button_info[index].rect;
    assert!(g.accessibility_request(&request(Action::Focus, g.hit_nodes[index])));
    let after = {
        let scene = render(&mut g);
        rings(&g, &scene)
    };
    assert_eq!(after.len(), before + 1);
    assert!(after.contains(&outset(rect)), "{after:?}");
}

#[test]
fn a_page_control_ring_moves_with_the_scroll() {
    let (mut g, _) = exported();
    let [_, top, _, height] = g.viewport_clip;
    let index = g
        .button_info
        .iter()
        .position(|region| region.scrolled && region.rect[1] > top + 40.0)
        .expect("a page control");
    let rect = g.button_info[index].rect;
    g.scroll = 30.0_f32.min(g.max_scroll);
    assert!(g.scroll > 0.0);
    assert!(rect[1] - g.scroll + rect[3] < top + height, "still visible");
    assert!(g.accessibility_request(&request(Action::Focus, g.hit_nodes[index])));
    let scroll = g.scroll;
    let rings = {
        let scene = render(&mut g);
        rings(&g, &scene)
    };
    let [x, y, w, h] = outset(rect);
    assert!(rings.contains(&[x, y - scroll, w, h]), "{rings:?}");
}

#[test]
fn pointer_and_key_input_release_the_assistive_focus() {
    let (mut g, _) = exported();
    let target = node_of(&g, GalleryMessage::SelectCategory(2));
    let baseline = {
        let scene = render(&mut g);
        rings(&g, &scene)
    }
    .len();

    for input in [
        press(1.0, 1.0),
        PlatformEvent::Key {
            window: WindowId(1),
            key: acmeui_platform::PlatformKey::Tab,
            pressed: true,
            shift: false,
            ctrl: false,
            alt: false,
            meta: false,
            repeat: false,
            text: None,
            character: None,
        },
    ] {
        assert!(g.accessibility_request(&request(Action::Focus, target)));
        assert!(g.event(input), "the ring goes away, so redraw");
        assert_eq!(g.accessibility.focus, None);
        assert_eq!(
            {
                let scene = render(&mut g);
                rings(&g, &scene)
            }
            .len(),
            baseline
        );
    }
    // Input with no assistive focus leaves the redraw decision to the page.
    assert!(!g.accessibility.release_on_input(&press(1.0, 1.0)));
}

/// A Gallery showing the snackbar (with Undo) after AT asked for the tree.
fn with_snackbar() -> (Gallery, accesskit::TreeUpdate) {
    let (mut g, _) = exported();
    g.dispatch_message(GalleryMessage::SnackbarShow(true));
    frame(&mut g);
    let tree = g.accessibility_tree_update().expect("tree");
    (g, tree)
}

fn named<'a>(
    tree: &'a accesskit::TreeUpdate,
    name: &str,
) -> (accesskit::NodeId, &'a accesskit::Node) {
    tree.nodes
        .iter()
        .find(|(_, node)| node.label() == Some(name))
        .map(|(id, node)| (*id, node))
        .unwrap_or_else(|| panic!("{name} exported"))
}

#[test]
fn the_snackbar_is_exported_under_the_root_with_its_own_id_range() {
    let (g, tree) = with_snackbar();
    let root = tree.tree.as_ref().expect("full tree").root;
    let root_node = &tree
        .nodes
        .iter()
        .find(|(id, _)| *id == root)
        .expect("root")
        .1;
    let overlay_root = *root_node.children().last().expect("overlay child");
    assert_ne!(overlay_root.0 & accessibility::OVERLAY_BIT, 0);

    let mut ids: Vec<_> = tree.nodes.iter().map(|(id, _)| id.0).collect();
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count, "no ID is exported twice");
    for (_, node) in &tree.nodes {
        for child in node.children() {
            assert!(
                tree.nodes.iter().any(|(id, _)| id == child),
                "child {child:?} exported"
            );
        }
    }

    let (undo_id, undo) = named(&tree, "Undo · 復原");
    assert_eq!(undo.role(), Role::Button);
    assert_ne!(undo_id.0 & accessibility::OVERLAY_BIT, 0);
    let index = g
        .button_info
        .iter()
        .position(|region| region.message == GalleryMessage::SnackbarAction)
        .expect("undo region");
    let [x, y, w, h] = g.button_info[index].rect.map(f64::from);
    let bounds = undo.bounds().expect("bounds");
    assert_eq!(
        (bounds.x0, bounds.y0, bounds.x1, bounds.y1),
        (x, y, x + w, y + h)
    );

    let message = tree
        .nodes
        .iter()
        .find(|(_, node)| node.live().is_some())
        .map(|(_, node)| node)
        .expect("live message");
    assert_eq!(message.live(), Some(accesskit::Live::Polite));
    assert!(
        message
            .value()
            .is_some_and(|text| text.starts_with("Item archived"))
    );
}

#[test]
fn snackbar_controls_activate_through_assistive_technology_and_then_leave() {
    let (mut g, tree) = with_snackbar();
    let (undo, _) = named(&tree, "Undo · 復原");
    let undo = NodeId::new(undo.0);
    assert!(g.accessibility_request(&request(Action::Focus, undo)));
    assert_eq!(
        g.accessibility_tree_update().expect("tree").focus.0,
        undo.get()
    );

    assert!(g.accessibility_request(&request(Action::Click, undo)));
    assert!(!g.snackbar.visible, "Undo closes the snackbar");
    frame(&mut g);
    let tree = g.accessibility_tree_update().expect("tree");
    assert!(
        tree.nodes
            .iter()
            .all(|(id, _)| id.0 & accessibility::OVERLAY_BIT == 0)
    );
    assert_eq!(
        g.accessibility.focus, None,
        "the focus left with the snackbar"
    );
}

#[test]
fn page_and_snackbar_ids_resolve_to_their_own_regions() {
    let (g, _) = with_snackbar();
    for (index, (node, region)) in g.hit_nodes.iter().zip(&g.button_info).enumerate() {
        let overlay = snackbar::is_overlay_action(region.message);
        let exported = if overlay {
            NodeId::new(node.get() | accessibility::OVERLAY_BIT)
        } else {
            *node
        };
        let found = g.hit_index_of(exported).expect("resolves");
        assert_eq!(
            snackbar::is_overlay_action(g.button_info[found].message),
            overlay,
            "region {index} resolved across the ranges"
        );
        assert_eq!(g.hit_nodes[found], *node);
    }
}

/// The Overlay page after AT asked for the tree, with `open` applied.
fn overlay_page(open: &[GalleryMessage]) -> (Gallery, accesskit::TreeUpdate) {
    let mut g = Gallery::new();
    g.selected_category = 4;
    frame(&mut g);
    g.accessibility_tree_update();
    for message in open {
        g.dispatch_message(*message);
        frame(&mut g);
    }
    frame(&mut g);
    let tree = g.accessibility_tree_update().expect("tree");
    (g, tree)
}

/// The exported node and hit region of the panel control sending `message`.
fn panel_control(
    g: &Gallery,
    tree: &accesskit::TreeUpdate,
    message: GalleryMessage,
) -> (NodeId, accesskit::Rect, [f32; 4]) {
    let index = g
        .button_info
        .iter()
        .position(|region| region.message == message)
        .expect("panel control has a hit region");
    let node = g.hit_nodes[index];
    assert!(
        node.get() < 1 << 56,
        "{message:?} uses a retained ID, not a panel layout ID"
    );
    let bounds = find(tree, node).bounds().expect("panel control has bounds");
    (node, bounds, g.button_info[index].rect)
}

#[test]
fn submenu_and_dropdown_panels_export_their_controls_at_the_painted_place() {
    let (g, tree) = overlay_page(&[
        GalleryMessage::ContextMenuShow,
        GalleryMessage::ContextMenuMore,
    ]);
    let (_, bounds, [x, y, w, h]) = panel_control(&g, &tree, GalleryMessage::ContextMenuCopyPath);
    let (x, y, w, h) = (f64::from(x), f64::from(y), f64::from(w), f64::from(h));
    assert_eq!(
        (bounds.x0, bounds.y0, bounds.x1, bounds.y1),
        (x, y, x + w, y + h)
    );

    let (g, tree) = overlay_page(&[GalleryMessage::DropdownToggle]);
    for item in 0..3 {
        panel_control(&g, &tree, GalleryMessage::DropdownSelect(item));
    }
}

#[test]
fn an_accessibility_click_on_a_dropdown_item_selects_it() {
    let (mut g, tree) = overlay_page(&[GalleryMessage::DropdownToggle]);
    let (node, _, _) = panel_control(&g, &tree, GalleryMessage::DropdownSelect(1));
    assert!(g.accessibility_request(&request(Action::Click, node)));
    assert_eq!(g.dropdown_status, "Export Scene");
}

#[test]
fn panel_bounds_go_away_with_the_panel() {
    let (mut g, _) = overlay_page(&[GalleryMessage::DropdownToggle]);
    assert!(!g.accessibility.panel_bounds.is_empty());
    g.dispatch_message(GalleryMessage::DropdownToggle);
    frame(&mut g);
    assert!(!g.dropdown_open);
    assert!(g.accessibility.panel_bounds.is_empty());
}

/// Pairs of (detached layout ID, retained ID) for nodes at the same place.
fn zip_ids(detached: &LayoutNode, bound: &LayoutNode, out: &mut Vec<(NodeId, NodeId)>) {
    out.push((detached.id, bound.id));
    for (d, b) in detached.children.iter().zip(&bound.children) {
        zip_ids(d, b, out);
    }
}

#[test]
fn panel_ids_pair_each_detached_layout_node_with_its_retained_widget() {
    let panel: WidgetNode<GalleryMessage> = column()
        .key("panel")
        .child(button("first", "First").on_click(GalleryMessage::DpiInfo))
        .child(
            acmeui_widgets::popover(
                "nested",
                button("anchor", "Anchor").on_click(GalleryMessage::DpiInfo),
            )
            .content(label("Inside"))
            .build(),
        )
        .child(acmeui_widgets::tooltip(
            "tip",
            button("tipped", "Tipped"),
            "Hint",
        ))
        .build();
    let context = WidgetLayoutContext {
        body_font_size: 14.0,
        body_line_height: 20.0,
        label_font_size: 13.0,
        control_height: 36.0,
        scale_factor: 1.0,
    };
    let mut retained = RetainedLayoutState::new();
    let (bound_layout, used) = retained_layout_root_bound(&panel, &mut retained, &context);
    assert!(used);
    let binding = bind_retained(std::slice::from_ref(&panel), &retained.tree);
    let detached = panel.to_layout_with_context(NodeId::new(1 << 56), &context);

    let mut expected = Vec::new();
    zip_ids(&detached, &bound_layout, &mut expected);
    let mut ids = Vec::new();
    accessibility::panel_ids(&panel, &detached, &binding, &mut ids);
    assert_eq!(ids, expected);
}

/// Exported text nodes (no hit region) with their tree bounds.
fn text_nodes(g: &Gallery, tree: &accesskit::TreeUpdate) -> Vec<(NodeId, [f32; 4])> {
    tree.nodes
        .iter()
        .filter(|(_, node)| node.role() == accesskit::Role::Label)
        .filter_map(|(id, node)| {
            let b = node.bounds()?;
            let id = NodeId::new(id.0);
            let rect = [
                b.x0 as f32,
                b.y0 as f32,
                (b.x1 - b.x0) as f32,
                (b.y1 - b.y0) as f32,
            ];
            g.hit_index_of(id).is_none().then_some((id, rect))
        })
        .collect()
}

#[test]
fn page_bounds_agree_with_hit_regions() {
    let (mut g, _) = exported();
    frame(&mut g);
    assert!(!g.button_info.is_empty());
    let mut ids: Vec<_> = g
        .accessibility
        .page_bounds
        .iter()
        .map(|(id, _, _)| *id)
        .collect();
    let count = ids.len();
    ids.sort_by_key(|id| id.get());
    ids.dedup();
    assert_eq!(ids.len(), count, "one entry per node, refreshed each frame");
    let scroll_view = g.accessibility.scroll_view.expect("scroll view");
    assert!(
        g.accessibility
            .page_bounds
            .iter()
            .any(|(id, _, scrolled)| *id == scroll_view && !scrolled),
        "the viewport itself does not scroll"
    );
    for (region, node) in g.button_info.iter().zip(&g.hit_nodes) {
        let (_, rect, scrolled) = g
            .accessibility
            .page_bounds
            .iter()
            .find(|(id, _, _)| id == node)
            .unwrap_or_else(|| panic!("{:?} has page bounds", region.message));
        assert_eq!(
            (*rect, *scrolled),
            (region.rect, region.scrolled),
            "{:?}",
            region.message
        );
    }
}

#[test]
fn a_focused_text_node_is_outlined_where_it_is_exported() {
    let (mut g, tree) = exported();
    let [_, top, _, height] = g.viewport_clip;
    let (node, rect) = text_nodes(&g, &tree)
        .into_iter()
        .find(|(_, [_, y, _, h])| *y > top && y + h < top + height)
        .expect("a visible page text");
    assert!(g.accessibility_request(&request(Action::Focus, node)));
    let rings = {
        let scene = render(&mut g);
        rings(&g, &scene)
    };
    assert_eq!(rings, [outset(rect)]);
}

#[test]
fn scroll_into_view_brings_page_text_into_the_viewport() {
    let (mut g, tree) = exported();
    let [_, top, _, height] = g.viewport_clip;
    let (node, [_, y, _, h]) = text_nodes(&g, &tree)
        .into_iter()
        .filter(|(_, [_, y, _, h])| y + h > top + height)
        .next_back()
        .expect("page text below the viewport");
    assert!(g.accessibility_request(&request(Action::ScrollIntoView, node)));
    let painted = y - g.scroll;
    assert!(
        painted >= top - 0.5 && painted + h <= top + height + 0.5,
        "{painted}"
    );
}

#[test]
fn a_focused_passive_node_in_an_open_panel_is_outlined_at_the_panel() {
    let (mut g, tree) = overlay_page(&[GalleryMessage::DropdownToggle]);
    let (node, rect) = g
        .accessibility
        .panel_bounds
        .iter()
        .find(|(id, _)| {
            g.hit_index_of(*id).is_none()
                && tree
                    .nodes
                    .iter()
                    .any(|(exported, _)| exported.0 == id.get())
        })
        .map(|(id, r)| (*id, [r.x, r.y, r.width, r.height]))
        .expect("a passive panel node");
    // The panel opens below the viewport; AT scrolls it into view first.
    assert!(g.accessibility_request(&request(Action::ScrollIntoView, node)));
    frame(&mut g);
    assert!(g.dropdown_open, "scrolling keeps the panel open");
    assert!(g.accessibility_request(&request(Action::Focus, node)));
    let scroll = g.scroll;
    let rings = {
        let scene = render(&mut g);
        rings(&g, &scene)
    };
    let [x, y, w, h] = outset(rect);
    assert_eq!(rings, [[x, y - scroll, w, h]]);
}

/// ROADMAP 104: no clickable node on any page is named only by glyphs. A
/// screen reader would otherwise read "black down-pointing triangle" for a
/// combobox toggle; glyphs chosen at run time slip past source scans.
#[test]
fn no_clickable_node_on_any_page_is_named_only_by_glyphs() {
    let (mut g, _) = exported();
    let mut offenders = Vec::new();
    for (category, info) in CATEGORIES.iter().enumerate() {
        g.selected_category = category;
        frame(&mut g);
        let tree = g.accessibility_tree_update().expect("tree");
        for (_, node) in &tree.nodes {
            if !node.supports_action(Action::Click) {
                continue;
            }
            let name = node.label().unwrap_or_default();
            if !name.trim().is_empty() && !name.chars().any(char::is_alphanumeric) {
                offenders.push(format!("{}: {:?} {name:?}", info.name, node.role()));
            }
        }
    }
    assert!(offenders.is_empty(), "{offenders:#?}");
}
