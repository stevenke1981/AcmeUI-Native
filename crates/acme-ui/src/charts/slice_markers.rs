//! Shared text segments and legends for pie and donut placeholders.
use crate::{WidgetNode, column, label_builder, label_with_size, row};
use acme_theme::ThemeColor;

pub(super) fn slice_markers<'a, M>(
    id: &str,
    slices: impl Iterator<Item = (&'a str, f32, ThemeColor)>,
    total: f32,
    blocks: usize,
    font_size: f32,
    pad: bool,
) -> (WidgetNode<M>, WidgetNode<M>) {
    let mut bar = row();
    let mut legend = column().key(format!("{id}_legend")).gap(2.);
    let mut used = 0;
    for (name, value, color) in slices {
        let fraction = (value / total).clamp(0., 1.);
        let count = (fraction * blocks as f32).round() as usize;
        if count > 0 {
            bar = bar.child(
                label_builder("█".repeat(count))
                    .font_size(font_size)
                    .color(color)
                    .decorative()
                    .build(),
            );
            used += count;
        }
        let pct = (fraction * 100.).round() as u32;
        legend = legend.child(
            row()
                .gap(4.)
                .child(
                    label_builder("■")
                        .font_size(12.)
                        .color(color)
                        .decorative()
                        .build(),
                )
                .child(label_with_size(format!("{name} — {value} ({pct}%)"), 12.)),
        );
    }
    if pad && used < blocks {
        bar = bar.child(
            label_builder("░".repeat(blocks - used))
                .font_size(font_size)
                .decorative()
                .build(),
        );
    } else if used == 0 {
        bar = bar.child(label_builder("█").font_size(font_size).decorative().build());
    }
    (bar.build(), legend.build())
}
