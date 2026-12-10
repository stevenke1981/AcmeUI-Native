//! Cross-crate regression. The chart feature and the AccessKit exporter are
//! built together by the headless verification command in REPORT.md.
use acme_accessibility::build_tree_update;
use acme_ui::charts::{DonutSlice, PieSlice, donut_chart, pie_chart};

#[test]
fn decorative_chart_marks_leave_exact_legend_names() {
    let ink = acme_theme::Theme::dark().colors.info;
    for chart in [
        pie_chart::<()>("p")
            .slice(PieSlice::new("茶", 1., ink))
            .build(),
        donut_chart::<()>("d")
            .slice(DonutSlice::new("茶", 1., ink))
            .build(),
    ] {
        let update = build_tree_update(&chart, &Default::default(), None, None);
        let names: Vec<_> = update.nodes.iter().filter_map(|(_, n)| n.label()).collect();
        assert_eq!(names.iter().filter(|n| **n == "茶 — 1 (100%)").count(), 1);
        assert!(
            !names.iter().any(|n| n.contains(['■', '█', '░'])),
            "{names:?}"
        );
    }
}
