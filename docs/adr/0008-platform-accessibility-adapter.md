# ADR 0008: Platform accessibility adapter in the runtime

2026-12-14. Accepted for ROADMAP 092 (checklist A3).

`acme-accessibility` builds AccessKit trees and routes `ActionRequest`s, but no
window exposed them: assistive technology saw an empty window.

Decision:

- `acme-platform` owns the adapter (`accesskit_winit` 0.29, which matches winit
  0.30 and accesskit 0.21), privately. Default features are off, so winit's
  own feature choice stays with the workspace. Windows UI Automation and macOS
  NSAccessibility are always built. Since ROADMAP 095, the `accesskit_unix` and
  `async-io` features build the AT-SPI adapter on Linux and the BSDs; its zbus
  stack is a dependency only on those targets. Other targets get AccessKit's
  no-op adapter.
- Opt in with `Application::accessibility_enabled`. Then each window is created
  hidden, given its adapter and shown (AccessKit requires the adapter before
  first show). Apps that do not opt in keep the old window creation path.
- The adapter calls back on platform threads. Requests travel through the event
  loop proxy (the user event becomes a private enum of wake and AccessKit
  events) and reach `Application::accessibility_action` on the UI thread in
  arrival order. Every window event goes to the adapter before the application.
- The runtime asks `Application::accessibility_tree` for a full tree when
  assistive technology first asks and after every presented frame while it is
  active. Applications lay out in logical pixels; the runtime multiplies the
  root's transform by the window scale factor so platforms get physical pixels.
- Public types: only the platform-neutral `accesskit::TreeUpdate` and
  `accesskit::ActionRequest`, which `acme-accessibility` already exposes.
  `accesskit_winit` and winit types stay private.

The original Gallery opts in. Its Click/Activate handler moves keyboard focus to
the target and uses the Enter path, because its tree reports unscrolled layout
bounds and a synthesised pointer press could hit another control.

Screen-reader acceptance (Narrator, NVDA, VoiceOver, Orca) stays a manual sign-off.
