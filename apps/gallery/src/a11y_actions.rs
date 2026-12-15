//! Assistive-technology requests from the platform adapter (ROADMAP 092).
//!
//! Click and Activate move keyboard focus to the target and then use the
//! Enter activation path. The accessibility tree reports unscrolled layout
//! bounds, so a synthesised pointer press could land on another control.

use super::*;
use acmeui_accessibility::AccessibilityAction;

impl Gallery {
    /// Handle one request on the UI thread. Returns `true` to redraw.
    pub(crate) fn handle_accessibility_request(
        &mut self,
        window: WindowId,
        request: &accesskit::ActionRequest,
    ) -> bool {
        let Some(action) = AccessibilityAction::from_request(request) else {
            return false;
        };
        match action {
            AccessibilityAction::Focus(node) => self.focus_node(node),
            AccessibilityAction::Click(node) | AccessibilityAction::Activate(node) => {
                if !self.focus_node(node) {
                    tracing::warn!(
                        ?node,
                        "accessibility activation of a node without a control"
                    );
                    return false;
                }
                let enter = |pressed| PlatformEvent::Key {
                    window,
                    key: PlatformKey::Enter,
                    pressed,
                    shift: false,
                    ctrl: false,
                    alt: false,
                    meta: false,
                    repeat: false,
                    text: None,
                    character: None,
                };
                self.event(enter(true));
                self.event(enter(false));
                true
            }
            AccessibilityAction::ScrollIntoView(_) | AccessibilityAction::SetValue(..) => self
                .accessibility
                .handle_request(request)
                .into_iter()
                .fold(false, |changed, event| self.event(event) || changed),
            // Tree rows are synthetic regions without accessibility nodes.
            AccessibilityAction::Expand(_) | AccessibilityAction::Collapse(_) => false,
        }
    }

    /// Move keyboard focus to the control whose hit region carries `node`.
    fn focus_node(&mut self, node: NodeId) -> bool {
        let Some(index) = self
            .button_info
            .iter()
            .position(|region| region.node == node)
        else {
            return false;
        };
        self.focused = index;
        self.focused_target = Some(FocusTarget::of(&self.button_info[index]));
        self.accessibility.focus_widget(node);
        true
    }
}
