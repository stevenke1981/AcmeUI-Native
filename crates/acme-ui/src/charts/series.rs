//! Data shared by the line and bar charts (ROADMAP 134): named series over
//! categories, the value domain, the series palette and the accessible
//! summary.

use crate::WidgetNode;
use acmeui_theme::{Theme, ThemeColor};

/// A named series of values, one per category.
///
/// A non-finite value (`f32::NAN`) is a missing value: a line chart breaks
/// its line there, and a bar chart draws no bar.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSeries {
    pub name: String,
    pub values: Vec<f32>,
}

impl ChartSeries {
    pub fn new(name: impl Into<String>, values: impl IntoIterator<Item = f32>) -> Self {
        Self {
            name: name.into(),
            values: values.into_iter().collect(),
        }
    }
}

/// The value range a chart maps onto its height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Domain {
    pub min: f32,
    pub max: f32,
}

impl Domain {
    /// A valid `explicit` range wins. Otherwise the domain runs from zero, or
    /// the lowest negative value, to `top` or the highest value, and at least
    /// to 1.
    pub(crate) fn fit(
        values: impl Iterator<Item = f32>,
        top: Option<f32>,
        explicit: Option<(f32, f32)>,
    ) -> Self {
        if let Some((min, max)) = explicit
            && min.is_finite()
            && max.is_finite()
            && min < max
        {
            return Self { min, max };
        }
        let (mut lo, mut hi) = (0.0f32, 0.0f32);
        for v in values.filter(|v| v.is_finite()) {
            lo = lo.min(v);
            hi = hi.max(v);
        }
        let max = top.filter(|t| t.is_finite()).unwrap_or(hi).max(1.0);
        Self {
            min: lo.min(max - 1.0),
            max,
        }
    }

    /// Where `value` falls between the bottom (0) and the top (1), clamped.
    pub(crate) fn ratio(&self, value: f32) -> f32 {
        let span = f64::from(self.max) - f64::from(self.min);
        (((f64::from(value) - f64::from(self.min)) / span) as f32).clamp(0.0, 1.0)
    }
}

/// Series colours, in order; the bar chart's palette since ROADMAP 64.
pub(crate) fn series_color(theme: &Theme, index: usize) -> ThemeColor {
    let c = &theme.colors;
    [c.primary, c.success, c.info, c.warning, c.danger][index % 5]
}

/// The series a chart draws: the labelled entries (points or bars) as a
/// first, unnamed series, then the named series. Categories default to the
/// entries' labels; there are as many as the longest series has values.
pub(crate) fn resolve(
    entries: Vec<(String, f32)>,
    mut categories: Vec<String>,
    named: Vec<ChartSeries>,
) -> (Vec<String>, Vec<ChartSeries>) {
    let mut series = Vec::with_capacity(named.len() + 1);
    if !entries.is_empty() {
        if categories.is_empty() {
            categories = entries.iter().map(|(label, _)| label.clone()).collect();
        }
        series.push(ChartSeries::new("", entries.into_iter().map(|(_, v)| v)));
    }
    series.extend(named);
    let longest = series.iter().map(|s| s.values.len()).max().unwrap_or(0);
    let len = categories.len().max(longest);
    categories.resize(len, String::new());
    (categories, series)
}

fn range(values: &[f32]) -> Option<String> {
    let finite = values.iter().copied().filter(|v| v.is_finite());
    let (lo, hi) = finite.fold(None, |acc: Option<(f32, f32)>, v| {
        Some(acc.map_or((v, v), |(lo, hi)| (lo.min(v), hi.max(v))))
    })?;
    Some(if lo == hi {
        format!("{lo}")
    } else {
        format!("{lo} to {hi}")
    })
}

/// The accessible label: the kind, how much data, and each series' range.
/// `unit` names one category of a single-series chart ("point", "bar").
pub(crate) fn summary(kind: &str, unit: &str, categories: usize, series: &[ChartSeries]) -> String {
    let count =
        |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    match series {
        [] => format!("{kind}, no data"),
        [only] if only.name.is_empty() => {
            let missing = only.values.iter().filter(|v| !v.is_finite()).count();
            let mut text = format!("{kind}, {}", count(categories, unit, &format!("{unit}s")));
            if let Some(range) = range(&only.values) {
                text.push_str(&format!(": {range}"));
            }
            if missing > 0 {
                text.push_str(&format!(" ({missing} missing)"));
            }
            text
        }
        _ => {
            let parts: Vec<String> = series
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let name = if s.name.is_empty() {
                        format!("Series {}", i + 1)
                    } else {
                        s.name.clone()
                    };
                    match range(&s.values) {
                        Some(range) => format!("{name} {range}"),
                        None => format!("{name} no values"),
                    }
                })
                .collect();
            format!(
                "{kind}, {} over {}: {}",
                count(series.len(), "series", "series"),
                count(categories, "category", "categories"),
                parts.join("; ")
            )
        }
    }
}

/// Horizontal plot inset when axis labels are on (ROADMAP 138). The plot and
/// the category row share it, so each label sits under its slot whatever the
/// theme's spacing.
pub(crate) const AXIS_INSET: f32 = 12.0;
/// Width of the value-axis column (ROADMAP 138).
pub(crate) const VALUE_AXIS_WIDTH: f32 = 40.0;
/// Gap between the value axis and the plot (ROADMAP 138).
const AXIS_GAP: f32 = 4.0;
/// Font size of axis labels and legend entries (ROADMAP 138).
const CAPTION_SIZE: f32 = 12.0;

/// Ticks for a value axis (ROADMAP 144): about five steps of 1, 2 or 5
/// times a power of ten, from a multiple of the step at or below
/// `domain.min` to one at or above `domain.max`. Returns the snapped
/// domain and the tick values from the top down. A flat or invalid domain
/// keeps its range and has the one tick `max`.
pub(crate) fn nice_ticks(domain: Domain) -> (Domain, Vec<f32>) {
    let (min, max) = (f64::from(domain.min), f64::from(domain.max));
    if !(min.is_finite() && max.is_finite()) || min >= max {
        return (domain, vec![domain.max]);
    }
    let raw = (max - min) / 5.0;
    let magnitude = 10f64.powf(raw.log10().floor());
    let step = magnitude
        * match raw / magnitude {
            n if n <= 1.0 => 1.0,
            n if n <= 2.0 => 2.0,
            n if n <= 5.0 => 5.0,
            _ => 10.0,
        };
    let (lo, hi) = ((min / step).floor(), (max / step).ceil());
    let steps = hi - lo;
    let snapped = Domain {
        min: (lo * step) as f32,
        max: (hi * step) as f32,
    };
    if !(1.0..=20.0).contains(&steps) || !snapped.min.is_finite() || !snapped.max.is_finite() {
        return (domain, vec![domain.max, domain.min]);
    }
    let ticks = (0..=steps as i64)
        .rev()
        .map(|k| ((lo + k as f64) * step) as f32)
        .collect();
    (snapped, ticks)
}

/// Where each of `ticks` falls from the top of the plot (0) to the
/// bottom (1), for gridlines (ROADMAP 144).
pub(crate) fn tick_fractions(domain: Domain, ticks: &[f32]) -> Vec<f32> {
    if domain.min >= domain.max {
        // A flat range: its one value is drawn mid-height.
        return vec![0.5; ticks.len()];
    }
    ticks.iter().map(|&t| 1.0 - domain.ratio(t)).collect()
}

/// A value for an axis label: at most two decimals, without trailing zeros.
pub(crate) fn axis_value(value: f32) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    // `-0` reads as "0".
    format!("{}", if rounded == 0.0 { 0.0 } else { rounded })
}

/// The text a chart shows around its plot (ROADMAP 138).
pub(crate) struct Decorations {
    /// Value range beside the plot and `x` labels under it.
    pub axis_labels: bool,
    /// Draw `legend` under the plot.
    pub legend: bool,
    /// The value labels from the top of the plot down, one per tick
    /// (ROADMAP 144); empty draws no value labels (an empty chart).
    pub values: Vec<f32>,
    pub x: XLabels,
    pub entries: Vec<LegendEntry>,
}

/// The labels under a plot (ROADMAP 143).
pub(crate) enum XLabels {
    /// One label per equal slot, centred: categories of bars, lines and
    /// areas.
    Slots(Vec<String>),
    /// Evenly spaced numeric ticks from left to right (scatter): the first
    /// at the plot's left edge, the last at its right edge, the others
    /// centred on their tick (ROADMAP 157). Where the ticks are closer than
    /// their text, only the ends are labelled.
    Ticks(Vec<String>),
}

/// One legend entry: a swatch colour (palette index) and a name.
pub(crate) struct LegendEntry {
    pub color: usize,
    pub name: String,
}

fn caption<M: Clone + 'static>(text: String) -> crate::LabelBuilder<M> {
    use crate::style::Styled;
    crate::label_builder::<M>(text)
        .font_size(CAPTION_SIZE)
        .text_color(crate::style::ColorToken::MutedForeground)
        // The canvas' accessible label already summarises the data.
        .decorative()
}

fn swatch<M: Clone + 'static>(color: usize) -> WidgetNode<M> {
    acmeui_widgets::canvas::<M>()
        .size(10.0, 10.0)
        .paint(move |painter, rect, theme| {
            painter.rounded_rect(
                rect,
                2.0,
                acmeui_widgets::painter_bridge::theme_color(series_color(theme, color)),
            );
        })
        .decorative()
        .build()
}

/// Wrap a chart's `plot` canvas with value-axis labels, category labels
/// and a legend (ROADMAP 138). Without decorations the canvas is returned
/// unchanged, so the chart stays a single [`WidgetNode::Canvas`].
pub(crate) fn decorate<M: Clone + 'static>(
    id: &str,
    plot: WidgetNode<M>,
    width: f32,
    height: f32,
    decorations: Decorations,
) -> WidgetNode<M> {
    use crate::style::{Styled, TextAlign};
    use acmeui_layout::Length;
    let Decorations {
        axis_labels,
        legend,
        values,
        x,
        entries,
    } = decorations;
    if !axis_labels && !legend {
        return plot;
    }
    let value_axis = axis_labels && !values.is_empty();
    // The width the value column and its gap take left of the plot.
    let offset = if value_axis {
        VALUE_AXIS_WIDTH + AXIS_GAP
    } else {
        0.0
    };
    let mut chart = crate::column::<M>().key(id).gap(4.0);
    let mut plot_row = crate::row::<M>().gap(AXIS_GAP);
    if value_axis {
        // ROADMAP 144: the plot is inset AXIS_INSET at the top and bottom
        // and the ticks are evenly spaced between, so each label sits
        // centred in a slot `slot` tall whose centre is its tick, whatever
        // the label's own height. Slots never overlap.
        let steps = values.len().saturating_sub(1).max(1) as f32;
        let spacing = ((height - 2.0 * AXIS_INSET) / steps).max(0.0);
        let slot = spacing.min(2.0 * AXIS_INSET);
        // Where the slots are closer than a caption, only the ends are
        // labelled; every tick keeps its gridline.
        let crowded = spacing < CAPTION_SIZE * 1.5;
        let last = values.len() - 1;
        let mut column = crate::column::<M>()
            .w(Length::px(VALUE_AXIS_WIDTH))
            .h(Length::px(height));
        // One value (a flat series) is one label, centred.
        column = if values.len() == 1 {
            column.justify_center()
        } else {
            let edge = AXIS_INSET - slot * 0.5;
            column.justify_between().pt(edge).pb(edge)
        };
        for (i, v) in values.into_iter().enumerate() {
            let mut cell = crate::column::<M>()
                .h(Length::px(slot))
                .flex_shrink(0.0)
                .justify_center();
            if !crowded || i == 0 || i == last {
                cell = cell.child(
                    caption::<M>(axis_value(v))
                        .text_align(TextAlign::Right)
                        .build(),
                );
            }
            column = column.child(cell.build());
        }
        plot_row = plot_row.child(column.build());
    }
    chart = chart.child(plot_row.child(plot).build());
    let row = || {
        crate::row::<M>()
            .w(Length::px(width + offset))
            .pl(offset + AXIS_INSET)
            .pr(AXIS_INSET)
    };
    match x {
        XLabels::Slots(categories) if axis_labels && !categories.is_empty() => {
            let mut slots = row();
            for category in categories {
                slots = slots.child(
                    caption::<M>(category)
                        .text_align(TextAlign::Center)
                        .w(Length::px(0.0))
                        .flex_1()
                        .build(),
                );
            }
            chart = chart.child(slots.build());
        }
        XLabels::Ticks(ticks) if axis_labels && ticks.len() >= 2 => {
            // The end cells are half a step wide and the others a whole
            // step, so each tick falls on its cell's aligned edge or centre.
            let last = ticks.len() - 1;
            let spacing = (width - 2.0 * AXIS_INSET) / last as f32;
            let widest = ticks.iter().map(|t| t.chars().count()).max().unwrap_or(0);
            let crowded = widest as f32 * CAPTION_SIZE * 0.6 + 8.0 > spacing;
            let mut cells = row();
            for (i, tick) in ticks.into_iter().enumerate() {
                let end = i == 0 || i == last;
                let mut cell =
                    crate::column::<M>()
                        .w(Length::px(0.0))
                        .flex_grow(if end { 0.5 } else { 1.0 });
                if end || !crowded {
                    let align = match i {
                        0 => TextAlign::Left,
                        _ if i == last => TextAlign::Right,
                        _ => TextAlign::Center,
                    };
                    cell = cell.child(caption::<M>(tick).text_align(align).build());
                }
                cells = cells.child(cell.build());
            }
            chart = chart.child(cells.build());
        }
        _ => {}
    }
    if legend && !entries.is_empty() {
        let mut row = crate::row::<M>().gap(12.0).flex_wrap();
        if axis_labels {
            row = row.pl(offset);
        }
        for entry in entries {
            row = row.child(
                crate::row::<M>()
                    .gap(4.0)
                    .items_center()
                    .child(swatch::<M>(entry.color))
                    .child(caption::<M>(entry.name).build())
                    .build(),
            );
        }
        chart = chart.child(row.build());
    }
    chart.build()
}

/// Legend entries for named series: "Series N" for an unnamed one.
pub(crate) fn series_legend(series: &[ChartSeries]) -> Vec<LegendEntry> {
    series
        .iter()
        .enumerate()
        .map(|(i, s)| LegendEntry {
            color: i,
            name: if s.name.is_empty() {
                format!("Series {}", i + 1)
            } else {
                s.name.clone()
            },
        })
        .collect()
}
