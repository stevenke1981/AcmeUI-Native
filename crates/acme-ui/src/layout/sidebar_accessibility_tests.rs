//! Standalone cross-crate regression. Build and run commands are in the
//! ROADMAP 067 report (the component crate has no AccessKit dependency).
use acmeui_accessibility::build_tree_update;
use acmeui_ui::layout::sidebar::{SidebarItem, SidebarState, sidebar};
use acmeui_ui::{IconName, WidgetNode};

#[test]
fn sidebar_exports_full_names_and_only_the_current_selection() {
    for state in [SidebarState::Expanded, SidebarState::Collapsed] {
        for current in [0, 1] {
            let sidebar: WidgetNode<()> = sidebar()
                .state(state)
                .item(
                    SidebarItem::new("收件匣")
                        .value("inbox")
                        .icon(IconName::User)
                        .active(current == 0),
                )
                .item(
                    SidebarItem::new("草稿")
                        .value("drafts")
                        .active(current == 1),
                )
                .item(SidebarItem::new("封存").disabled(true))
                .on_select(|_| ())
                .into();
            let update = build_tree_update(&sidebar, &Default::default(), None, None);
            let items: Vec<_> = update
                .nodes
                .iter()
                .filter_map(|(_, node)| {
                    node.label().map(|name| {
                        (
                            name,
                            node.is_selected(),
                            node.is_disabled(),
                            format!("{:?}", node.role()),
                        )
                    })
                })
                .collect();
            assert_eq!(
                items,
                [
                    ("收件匣", Some(current == 0), false, "Button".into()),
                    ("草稿", Some(current == 1), false, "Button".into()),
                    ("封存", Some(false), true, "Button".into())
                ],
                "{state:?}, current={current}"
            );
        }
    }
}
