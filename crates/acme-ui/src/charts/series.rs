//! Data shared by the line and bar charts (ROADMAP 134): named series over
//! categories, the value domain, the series palette and the accessible
//! summary.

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
