use acmeui_widgets::{MenuItem, WidgetKey};

/// A platform-independent navigation operation in the currently visible menu level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuIntent {
    Next,
    Previous,
    First,
    Last,
    OpenSubmenu,
    CloseSubmenu,
}

/// Host-owned menu state. Item keys must be unique among siblings. A child
/// may reuse a top-level key. An empty focus paints no keyboard indicator.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenuFocus {
    /// The item in the active panel, or none before keyboard navigation.
    pub item: Option<WidgetKey>,
    /// The top-level parent of the open child panel.
    pub submenu: Option<WidgetKey>,
}

fn enabled<M>(item: &MenuItem<M>) -> bool {
    !item.disabled && !item.separator
}

/// Read-only view shared by both skins. A closed or vanished panel has no actions.
pub(super) struct MenuLevel<'a, M> {
    items: &'a [MenuItem<M>],
    parent: Option<&'a WidgetKey>,
}

impl<'a, M: Clone> MenuLevel<'a, M> {
    pub(super) fn new(open: bool, items: &'a [MenuItem<M>], submenu: Option<&WidgetKey>) -> Self {
        let items = if open { items } else { &[] };
        let parent = submenu.and_then(|key| {
            items
                .iter()
                .find(|i| i.key == *key && enabled(i) && !i.children.is_empty())
        });
        Self {
            items: match (submenu, parent) {
                (None, _) => items,
                (_, Some(item)) => &item.children,
                _ => &[],
            },
            parent: parent.map(|p| &p.key),
        }
    }

    fn index(&self, current: Option<&WidgetKey>) -> Option<usize> {
        let key = current?;
        self.items.iter().position(|i| &i.key == key && enabled(i))
    }

    pub(super) fn activate(&self, current: Option<&WidgetKey>) -> Option<M> {
        self.items[self.index(current)?].activate().cloned()
    }

    pub(super) fn navigate(&self, current: Option<&WidgetKey>, intent: MenuIntent) -> MenuFocus {
        use MenuIntent::*;
        let items = self.items;
        let index = self.index(current);
        let current = index.map(|i| &items[i]);
        let first = |slice: &'a [MenuItem<M>]| slice.iter().find(|i| enabled(i));
        let last = |slice: &'a [MenuItem<M>]| slice.iter().rfind(|i| enabled(i));
        let item = match intent {
            First => first(items),
            Last => last(items),
            Next => index
                .and_then(|i| first(&items[i + 1..]))
                .or_else(|| first(items)),
            Previous => index
                .and_then(|i| last(&items[..i]))
                .or_else(|| last(items)),
            OpenSubmenu => {
                if self.parent.is_none()
                    && let Some(parent) = current.filter(|i| !i.children.is_empty())
                {
                    return MenuFocus {
                        submenu: Some(parent.key.clone()),
                        item: first(&parent.children).map(|i| i.key.clone()),
                    };
                }
                current
            }
            CloseSubmenu if self.parent.is_some() => {
                return MenuFocus {
                    submenu: None,
                    item: self.parent.cloned(),
                };
            }
            CloseSubmenu => current,
        };
        MenuFocus {
            submenu: self.parent.cloned(),
            item: item.map(|i| i.key.clone()),
        }
    }
}
