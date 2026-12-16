//! ROADMAP 215: accordion titles and tag close controls send typed
//! messages; the Gallery owns which sections are open and which tags remain.
//! ROADMAP 234: tabs and colour swatches send typed selections too.
use super::*;
use acmeui_ui::foundations as f;
use acmeui_ui::inputs::{color_picker, color_swatch};
use acmeui_ui::layout::tabs;

pub(super) const TAB_NAMES: [&str; 3] = ["Overview", "Activity", "Settings"];
pub(super) const PICKER_SWATCHES: [(&str, &str); 4] = [
    ("Ocean", "#2563EB"),
    ("Leaf", "#16A34A"),
    ("Amber", "#F59E0B"),
    ("Rose", "#E11D48"),
];

/// The selection message for a swatch, by its index in `PICKER_SWATCHES`.
fn color_message(hex: &str) -> GalleryMessage {
    let index = PICKER_SWATCHES
        .iter()
        .position(|(_, h)| h.eq_ignore_ascii_case(hex))
        .unwrap_or(0);
    GalleryMessage::ColorSelect(index as u8)
}

/// A swatch's clickable column, for the Gallery's hit regions.
pub(super) fn swatch_action(widget: &WidgetNode<GalleryMessage>) -> Option<GalleryMessage> {
    match widget {
        WidgetNode::Column(column) => column
            .message
            .filter(|m| matches!(m, GalleryMessage::ColorSelect(_))),
        _ => None,
    }
}

pub(super) const TAG_NAMES: [&str; 3] = ["Rust", "Native · 原生", "Beta"];
const SECTIONS: [(&str, &str); 2] = [
    ("Shipping · 運送", "Ships in 2 days."),
    ("Returns · 退貨", "Returns are free for 30 days."),
];

impl Gallery {
    pub(super) fn interaction_message_examples(&self) -> WidgetNode<GalleryMessage> {
        let accordion = SECTIONS.iter().zip(self.accordion_open).fold(
            f::accordion()
                .id("gallery_accordion")
                .on_toggle(GalleryMessage::AccordionToggle),
            |accordion, ((title, body), open)| {
                let section = f::AccordionSection::new(*title, label(*body));
                accordion.section(if open { section.open() } else { section })
            },
        );
        let tags = TAG_NAMES
            .iter()
            .enumerate()
            .filter(|(index, _)| !self.tags_removed[*index])
            .fold(row().key("gallery_tags").gap(8.0), |tags, (index, name)| {
                tags.child(
                    f::tag(*name)
                        .on_remove(GalleryMessage::TagRemove(index))
                        .build(),
                )
            });
        let remaining = self
            .tags_removed
            .iter()
            .filter(|removed| !**removed)
            .count();
        let mut picker = color_picker::<GalleryMessage>("gallery_color_select")
            .open(true)
            .selected(
                self.picked_color
                    .map(|i| PICKER_SWATCHES[i as usize].1.to_owned()),
            )
            .on_select(color_message);
        picker.swatches = PICKER_SWATCHES
            .iter()
            .map(|(name, hex)| color_swatch(*name, *hex))
            .collect();
        column()
            .key("gallery_interaction_messages")
            .gap(12.0)
            .child(label("Click a tab to select it · 點選分頁"))
            .child(
                TAB_NAMES
                    .iter()
                    .fold(tabs::<GalleryMessage>(), |tabs, name| tabs.tab(*name))
                    .selected(self.tab_selected)
                    .on_select(GalleryMessage::TabSelect)
                    .build(),
            )
            .child(label(format!("Tab: {}", TAB_NAMES[self.tab_selected])))
            .child(label("Click a swatch to choose it · 點選色票"))
            .child(WidgetNode::from(picker))
            .child(label(format!(
                "Color: {}",
                self.picked_color
                    .map_or("none", |i| PICKER_SWATCHES[i as usize].0)
            )))
            .child(label("Click a title to toggle it · 點選標題切換"))
            .child(accordion.build())
            .child(label("Click × to remove a tag · 點 × 移除標籤"))
            .child(tags.build())
            .child(
                row()
                    .key("gallery_tags_footer")
                    .gap(8.0)
                    .items_center()
                    .child(
                        button("gallery_tags_restore", "Restore tags · 還原")
                            .on_click(GalleryMessage::TagsRestore),
                    )
                    .child(label(format!("Tags left: {remaining}")))
                    .build(),
            )
            .build()
    }
}
