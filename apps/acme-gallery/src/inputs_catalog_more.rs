//! ROADMAP 119: the remaining input components from `acmeui_ui::inputs`.
//! `button_group` is interactive: its selection is Gallery state. The rest
//! are static previews.
use super::*;
use acmeui_ui::inputs::{
    SelectOption, autocomplete, autocomplete_option, button_group, cascader, cascader_option,
    mentions, multi_select, multi_select_option, transfer, transfer_item, tree_select,
    tree_select_node,
};

impl Gallery {
    /// The second inputs catalog, in display order: (name, node).
    pub(super) fn inputs_catalog_more_entries(
        &self,
    ) -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
        vec![
            ("button_group", {
                let group: WidgetNode<GalleryMessage> = button_group("catalog_button_group_view")
                    .item("Day · 日", GalleryMessage::ButtonGroupSelect(0))
                    .item("Week · 週", GalleryMessage::ButtonGroupSelect(1))
                    .item("Month · 月", GalleryMessage::ButtonGroupSelect(2))
                    .selected(self.button_group_selected)
                    .into();
                column()
                    .gap(6.0)
                    .child(group)
                    .child(label(format!(
                        "Button group selected: {}",
                        self.button_group_selected
                    )))
                    .build()
            }),
            (
                "autocomplete",
                autocomplete("catalog_autocomplete_view")
                    .placeholder("Country · 國家")
                    .option(autocomplete_option("Taiwan", "tw"))
                    .option(autocomplete_option("Japan", "jp"))
                    .into(),
            ),
            (
                "multi_select",
                multi_select("catalog_multi_select_view")
                    .placeholder("Labels · 標籤")
                    .option(multi_select_option("Bug", "bug"))
                    .option(multi_select_option("Docs", "docs"))
                    .selected_values(vec!["bug".into()])
                    .into(),
            ),
            (
                "cascader",
                cascader("catalog_cascader_view")
                    .placeholder("Region · 地區")
                    .option(cascader_option("Taiwan", "tw").child(cascader_option("Taipei", "tpe")))
                    .selected_path(vec!["tw".into(), "tpe".into()])
                    .into(),
            ),
            (
                "tree_select",
                tree_select("catalog_tree_select_view")
                    .placeholder("Folder · 資料夾")
                    .option(
                        tree_select_node("Documents", "docs")
                            .child(tree_select_node("Taxes", "tax")),
                    )
                    .selected_value(Some("tax".into()))
                    .into(),
            ),
            (
                "mentions",
                mentions("catalog_mentions_view")
                    .placeholder("Mention someone · 提及")
                    .option(SelectOption::new("Mei Lin", "meilin"))
                    .into(),
            ),
            (
                "transfer",
                transfer("catalog_transfer_view")
                    .source_item(transfer_item("Alpha", "a"))
                    .source_item(transfer_item("Beta", "b"))
                    .target_item(transfer_item("Gamma", "c"))
                    .into(),
            ),
        ]
    }
}
