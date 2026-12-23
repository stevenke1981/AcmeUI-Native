# ADR 0009: Host-driven layout reuse and visibility

2026-12-23. Accepted for ROADMAP 236; the owner asked for it after ROADMAP 235.

ROADMAP 235 made the Gallery reuse a layout for hover and scroll frames and skip
text that is out of sight. Both were private to the Gallery. The SDK gets three
small pieces, and the Gallery now uses the first and third.

- `acmeui_widgets::FrameReuse<K, L>` holds the last layout and decides whether a
  frame may use it. The host reports `paint_only` or `invalidate`. Silence
  rebuilds, so a host that reports nothing is only slower. The risk that stays:
  a change the host does not report, followed by a `paint_only` before the same
  frame, paints the old layout. The documentation says so.
- `Painter::is_visible_within(rect, margin)` extends the existing `is_visible`
  to ink that leaves its box.
- `TextStyle::ink_margin(text)` is that reach for text.

Not chosen:

- **A frame pipeline that owns tree, layout and paint.** Hosts style the layout
  tree and paint text themselves, so it would need many hooks. `FrameReuse` is
  generic and leaves the phases to the host.
- **Detecting unchanged trees instead of asking.** It would still build the tree
  every frame. `LayoutEngine` already skips the layout of an equal tree.
- **`Painter::text_primitive` dropping hidden text itself.** Glyph boxes are in
  physical pixels and the painter does not know the scale. The costly part,
  shaping, is over by then as well.
