//! ROADMAP 205: the Data page shows a live tree; each visible node is a row
//! indented by its depth.
use super::*;
use acmeui_widgets::{IconName, TreeNode, paint_icon, tree};

/// The side of a node's disclosure chevron, or of the gap a leaf keeps.
const CHEVRON: f32 = 14.0;

/// A node row: a chevron when it has children (down when open), then its name.
fn node_row(name: &str, disclosure: Option<bool>) -> WidgetNode<GalleryMessage> {
    let mark = match disclosure {
        Some(open) => {
            let icon = if open {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            };
            canvas()
                .size(CHEVRON, CHEVRON)
                .decorative()
                .paint(move |painter, rect, theme| {
                    paint_icon(
                        painter,
                        icon,
                        rect,
                        theme_color(theme.colors.muted_foreground),
                    )
                })
                .build()
        }
        None => column().width(CHEVRON).build(),
    };
    row()
        .gap(6.0)
        .items_center()
        .child(mark)
        .child(label(name))
        .build()
}

impl Gallery {
    pub(super) fn data_tree_example(&self) -> WidgetNode<GalleryMessage> {
        let leaf = |key: &str, name: &str| TreeNode::new(key, node_row(name, None));
        let sample = tree("data_tree_example")
            .child(
                TreeNode::new("src", node_row("src", Some(true)))
                    .expanded(true)
                    .child(leaf("main", "main.rs"))
                    .child(
                        TreeNode::new("widgets", node_row("widgets", Some(false)))
                            .child(leaf("button", "button.rs")),
                    ),
            )
            .child(
                TreeNode::new("docs", node_row("docs · 文件", Some(false)))
                    .child(leaf("guide", "guide.md")),
            )
            .child(leaf("cargo", "Cargo.toml"));
        column()
            .gap(6.0)
            .child(label(
                "Each visible node is a row, indented by its depth; collapsed nodes hide their children.",
            ))
            .child(sample.build())
            .build()
    }
}
