//! ROADMAP 204: the Data page shows a live table, laid out on its columns.
use super::*;
use acmeui_widgets::style::ColorToken;
use acmeui_widgets::{TableColumn, TableRow, table};

impl Gallery {
    pub(super) fn data_table_example(&self) -> WidgetNode<GalleryMessage> {
        let header = |text: &str| {
            acmeui_widgets::label_builder(text)
                .text_color(ColorToken::MutedForeground)
                .build()
        };
        let mut sample = table("data_table_example")
            .column(TableColumn::new("name", header("Name"), 160.0))
            .column(TableColumn::new("role", header("Role"), 160.0))
            .column(TableColumn::new("status", header("Status"), 120.0));
        for (name, role, status) in [
            ("Ada", "Engineer", "Active"),
            ("Lin · 林", "Designer", "Away"),
            ("Kai", "Writer", "Active"),
        ] {
            sample = sample.add_row(TableRow::new(vec![label(name), label(role), label(status)]));
        }
        column()
            .gap(6.0)
            .child(label(
                "Columns have a header and a width; each row's cells sit on them.",
            ))
            .child(sample.build())
            .build()
    }
}
