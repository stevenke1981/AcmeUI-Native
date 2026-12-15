//! Exercise the component builders and the public AccessKit exporter together.
use acmeui_accessibility::build_tree_update;
use acmeui_ui::overlay::{context_menu, dropdown_menu};
use acmeui_ui::{WidgetNode, menu_item};

#[test]
fn nested_items_export_the_same_names_and_roles_as_top_level_items() {
    let parent = menu_item("more", "More")
        .on_click(1u8)
        .submenu(menu_item("save", "Save").on_click(2))
        .submenu(menu_item("lock", "Locked").disabled(true).on_click(3));
    let context: WidgetNode<_> = context_menu("ctx")
        .open_submenu("more")
        .item(parent.clone())
        .open(true)
        .into();
    let dropdown = dropdown_menu("dd")
        .open_submenu("more")
        .item(parent)
        .open(true)
        .build();
    for (menu, locked_role) in [(context, "Label"), (dropdown, "Button")] {
        let update = build_tree_update(&menu, &Default::default(), None, None);
        let item = |name| {
            update
                .nodes
                .iter()
                .find(|(_, n)| n.label() == Some(name))
                .unwrap()
        };
        assert!(
            update
                .nodes
                .iter()
                .all(|(_, node)| !node.label().is_some_and(|s| s.contains('▸'))),
            "a decorative submenu indicator reached the accessible tree"
        );
        let more = &item("More").1;
        assert_eq!(more.label(), Some("More"));
        assert_eq!(more.is_selected(), None);
        assert_eq!(more.is_expanded(), Some(true));
        assert_eq!(format!("{:?}", more.has_popup()), "Some(Menu)");
        assert_eq!(format!("{:?}", item("Save").1.role()), "Button");
        assert_eq!(format!("{:?}", item("Locked").1.role()), locked_role);
        if locked_role == "Button" {
            assert!(item("Locked").1.is_disabled());
        }
    }
}

#[test]
fn submenu_parent_names_and_popup_state_follow_the_host() {
    for requested in [false, true] {
        for disabled in [false, true] {
            let parent = menu_item("more", "More")
                .disabled(disabled)
                .submenu(menu_item("child", "Child").on_click(1u8));
            let ctx = context_menu("ctx").item(parent.clone()).open(true);
            let dd = dropdown_menu("dd").item(parent).open(true);
            let context: WidgetNode<_> = if requested {
                ctx.open_submenu("more").into()
            } else {
                ctx.into()
            };
            let dropdown = if requested {
                dd.open_submenu("more").build()
            } else {
                dd.build()
            };
            for (menu, role) in [(context, "Label"), (dropdown, "Button")] {
                let update = build_tree_update(&menu, &Default::default(), None, None);
                assert!(
                    update
                        .nodes
                        .iter()
                        .all(|(_, n)| !n.label().is_some_and(|s| s.contains('▸')))
                );
                let (_, more) = update
                    .nodes
                    .iter()
                    .find(|(_, n)| n.label() == Some("More"))
                    .expect("undecorated parent");
                assert_eq!(format!("{:?}", more.role()), role);
                assert_eq!(more.is_selected(), None);
                assert_eq!(more.is_expanded(), Some(requested && !disabled));
                assert_eq!(format!("{:?}", more.has_popup()), "Some(Menu)");
                assert_eq!(
                    update.nodes.iter().any(|(_, n)| n.label() == Some("Child")),
                    requested && !disabled
                );
            }
        }
    }
}

#[test]
fn literal_arrow_in_an_item_name_belongs_to_the_author() {
    let parent = menu_item("parent", "作者  ▸")
        .on_click(1u8)
        .submenu(menu_item("leaf", "Leaf  ▸").on_click(2));
    let menu = dropdown_menu("d")
        .open(true)
        .item(parent)
        .open_submenu("parent")
        .build();
    let update = build_tree_update(&menu, &Default::default(), None, None);
    for (label, expanded) in [("作者  ▸", Some(true)), ("Leaf  ▸", None)] {
        let (_, node) = update
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .unwrap();
        assert_eq!(node.is_expanded(), expanded);
    }
}
