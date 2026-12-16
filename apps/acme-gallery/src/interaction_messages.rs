//! ROADMAP 215: accordion titles and tag close controls send typed
//! messages; the Gallery owns which sections are open and which tags remain.
use super::*;
use acmeui_ui::foundations as f;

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
        column()
            .key("gallery_interaction_messages")
            .gap(12.0)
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
