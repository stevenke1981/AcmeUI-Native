# ROADMAP 072 — Brief: Vector charts I (Area, Pie, Donut, Scatter)

- **Date:** 2026-12-10
- **Base Branch / SHA:** `master` @ `11a1e13`
- **Working Branch:** `sdk/roadmap-072-vector-charts-1`
- **Execution Mode Target:** `single-writer-external-agent` — Codex CLI 0.174 (`gpt-6.2-astra`, reasoning `high`) signed in with the user's **ChatGPT plan** (OpenAI API credits are exhausted since ROADMAP 071) as the only writer; Claude (Opus 5.5) as Lead/supervisor and reviewer. Role files are not independent-agent evidence.

## Goal
Bar, Line, Gauge and Sparkline already paint through `Canvas` + `Painter`. Area, Pie, Donut and Scatter are still text-marker `Placeholder:` charts. Convert these four to real vector rendering using the same Canvas pattern, so the component library ships usable charts.

## Tasks & Acceptance Criteria (each of Area, Pie, Donut, Scatter)
1. Follow the existing Canvas charts (`bar_chart.rs`, `line_chart.rs`, `sparkline.rs`, `gauge.rs`) for structure, theme-token colours (no hardcoded colours; series/slice colours come from the builder's `ThemeColor`s or the chart palette used by ROADMAP 062/071), sizing, and `accessible_label` summarising the data.
2. Keep every existing public builder method and field working; additions must be additive. Where the old text output is pinned by tests that describe the placeholder, update those tests deliberately and list them in the report.
3. Rendering:
   - **Area:** filled area under a polyline (build the fill from primitives the Painter supports; if no polygon fill exists, use vertical strips/quads clipped to the plot and justify it), plus the line, optional grid, axis baseline.
   - **Pie / Donut:** filled wedges per slice from `slice.color` (pie) and thick arcs (`arc_segments`/`ring`) for donut, start at 12 o'clock clockwise, handle zero/negative/NaN values and a single 100% slice. Keep the readable legend (labels, values, %) as text; the ROADMAP 070 decorative swatches stay decorative.
   - **Scatter:** points as circles at data coordinates mapped into the plot rect, honouring `width`, `height`, `show_grid` (ROADMAP 068), marker size/shape options that already exist.
4. Remove the `Placeholder:` rustdoc from each converted chart and update `crates/acme-ui/tests/source_guards.rs` so the guard lists exactly the charts that are still placeholders.
5. Tests per chart: scene-level assertions on the painted commands (count/positions/colours from theme tokens) for normal data, empty data, degenerate values; accessibility label; light + dark theme. Gallery: Charts page shows all four; headless Gallery test plus small CPU PNG previews (light + dark) in `docs/team/roadmap-072/evidence/`.

## Out of scope / Non-goals
- The other placeholder charts (box plot, bubble, candlestick, funnel, heatmap, histogram, parallel coordinates, radar, radial bar, timeline, treemap, waterfall) — later roadmaps.
- Painter/Scene API changes in `acme-core` unless strictly required (justify in the report); animation; interactivity beyond existing `on_click`.
- Cargo manifest/lockfile edits; touching pre-existing untracked files (`docs/status/optimization-checklist-20261110.md`, `docs/team/optimization-audit-20261110/`, `docs/team/roadmap-012/evidence/`).
- Real-window/GPU/screen-reader validation: `NOT_RUN`.

## Gates
- Targeted: `cargo test -p acme-ui --all-features`, `-p acme-widgets`, both Gallery packages (`acme-ui-gallery`, `acme-gallery`); clippy `-D warnings` on touched crates; `cargo fmt --all -- --check`.
- Milestone: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, sdk-consumer run as CI does (`cp Cargo.lock examples/sdk-consumer/Cargo.lock`, then `cargo test --offline --manifest-path examples/sdk-consumer/Cargo.toml --target-dir target`), `python scripts/verify_sdk.py --profile cpu`.
- Never `cargo clean`; no `--release` builds.

## Rollback
All work lives on `sdk/roadmap-072-vector-charts-1`; deleting the branch restores `master` @ `11a1e13`.
