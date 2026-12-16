//! ROADMAP 230: on every Gallery page, a row that sets a button beside a
//! label centres them, so the label sits on the button's centre line.
use super::*;

/// The keys or first texts of the rows that hold a button and a label as
/// direct children but do not centre them.
fn uncentred(widget: &WidgetNode<GalleryMessage>, found: &mut Vec<String>) {
    if let WidgetNode::Row(row) = widget {
        let has = |f: fn(&WidgetNode<GalleryMessage>) -> bool| row.children.iter().any(f);
        if has(|c| matches!(c, WidgetNode::Button(_)))
            && has(|c| matches!(c, WidgetNode::Label(_)))
            && row.style.align_items != Some(acmeui_ui::AlignItems::Center)
        {
            let name = row.children.iter().find_map(|c| match c {
                WidgetNode::Label(l) => Some(l.text.clone()),
                _ => None,
            });
            let button = row.children.iter().find_map(|c| match c {
                WidgetNode::Button(b) => Some(b.key.as_str().to_owned()),
                _ => None,
            });
            found.push(format!("{:?} label {name:?} button {button:?}", row.key));
        }
    }
    for child in widget.children() {
        uncentred(child, found);
    }
}

#[test]
fn rows_centre_a_button_beside_a_label() {
    let mut found = Vec::new();
    for category in 0..CATEGORIES.len() {
        let mut g = Gallery::new();
        g.selected_category = category;
        let page = g.render_page();
        let mut here = Vec::new();
        uncentred(&page, &mut here);
        found.extend(here.into_iter().map(|r| format!("{category}: {r}")));
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
