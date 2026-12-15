//! Modal component — a centered dialog overlay that blocks interaction
//! with the underlying content.
//!
//! Renders as a dialog container with header (title + close), body,
//! and optional footer actions.
//!
//! Distinct from ConfirmDialog: Modal is a general-purpose dialog container
//! with more flexible content layout.

use crate::WidgetNode;
use acmeui_core::WidgetKey;

/// Builder for a modal dialog.
pub struct ModalBuilder<M> {
    pub id: WidgetKey,
    pub title: String,
    pub children: Vec<WidgetNode<M>>,
    pub footer_actions: Vec<WidgetNode<M>>,
    pub width: f32,
    pub closable: bool,
    pub backdrop: bool,
    pub open: bool,
    pub on_close: Option<M>,
    on_backdrop_click: Option<M>,
}

/// Create a modal dialog builder.
pub fn modal<M: Clone + 'static>(
    id: impl Into<WidgetKey>,
    title: impl Into<String>,
) -> ModalBuilder<M> {
    ModalBuilder {
        id: id.into(),
        title: title.into(),
        children: vec![],
        footer_actions: vec![],
        width: 480.0,
        closable: true,
        backdrop: true,
        open: false,
        on_close: None,
        on_backdrop_click: None,
    }
}

impl<M: Clone + 'static> ModalBuilder<M> {
    /// Add body content to the modal.
    pub fn child(mut self, child: impl Into<WidgetNode<M>>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Add a footer action button.
    pub fn action(mut self, child: impl Into<WidgetNode<M>>) -> Self {
        self.footer_actions.push(child.into());
        self
    }

    /// Set the modal width in pixels.
    pub fn width(mut self, value: f32) -> Self {
        self.width = value;
        self
    }

    /// Show/hide the close button in the header.
    pub fn closable(mut self, value: bool) -> Self {
        self.closable = value;
        self
    }

    /// Enable/disable the backdrop. Maps to the dialog's `modal` flag: with a
    /// backdrop, an open modal paints a themed full-viewport backdrop scrim
    /// behind the dialog panel in `acmeui_widgets::painter_bridge` (using the
    /// explicit viewport in `paint_widget_tree_with_viewport` or falling back to
    /// the root node's snapshot rect) and blocks pointer input to the content
    /// beneath it.
    ///
    /// By default the scrim absorbs clicks. Use [`Self::on_backdrop_click`] to
    /// request dismissal. Custom app renderers outside `painter_bridge` control their
    /// own scrims. `backdrop(false)` omits both the visual and hit-blocking
    /// scrim and stops the accessibility tree from marking the dialog as modal.
    pub fn backdrop(mut self, value: bool) -> Self {
        self.backdrop = value;
        self
    }

    /// Open or close the modal. A closed modal paints nothing and registers
    /// no hit regions.
    ///
    /// Limit: a closed modal still occupies its layout box and is still
    /// exported to the accessibility tree. Until that is fixed, add the modal
    /// to the tree only while it is open.
    pub fn open(mut self, value: bool) -> Self {
        self.open = value;
        self
    }

    /// Set the message dispatched when the modal is dismissed.
    pub fn on_close(mut self, msg: M) -> Self {
        self.on_close = Some(msg);
        self
    }

    /// Dispatch `msg` for a primary click on the scrim outside an open modal.
    /// Requires [`Self::backdrop`]. The host controls the open state.
    pub fn on_backdrop_click(mut self, msg: M) -> Self {
        self.on_backdrop_click = Some(msg);
        self
    }

    /// Build the modal widget.
    pub fn build(self) -> WidgetNode<M> {
        // ROADMAP 194: the content is inset from the dialog panel; the
        // dialog adds no padding, so it sat against the panel's edges.
        let mut body = crate::column::<M>().gap(16.0).padding(super::DIALOG_INSET);

        // Header row: title + optional close control
        // Title row keeps stable key so body/title identity is preserved when close is toggled
        let title_row = crate::row::<M>()
            .key(format!("{}_title_row", self.id.as_str()))
            .child(crate::label_builder(&self.title).font_size(20.0).build());

        // Close control: instance-keyed Button when closable + on_close, passive Label otherwise
        // ROADMAP 195: the close control sits at the header's far end; it
        // sat right after the title.
        use crate::style::Styled;
        let mut header = crate::row::<M>().justify_between().child(title_row.build());
        if self.closable {
            let close_key = format!("{}_close", self.id.as_str());
            let close = if let Some(message) = self.on_close {
                crate::button(close_key.as_str(), "")
                    .leading_icon(acmeui_widgets::IconName::Close)
                    .with_accessible_name("Close")
                    .on_click(message)
            } else {
                crate::foundations::icon::icon::<M>(acmeui_widgets::IconName::Close).build()
            };
            header = header.child(close);
        }

        body = body.child(header.build());

        // Body content - keyed so it retains identity when header changes
        let mut body_col = crate::column::<M>()
            .key(format!("{}_body", self.id.as_str()))
            .gap(8.0);
        for child in self.children {
            body_col = body_col.child(child);
        }
        body = body.child(body_col.build());

        // Footer actions - keyed so they retain identity
        if !self.footer_actions.is_empty() {
            let mut footer = crate::row::<M>()
                .key(format!("{}_footer", self.id.as_str()))
                .gap(8.0);
            for action in self.footer_actions {
                footer = footer.child(action);
            }
            body = body.child(footer.build());
        }

        let content = body.build();

        let dialog = crate::dialog::<M>(self.id.clone(), content)
            .title(self.title)
            .open(self.open)
            .modal(self.backdrop)
            .width(self.width)
            .build();
        if self.open
            && self.backdrop
            && let Some(msg) = self.on_backdrop_click
        {
            acmeui_widgets::dismissible_backdrop(
                format!("{}_backdrop", self.id.as_str()),
                dialog,
                msg,
            )
        } else {
            dialog
        }
    }
}

impl<M: Clone + 'static> From<ModalBuilder<M>> for WidgetNode<M> {
    fn from(b: ModalBuilder<M>) -> Self {
        b.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acmeui_core::NodeId;
    use acmeui_layout::{LayoutEngine, WidgetLayoutContext};

    fn test_context() -> WidgetLayoutContext {
        WidgetLayoutContext {
            body_font_size: 16.0,
            body_line_height: 22.0,
            label_font_size: 14.0,
            control_height: 32.0,
            scale_factor: 1.0,
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    enum TestMsg {}

    #[test]
    fn open_modal_has_non_zero_layout_rect() {
        let node: WidgetNode<TestMsg> = modal("m", "Dialog Title").open(true).build();
        let ctx = test_context();
        let layout = node.to_layout_with_context(NodeId::new(1), &ctx);
        let snapshot = LayoutEngine::new()
            .compute(&layout, (800.0, 600.0))
            .unwrap();
        let rect = snapshot.get(NodeId::new(1)).unwrap();
        assert!(
            rect.width > 0.0,
            "modal width should be > 0 (dialog default 480px)"
        );
    }

    #[test]
    fn modal_with_content_and_actions() {
        let node: WidgetNode<TestMsg> = modal("m", "Confirm")
            .child(crate::label::<TestMsg>("Are you sure?"))
            .action(crate::label::<TestMsg>("OK"))
            .action(crate::label::<TestMsg>("Cancel"))
            .build();
        let WidgetNode::Dialog(d) = &node else {
            panic!("expected Dialog")
        };
        // Dialog content is a column inside
        assert_eq!(d.title, "Confirm");
    }

    #[test]
    fn modal_builder_defaults() {
        let m = modal::<TestMsg>("m", "Defaults");
        assert_eq!(m.title, "Defaults");
        assert!((m.width - 480.0).abs() < f32::EPSILON);
        assert!(m.closable);
        assert!(m.backdrop);
        assert!(!m.open);
        assert!(m.children.is_empty());
    }

    #[test]
    fn modal_on_close_default_none() {
        let m = modal::<TestMsg>("m", "Test");
        assert!(m.on_close.is_none());
    }

    #[test]
    fn modal_width_configurable() {
        let m = modal::<TestMsg>("m", "Wide").width(640.0);
        assert!((m.width - 640.0).abs() < f32::EPSILON);
    }
}

#[cfg(test)]
#[path = "modal_tests.rs"]
mod conversion_tests;
