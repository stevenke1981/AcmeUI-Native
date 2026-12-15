//! ROADMAP 206: the Charts page's line chart names both of its series.
use super::*;

fn find<'a>(
    node: &'a WidgetNode<GalleryMessage>,
    key: &str,
) -> Option<&'a WidgetNode<GalleryMessage>> {
    if node.key().is_some_and(|k| k.as_str() == key) {
        return Some(node);
    }
    node.children().iter().find_map(|child| find(child, key))
}

fn texts(node: &WidgetNode<GalleryMessage>, out: &mut Vec<String>) {
    if let WidgetNode::Label(l) = node {
        out.push(l.text.clone());
    }
    for child in node.children() {
        texts(child, out);
    }
}

#[test]
fn the_line_chart_legend_names_actual_and_target() {
    let mut g = Gallery::new();
    g.selected_category = 6;
    let page = g.description();
    let chart = find(&page, "demo_line").expect("the line chart");
    let mut labels = Vec::new();
    texts(chart, &mut labels);
    for name in ["Actual", "Target"] {
        assert!(labels.iter().any(|t| t == name), "{name} in {labels:?}");
    }
    assert!(
        !labels.iter().any(|t| t.starts_with("Series ")),
        "{labels:?}"
    );
}
