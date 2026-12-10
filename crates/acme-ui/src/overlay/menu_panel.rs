//! Shared lowering for the two menu builders. Child panels reuse their parent's skin.
use acme_core::WidgetKey;
use acme_widgets::{style::Styled, *};

#[derive(Clone, Copy)]
pub(super) enum MenuStyle {
    Context { floating: bool },
    Dropdown,
}

impl MenuStyle {
    pub(super) fn panel<M: Clone>(
        self,
        prefix: &str,
        items: &[MenuItem<M>],
        open: Option<&WidgetKey>,
    ) -> CardBuilder<M> {
        let mut panel = card().variant(CardVariant::Outlined);
        let rows = items.iter().enumerate().map(|(index, item)| {
            if item.separator {
                return separator();
            }
            let key = if item.key.as_str().is_empty() {
                format!("{prefix}_item_{index}")
            } else {
                format!("{prefix}_{}", item.key.as_str())
            };
            let row = match self {
                Self::Dropdown => {
                    let b = button(key.as_str(), &item.label)
                        .variant(ButtonVariant::Ghost)
                        .disabled(item.disabled);
                    match item.activate() {
                        Some(msg) => b.on_click(msg.clone()),
                        None => b.into(),
                    }
                }
                Self::Context { floating } => match item.activate() {
                    Some(msg) => button(key.as_str(), &item.label).on_click(msg.clone()),
                    None => {
                        let mut l = label_builder(&item.label);
                        if floating && item.disabled {
                            l = l.text_color(style::ColorToken::MutedForeground);
                        }
                        l.build()
                    }
                },
            };
            if item.children.is_empty() {
                return row;
            }
            let mut submenu = Popover::submenu(format!("{key}_submenu"), row);
            if open == Some(&item.key) && !item.disabled {
                submenu = submenu
                    .content(self.panel(&key, &item.children, None).build())
                    .open(true);
            }
            submenu.build()
        });
        match self {
            Self::Context { floating } => {
                panel = panel.key(format!("{prefix}_dropdown"));
                if floating {
                    panel = panel
                        .padding(6.)
                        .gap(3.)
                        .min_w(acme_layout::Length::px(150.));
                }
                for row in rows {
                    panel = panel.child(row);
                }
                panel
            }
            Self::Dropdown => {
                let mut col = column().gap(2.);
                for row in rows {
                    col = col.child(row);
                }
                panel.child(col.build()).padding(4.)
            }
        }
    }
}
