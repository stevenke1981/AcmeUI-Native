//! Chart components. Implementation maturity differs per chart; all are
//! non-interactive (v1).
//!
//! **Painted** (draw real marks from data through [`WidgetNode::Canvas`]):
//! `bar_chart`, `gauge`, `line_chart`, `sparkline`.
//!
//! **Text-marker** (data-driven, but composed from Row/Column/Label/Card
//! widgets using text markers and block characters rather than painted
//! marks): `area_chart`, `donut_chart`, `pie_chart`, `scatter_chart`.
//!
//! **Placeholder stubs** (take only a title and render a card with that
//! title; no data, no marks): `box_plot`, `bubble_chart`, `candlestick_chart`,
//! `funnel_chart`, `heatmap`, `histogram`, `parallel_coordinates`,
//! `radar_chart`, `radial_bar`, `timeline_chart`, `treemap`, `waterfall`.
//! Each text-marker and stub module's documentation begins with `Placeholder:`, which is
//! enforced by `tests/source_guards.rs`.
//!
//! [`WidgetNode::Canvas`]: crate::WidgetNode::Canvas

pub mod area_chart;
pub mod bar_chart;
pub mod box_plot;
pub mod bubble_chart;
pub mod candlestick_chart;
pub mod donut_chart;
pub mod funnel_chart;
pub mod gauge;
pub mod heatmap;
pub mod histogram;
pub mod line_chart;
pub mod parallel_coordinates;
pub mod pie_chart;
pub mod radar_chart;
pub mod radial_bar;
pub mod scatter_chart;
mod slice_markers;
pub mod sparkline;
pub mod timeline_chart;
pub mod treemap;
pub mod waterfall;

pub use area_chart::*;
pub use bar_chart::*;
pub use box_plot::*;
pub use bubble_chart::*;
pub use candlestick_chart::*;
pub use donut_chart::*;
pub use funnel_chart::*;
pub use gauge::*;
pub use heatmap::*;
pub use histogram::*;
pub use line_chart::*;
pub use parallel_coordinates::*;
pub use pie_chart::*;
pub use radar_chart::*;
pub use radial_bar::*;
pub use scatter_chart::*;
pub use sparkline::*;
pub use timeline_chart::*;
pub use treemap::*;
pub use waterfall::*;

#[cfg(test)]
mod contrast_tests;

#[cfg(test)]
mod fidelity_tests;
