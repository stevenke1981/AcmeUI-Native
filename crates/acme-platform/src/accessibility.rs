//! Platform accessibility adapter for runtime windows: Windows UI Automation
//! and macOS NSAccessibility through `accesskit_winit`. Other targets get
//! AccessKit's no-op adapter (the Linux AT-SPI adapter is not enabled).
//!
//! Nothing here is public. Applications see only the platform-neutral
//! `accesskit` tree and request types, through [`Application`].

use crate::{Application, WindowId};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::window::Window;

/// Event-loop user events.
#[derive(Debug)]
pub(crate) enum UserEvent {
    /// A [`Waker`](crate::Waker) wake.
    Wake,
    /// A request from the accessibility adapter of one window. Adapters call
    /// from platform threads; the proxy delivers each request on the UI
    /// thread in arrival order.
    AccessKit(accesskit_winit::Event),
}

impl From<accesskit_winit::Event> for UserEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self::AccessKit(event)
    }
}

/// The adapter of one window and whether assistive technology is listening.
pub(crate) struct WindowAccessibility {
    adapter: accesskit_winit::Adapter,
    active: bool,
    /// Root of the last full tree, for updates that omit `tree`.
    root: Option<accesskit::NodeId>,
}

impl WindowAccessibility {
    /// Create the adapter. It must exist before `window` is first shown.
    pub(crate) fn new(
        event_loop: &ActiveEventLoop,
        window: &Window,
        proxy: EventLoopProxy<UserEvent>,
    ) -> Self {
        Self {
            adapter: accesskit_winit::Adapter::with_event_loop_proxy(event_loop, window, proxy),
            active: false,
            root: None,
        }
    }

    /// Forward a window event; the adapter tracks focus and bounds from it.
    pub(crate) fn process_event(&mut self, window: &Window, event: &winit::event::WindowEvent) {
        self.adapter.process_event(window, event);
    }

    /// Send the application's current tree while assistive technology is
    /// active. Called after each presented frame. `scale` is the window's
    /// scale factor: applications lay out in logical pixels, platform
    /// adapters expect physical ones. Returns whether a tree was sent.
    pub(crate) fn push_tree(
        &mut self,
        app: &mut dyn Application,
        window: WindowId,
        scale: f64,
    ) -> bool {
        if !self.active {
            return false;
        }
        let Some(mut tree) = app.accessibility_tree(window) else {
            return false;
        };
        self.root = scale_root(&mut tree, self.root, scale);
        self.adapter.update_if_active(|| tree);
        true
    }

    /// Handle one adapter event on the UI thread. Returns `true` when the
    /// window should redraw.
    pub(crate) fn handle(
        &mut self,
        app: &mut dyn Application,
        window: WindowId,
        scale: f64,
        event: accesskit_winit::WindowEvent,
    ) -> bool {
        match apply_event(&mut self.active, app, window, event) {
            // An application may build its tree only once assistive
            // technology asks: redraw so the next frame sends it.
            Outcome::SendTree => !self.push_tree(app, window, scale),
            Outcome::Redraw(redraw) => redraw,
        }
    }
}

/// Map the tree from logical to physical pixels: the root's transform is
/// multiplied by `scale`, after any transform the application set on it.
/// Returns the root used, so an update without `tree` reuses the last one.
fn scale_root(
    tree: &mut accesskit::TreeUpdate,
    last_root: Option<accesskit::NodeId>,
    scale: f64,
) -> Option<accesskit::NodeId> {
    let root = tree.tree.as_ref().map(|t| t.root).or(last_root)?;
    if let Some((_, node)) = tree.nodes.iter_mut().find(|(id, _)| *id == root) {
        let scale = accesskit::Affine::scale(if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        });
        let transform = match node.transform() {
            Some(existing) => scale * *existing,
            None => scale,
        };
        if transform == accesskit::Affine::IDENTITY {
            node.clear_transform();
        } else {
            node.set_transform(transform);
        }
    }
    Some(root)
}

#[derive(Debug, PartialEq)]
enum Outcome {
    SendTree,
    Redraw(bool),
}

/// The adapter-independent part of [`WindowAccessibility::handle`].
fn apply_event(
    active: &mut bool,
    app: &mut dyn Application,
    window: WindowId,
    event: accesskit_winit::WindowEvent,
) -> Outcome {
    match event {
        accesskit_winit::WindowEvent::InitialTreeRequested => {
            *active = true;
            Outcome::SendTree
        }
        accesskit_winit::WindowEvent::ActionRequested(request) => {
            Outcome::Redraw(app.accessibility_action(window, request))
        }
        accesskit_winit::WindowEvent::AccessibilityDeactivated => {
            *active = false;
            Outcome::Redraw(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FrameContext;
    use accesskit::{Action, ActionRequest, Node, NodeId, Role, Tree, TreeUpdate};
    use accesskit_winit::WindowEvent as AkEvent;
    use acmeui_core::Scene;

    #[derive(Default)]
    struct App {
        trees: usize,
        actions: Vec<(WindowId, ActionRequest)>,
    }

    impl Application for App {
        fn accessibility_tree(&mut self, _window: WindowId) -> Option<TreeUpdate> {
            self.trees += 1;
            Some(TreeUpdate {
                nodes: vec![(NodeId(1), Node::new(Role::Window))],
                tree: Some(Tree::new(NodeId(1))),
                focus: NodeId(1),
            })
        }
        fn accessibility_action(&mut self, window: WindowId, request: ActionRequest) -> bool {
            self.actions.push((window, request));
            true
        }
        fn frame(&mut self, _context: FrameContext) -> Scene {
            Scene::new()
        }
    }

    fn click(target: u64) -> ActionRequest {
        ActionRequest {
            action: Action::Click,
            target: NodeId(target),
            data: None,
        }
    }

    #[test]
    fn the_initial_tree_request_activates_and_deactivation_stops_updates() {
        let mut app = App::default();
        let mut active = false;
        let window = WindowId(3);
        let outcome = apply_event(&mut active, &mut app, window, AkEvent::InitialTreeRequested);
        assert_eq!(outcome, Outcome::SendTree);
        assert!(active);
        let outcome = apply_event(
            &mut active,
            &mut app,
            window,
            AkEvent::AccessibilityDeactivated,
        );
        assert_eq!(outcome, Outcome::Redraw(false));
        assert!(!active);
        assert!(app.actions.is_empty());
    }

    #[test]
    fn action_requests_reach_the_application_in_order_for_their_window() {
        let mut app = App::default();
        let mut active = true;
        for (window, target) in [(WindowId(1), 10), (WindowId(2), 20), (WindowId(1), 11)] {
            let outcome = apply_event(
                &mut active,
                &mut app,
                window,
                AkEvent::ActionRequested(click(target)),
            );
            assert_eq!(outcome, Outcome::Redraw(true));
        }
        let seen: Vec<_> = app
            .actions
            .iter()
            .map(|(window, request)| (window.0, request.target.0))
            .collect();
        assert_eq!(seen, [(1, 10), (2, 20), (1, 11)]);
        assert!(active, "an action does not change activation");
        assert_eq!(
            app.trees, 0,
            "trees are pushed after frames, not per action"
        );
    }

    #[test]
    fn the_root_is_scaled_to_physical_pixels_once_per_tree() {
        use accesskit::{Affine, Point};
        let tree = |transform: Option<Affine>, with_tree: bool| {
            let mut root = Node::new(Role::Window);
            if let Some(t) = transform {
                root.set_transform(t);
            }
            TreeUpdate {
                nodes: vec![(NodeId(1), root), (NodeId(2), Node::new(Role::Button))],
                tree: with_tree.then(|| Tree::new(NodeId(1))),
                focus: NodeId(1),
            }
        };
        let root_transform = |t: &TreeUpdate| t.nodes[0].1.transform().copied();

        let mut update = tree(None, true);
        assert_eq!(scale_root(&mut update, None, 1.5), Some(NodeId(1)));
        assert_eq!(root_transform(&update), Some(Affine::scale(1.5)));
        assert_eq!(
            update.nodes[1].1.transform(),
            None,
            "only the root is scaled"
        );

        // The application's own root transform is applied first.
        let mut update = tree(Some(Affine::translate((10.0, 0.0))), true);
        scale_root(&mut update, None, 2.0);
        let t = root_transform(&update).unwrap();
        assert_eq!(t * Point::new(0.0, 5.0), Point::new(20.0, 10.0));

        // An update without `tree` reuses the last root; scale 1 adds nothing.
        let mut update = tree(None, false);
        assert_eq!(
            scale_root(&mut update, Some(NodeId(1)), 1.0),
            Some(NodeId(1))
        );
        assert_eq!(root_transform(&update), None);
        let mut update = tree(None, false);
        assert_eq!(scale_root(&mut update, None, 2.0), None);
        assert_eq!(root_transform(&update), None);

        // A non-finite or non-positive scale is treated as 1.
        let mut update = tree(None, true);
        scale_root(&mut update, None, f64::NAN);
        assert_eq!(root_transform(&update), None);
    }

    #[test]
    fn user_events_wrap_adapter_events() {
        let window_id = winit::window::WindowId::dummy();
        let event: UserEvent = accesskit_winit::Event {
            window_id,
            window_event: AkEvent::InitialTreeRequested,
        }
        .into();
        assert!(matches!(
            event,
            UserEvent::AccessKit(accesskit_winit::Event {
                window_event: AkEvent::InitialTreeRequested,
                ..
            })
        ));
    }
}
