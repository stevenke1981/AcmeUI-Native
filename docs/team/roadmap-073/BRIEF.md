# ROADMAP 073 — Brief: Triangle mesh fill primitive for the Scene contract

- **Date:** 2026-12-11
- **Base Branch / SHA:** `master` @ `f12ac36`
- **Working Branch:** `sdk/roadmap-073-mesh-primitive`
- **Execution Mode Target:** `single-writer-external-agent` — Codex CLI 0.174 (`gpt-6.2-astra`, reasoning `high`, ChatGPT plan login) as the only writer; Claude (Opus 5.5) as Lead/supervisor and reviewer. The Scene contract stays single-writer (AGENTS.md).

## Goal
The `Scene` has no triangle/polygon primitive. `Painter::line` draws diagonal lines as a chain of circles (up to `MAX_LINE_SEGMENTS`), arcs are circle chains, and ROADMAP 072's Pie/Donut sectors are scan-line strips with stair-stepped edges (P2 follow-up). Add an anti-aliased solid-colour triangle mesh primitive supported by both renderers, and move the vector paths onto it.

## Tasks & Acceptance Criteria

### A — Scene contract (`acme-core`)
1. New `DrawCommand` variant for a solid-colour triangle mesh in logical pixels (vertices + indices or a flat triangle list; choose and justify). Include validation in `Scene`/`finish_checked` (finite coordinates, index bounds, triangle count cap) consistent with existing `SceneError` handling.
2. This adds a variant to a public enum: decide whether to also mark `DrawCommand` `#[non_exhaustive]` now (one breaking change instead of two). Record the decision, add a MIGRATION.md entry (next free `M`) and a CHANGELOG line.
3. `Painter` gets additive helpers: `fill_triangles`, `fill_convex_polygon(&[Point])`, and a stroked-path tessellator used by `line`/`polyline`/`polygon_outline`/`arc_segments` (quad strips with joins good enough for charts; round caps may stay circles). Respect the current offset/clip/layer stacks exactly like other commands.

### B — CPU renderer (`acme-render-cpu`)
1. Rasterize meshes with anti-aliased coverage consistent with the existing coverage module (no seams between adjacent triangles of one mesh, correct premultiplied alpha, clip and layer opacity respected).
2. Pixel tests: a triangle, a convex polygon, a two-triangle quad without a seam, a thin diagonal line, clip interaction, layer opacity.

### C — wgpu renderer (`acme-render-wgpu`)
1. A pipeline (or extension of the quad pipeline) for meshes with edge anti-aliasing comparable to the CPU result; batching keeps draw order with quads/text/images, scissor clips and ROADMAP 066 layers.
2. `#[ignore]` offscreen GPU + WARP pixel-parity tests against the CPU renderer (same style as ROADMAP 066); run them locally if an adapter is available and record results; otherwise `NOT_RUN`.

### D — Adopt it
1. Move `charts/radial.rs` sectors (Pie/Donut) and the Area fill (ROADMAP 072) onto meshes; remove the scan-line strips and the per-row clipped rings.
2. `Painter::line`/`polyline`/`arc_segments` use the tessellator instead of circle chains. Existing visual tests may change pixels: update goldens deliberately and list them.
3. Report draw-command counts before/after for a representative Pie, Donut, Line chart and a 200-segment polyline.

## Out of scope / Non-goals
- Gradients, textures on meshes, curves/Bezier APIs, general non-convex polygon triangulation beyond what charts need (document limits).
- New crate dependencies; Cargo manifest/lockfile edits.
- Touching pre-existing untracked files (`docs/status/optimization-checklist-20261110.md`, `docs/team/optimization-audit-20261110/`, `docs/team/roadmap-012/evidence/`).
- Claiming physical Intel/AMD GPU validation: `NOT_RUN` unless run.

## Gates
- Targeted: `cargo test -p acme-core`, `-p acme-render-cpu`, `-p acme-render-wgpu`, `-p acme-widgets`, `-p acme-ui --all-features`, both Gallery packages; clippy `-D warnings` on touched crates; `cargo fmt --all -- --check`.
- Milestone: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, sdk-consumer as CI does (`cp Cargo.lock examples/sdk-consumer/Cargo.lock`, `cargo test --offline --manifest-path examples/sdk-consumer/Cargo.toml --target-dir target`), `python scripts/verify_sdk.py --profile cpu`, and the GPU `--ignored` tests when an adapter exists.
- Never `cargo clean`; no `--release` builds.

## Rollback
All work lives on `sdk/roadmap-073-mesh-primitive`; deleting the branch restores `master` @ `f12ac36`.
