//! ROADMAP 106 evidence: components whose text uses theme tokens, so switching
//! the theme pack or dark mode recolours them.
use super::*;
use acmeui_ui::foundations::diff_viewer::{DiffLineKind, diff_line, diff_viewer};
use acmeui_ui::foundations::focus_ring::focus_ring;
use acmeui_ui::foundations::link::link;
use acmeui_ui::layout::page_header::page_header;

pub(super) fn theme_token_text_examples() -> WidgetNode<GalleryMessage> {
    column()
        .key("token_text")
        .gap(8.0)
        .child(label(
            "These colours come from the active theme: switch packs or dark mode.",
        ))
        .child(
            row()
                .gap(16.0)
                .child(
                    row()
                        .key("token_link")
                        .child(link::<GalleryMessage>("token_link_l", "Docs · 文件").build())
                        .build(),
                )
                .child(
                    row()
                        .key("token_link_disabled")
                        .child(
                            link::<GalleryMessage>("token_link_d", "Archived · 封存")
                                .disabled(true)
                                .build(),
                        )
                        .build(),
                )
                .build(),
        )
        .child(
            row()
                .key("token_diff")
                .child(
                    diff_viewer::<GalleryMessage>("token_diff_view")
                        .line(diff_line("let theme = active();", DiffLineKind::Added))
                        .line(diff_line(
                            "let theme = Theme::light();",
                            DiffLineKind::Removed,
                        )),
                )
                .build(),
        )
        .child(
            row()
                .key("token_ring")
                .child(
                    focus_ring::<GalleryMessage>("token_ring_view")
                        .focused(true)
                        .child(label("Focused · 已聚焦")),
                )
                .build(),
        )
        .child(
            row()
                .key("token_header")
                .child(
                    page_header::<GalleryMessage>("token_header_view", "Reports")
                        .description("Monthly figures · 每月數據"),
                )
                .build(),
        )
        .build()
}
