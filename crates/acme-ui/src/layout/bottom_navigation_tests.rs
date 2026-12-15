use super::*;
use acmeui_core::RetainedTree;
use acmeui_widgets::{retained_binding::bind_retained, view_bridge::widget_to_views};

#[derive(Clone, Debug, PartialEq)]
enum Message {
    Select(usize),
    Updated(usize),
}

fn navigation(key: &str, selected: usize, labels: bool, updated: bool) -> WidgetNode<Message> {
    bottom_navigation()
        .key(key)
        .action(BottomNavigationAction::new("首頁").icon(crate::IconName::User))
        .action(BottomNavigationAction::new("搜尋").icon(crate::IconName::Search))
        .selected_index(selected)
        .show_labels(labels)
        .on_select(if updated {
            Message::Updated
        } else {
            Message::Select
        })
        .into()
}

#[test]
fn converted_actions_carry_current_indexed_messages_and_preserve_display_text() {
    for selected in [0, 1, usize::MAX] {
        for labels in [true, false] {
            for updated in [false, true] {
                let node = navigation("nav", selected, labels, updated);
                for (index, child) in node.children().iter().enumerate() {
                    let WidgetNode::Button(button) = child else {
                        panic!("configured navigation action must be a Button");
                    };
                    let expected = if updated {
                        Message::Updated(index)
                    } else {
                        Message::Select(index)
                    };
                    assert_eq!(button.activate(), Some(&expected));
                    let icon = if index == 0 {
                        crate::IconName::User
                    } else {
                        crate::IconName::Search
                    };
                    // ROADMAP 131: a vector icon and the plain label; the
                    // current item is selected and reported as current.
                    let name = if index == 0 { "首頁" } else { "搜尋" };
                    assert_eq!(button.label, if labels { name } else { "" });
                    assert_eq!(button.leading_icon, Some(icon));
                    assert_eq!(button.navigation_label(), Some(name));
                    assert_eq!(button.is_selected(), selected == index);
                    assert_eq!(button.accessibility_selected(), Some(selected == index));
                    assert_eq!(button.key.as_str(), format!("nav:action:{index}"));
                }
            }
        }
    }
}

#[test]
fn missing_callback_preserves_passive_labels_and_empty_actions_stay_empty() {
    for labels in [false, true] {
        let node: WidgetNode<Message> = bottom_navigation()
            .action(BottomNavigationAction::new("Read only"))
            .show_labels(labels)
            .into();
        // ROADMAP 139: a passive item is a row named by the label, with a
        // plain decorative label only when labels are shown.
        let item = &node.children()[0];
        assert!(matches!(item, WidgetNode::Row(_)));
        assert_eq!(
            item.access_state().and_then(|s| s.name.as_deref()),
            Some("Read only")
        );
        let texts: Vec<&str> = item
            .children()
            .iter()
            .filter_map(|c| match c {
                WidgetNode::Label(l) if l.decorative => Some(l.text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(texts, if labels { vec!["Read only"] } else { vec![] });
        assert!(!widget_to_views(&[node])[0].children[0].focusable);
    }
    let empty: WidgetNode<Message> = bottom_navigation().on_select(Message::Select).into();
    assert!(empty.children().is_empty());
}

/// ROADMAP 139: passive items draw a vector icon and report the current
/// page; the selected label is underlined, so the cue is not colour alone.
#[test]
fn passive_items_draw_icons_and_report_the_current_page() {
    let node: WidgetNode<Message> = bottom_navigation()
        .action(BottomNavigationAction::new("首頁").icon(crate::IconName::Home))
        .action(BottomNavigationAction::new("搜尋").icon(crate::IconName::Search))
        .selected_index(1)
        .show_labels(true)
        .into();
    for (index, (item, icon)) in node
        .children()
        .iter()
        .zip([crate::IconName::Home, crate::IconName::Search])
        .enumerate()
    {
        let current = item.access_state().and_then(|s| s.current);
        assert_eq!(current.is_some(), index == 1, "item {index}");
        assert!(crate::foundations::icon::is_icon(&item.children()[0], icon));
        let WidgetNode::Label(label) = &item.children()[1] else {
            panic!("a label");
        };
        assert_eq!(
            label.decoration == crate::style::TextDecoration::Underline,
            index == 1
        );
        assert!(!label.text.contains(['▣', '▢']));
    }
}

#[test]
fn action_identity_and_focus_survive_selection_label_changes_and_instance_reordering() {
    let mut tree = RetainedTree::new();
    let mut saved = None;
    for (selected, labels, reverse) in [
        (0, true, false),
        (1, false, true),
        (usize::MAX, true, true),
        (0, true, false),
    ] {
        let mut roots = vec![
            navigation("a", selected, labels, reverse),
            navigation("b", selected, labels, reverse),
        ];
        if reverse {
            roots.reverse();
        }
        tree.reconcile_roots(&widget_to_views(&roots)).unwrap();
        let binding = bind_retained(&roots, &tree);
        assert_eq!(binding.mismatches(), 0);
        let ids = ["a", "b"].map(|key| {
            let root = roots
                .iter()
                .find(|n| n.key().unwrap().as_str() == key)
                .unwrap();
            let root_id = binding.id_for(root).unwrap();
            assert!(!tree.get(root_id).unwrap().focusable);
            let children = root
                .children()
                .iter()
                .map(|n| binding.id_for(n).unwrap())
                .collect::<Vec<_>>();
            for &id in &children {
                assert!(tree.get(id).unwrap().focusable);
            }
            (root_id, children)
        });
        if let Some(saved) = &saved {
            assert_eq!(&ids, saved);
        }
        assert_ne!(ids[0].1[0], ids[0].1[1]);
        assert_ne!(ids[0].1[0], ids[1].1[0]);
        saved = Some(ids);
    }
}

#[test]
fn configured_navigation_has_finite_nonoverlapping_real_layout() {
    for width in [240.0, 600.0] {
        for labels in [false, true] {
            let node = navigation("layout", 1, labels, false);
            let context = acmeui_layout::WidgetLayoutContext {
                body_font_size: 14.0,
                body_line_height: 20.0,
                label_font_size: 13.0,
                control_height: 36.0,
                scale_factor: 1.0,
            };
            let layout = node.to_layout_with_context(acmeui_core::NodeId::new(1), &context);
            let mut fonts = acmeui_text::FontSystem::new();
            let snapshot = acmeui_layout::LayoutEngine::new()
                .compute_with_text(&layout, (width, 120.0), &mut fonts, 1.0)
                .unwrap();
            let parent = snapshot.get(layout.id).unwrap();
            assert_eq!(parent.height, 56.0);
            let mut right = parent.x;
            for child in &layout.children {
                let r = snapshot.get(child.id).unwrap();
                assert!(r.width.is_finite() && r.width > 0.0 && r.height > 0.0);
                assert!(r.x >= right && r.x + r.width <= parent.x + parent.width + 0.01);
                assert!(r.y >= parent.y && r.y + r.height <= parent.y + parent.height + 0.01);
                right = r.x + r.width;
            }
        }
    }
}
