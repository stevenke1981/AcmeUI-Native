//! KbdCombo — keyboard shortcut combination display (e.g. Ctrl+Shift+P).
//! Absorbs gpui-component's keyboard shortcut display strength.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// Builder for a keyboard shortcut combination.
pub struct KbdComboBuilder<M> {
    pub id: WidgetKey,
    pub keys: Vec<String>,
    _phantom: std::marker::PhantomData<M>,
}

/// Create a keyboard combo builder.
pub fn kbd_combo<M: Clone + 'static>(keys: Vec<impl Into<String>>) -> KbdComboBuilder<M> {
    KbdComboBuilder {
        id: WidgetKey::from("kbd_combo"),
        keys: keys.into_iter().map(Into::into).collect(),
        _phantom: std::marker::PhantomData,
    }
}

impl<M: Clone + 'static> KbdComboBuilder<M> {
    pub fn key(mut self, key: impl Into<WidgetKey>) -> Self {
        self.id = key.into();
        self
    }
}

impl<M: Clone + 'static> From<KbdComboBuilder<M>> for WidgetNode<M> {
    fn from(b: KbdComboBuilder<M>) -> Self {
        // ROADMAP 173: each key is a `kbd` box joined by "+"; they were
        // "[Ctrl]" text with brackets standing in for the box.
        use crate::style::Styled;
        let mut row = crate::row::<M>()
            .key(b.id)
            .gap(4.0)
            .padding(2.0)
            .items_center();
        for (i, key) in b.keys.iter().enumerate() {
            if i > 0 {
                row = row.child(crate::label("+"));
            }
            row = row.child(crate::foundations::kbd::kbd::<M>(key.clone()).build());
        }
        row.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum Msg {}

    #[test]
    fn kbd_combo_produces_row() {
        let node: WidgetNode<Msg> = kbd_combo(vec!["Ctrl", "C"]).into();
        assert!(matches!(node, WidgetNode::Row(_)));
    }

    #[test]
    fn kbd_combo_child_count() {
        let node: WidgetNode<Msg> = kbd_combo(vec!["Ctrl", "Shift", "P"]).into();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row");
        };
        // 3 keys + 2 separators = 5
        assert_eq!(r.children.len(), 5);
    }

    #[test]
    fn kbd_combo_single_key() {
        let node: WidgetNode<Msg> = kbd_combo(vec!["Esc"]).into();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row");
        };
        assert_eq!(r.children.len(), 1);
    }

    /// ROADMAP 173: each key is a `kbd` box, with no bracket text.
    #[test]
    fn kbd_combo_keys_are_boxes_without_brackets() {
        let node: WidgetNode<Msg> = kbd_combo(vec!["Ctrl", "P"]).into();
        let WidgetNode::Row(r) = &node else {
            panic!("expected Row");
        };
        let keys: Vec<_> = r
            .children
            .iter()
            .filter_map(|c| match c {
                WidgetNode::Card(k) => match &k.children[0] {
                    WidgetNode::Label(l) => Some(l.text.as_str()),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        assert_eq!(keys, ["Ctrl", "P"]);
        assert!(matches!(&r.children[1], WidgetNode::Label(l) if l.text == "+"));
    }
}
