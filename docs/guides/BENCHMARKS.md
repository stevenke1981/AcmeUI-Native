# Benchmarks

`apps/benchmark` (crate `acme-benchmark`) measures the CPU-side hot paths of
AcmeUI: layout, retained-tree reconciliation and binding, frame and widget-tree
construction, text shaping, and the software rasterizer. It is a headless
runner: it never opens a window and never creates a GPU device, so it runs on
a plain Windows shell or a CI image.

## Quick start

```bash
# Full run (release is the only profile whose numbers mean anything)
cargo run --release --locked -p acme-benchmark -- --json target/bench/run1.json

# Smoke run: few samples, numbers are noisy, for "does it still run" checks
cargo run --release --locked -p acme-benchmark -- --quick --json target/bench/smoke.json
```

Options:

| Flag | Meaning |
|------|---------|
| `--quick` | 2 warm-up runs and 9 samples per case instead of 10 and 51. |
| `--json PATH` | Also write the results as JSON (schema v2). Parent directories are created. |
| `--check-budgets` | Exit with an error when a case allocates more than its budget. Timings are never gated. See [Allocation budgets](#allocation-budgets-the-ci-gate). |
| `--help` | Print usage. |

There is no `--window` option. The old runner opened a window only to get a
frame callback; every measurement it made runs without one, so the window path
was removed.

## What each case measures

Every case runs its closure `warmup` times untimed, then `samples` times
timed. One sample is one call. Input data is built outside the timed region
unless the case says otherwise.

| Case name | What is timed | Notes |
|-----------|---------------|-------|
| `layout/100_nodes`, `layout/500_nodes`, `layout/1000_nodes` | `LayoutEngine::compute` on a balanced tree (fanout 4) at 800x600, with a new engine per call so the whole Taffy tree is built and laid out (a view's first frame). | Taffy layout only. Tree built outside the timer. Since ROADMAP 087 a new engine per call; before, one engine that rebuilt its tree every call (the same work). |
| `reconcile/100_keys_5_rounds_fresh_tree` | Five keyed orderings applied to an empty `RetainedTree`: mount, reverse (reuse), remove 10, re-add and rotate, remove 20 and add 10 new keys. | Includes creating and dropping the tree on each sample. `mounted`, `reused`, `removed` counts are in `meta`. |
| `retained/widget_to_views_1011_widgets` | `widget_to_views` on a keyed tree: root column, 10 keyed rows, 100 keyed buttons per row. | Widget-to-shadow-view conversion. |
| `retained/reconcile_steady_1011_widgets` | `reconcile_roots` with the same views every sample (steady state, all nodes reused). | Pre-converted views, so only reconciliation is timed. |
| `retained/bind_1011_widgets` | `bind_retained` on the reconciled tree. Fails the run if any mismatch is reported. | |
| `retained/to_layout_with_binding_1011_widgets` | `to_layout_with_binding` using a binding built once outside the timer. | Layout-tree construction only, no Taffy pass. |
| `frame_build/1200_quads_100_clipped_50_text` | Building a `Frame` with 1000 solid quads, 200 rounded quads with borders, 100 clipped quads, and 50 empty text runs. | Includes the `Vec` allocations for the frame. |
| `widget_tree/build_50_rows` | Building a 50-row column of rows, each with a label and a button. | Widget-builder cost. |
| `text/shape_prepare_4_strings` | `FontSystem::shape` + `prepare` for four mixed Latin, CJK and symbol strings into one persistent 2048x2048 `GlyphAtlas`. | Depends on the system fonts. See limitations. |
| `layout_frame/noop_500_nodes`, `layout_frame/paint_only_500_nodes`, `layout_frame/leaf_resize_500_nodes`, `layout_frame/keyed_reorder_500_nodes` | `LayoutEngine::compute` on the 500-node tree in the four frame situations of checklist B1: the same tree again; an equal tree in separate memory (what a colour-only widget change converts to); one leaf alternating between 10 and 14 px wide; the root's children alternating between two orders with unchanged `NodeId`s. | The two trees of each situation are built outside the timer and alternate between samples. One engine for all calls, which retains its Taffy tree since ROADMAP 087. |
| `text/atlas_pressure_multipage` | 144-frame text rotation into a 256x256 atlas with a 4-page budget (timed); the same workload is replayed untimed with a 1-page budget for counters. | `meta`: pages, page evictions, generation, drawn and refused glyphs for both budgets. Depends on the system fonts. |
| `text/layout_50_labels` | `compute_with_text` on a 400 px column of 50 wrapping labels. | Uses only the bundled Noto Sans (`apps/acme-gallery/tests/fonts`), so it does not depend on host fonts. `meta.shape_calls_per_frame` and `meta.shape_cache_hits_per_frame` are the `FontSystem::shape_calls` and `shape_cache_hits` differences over the second untimed frame (checklist B3). The first frame fills the shape cache, so timed frames measure steady state with unchanged labels. |
| `text/layout_then_paint_50_labels` | The same layout, then every label shaped once more, as a renderer does before painting. | Same font and meta. |
| `render_cpu/2000_quads_scale_1.0` | `CpuRenderer::render_scene` on a 1100x760 framebuffer with 2000 quads (a third rounded with a border). | Software rasterizer, no GPU. |
| `render_cpu/2000_quads_scale_2.0` | Same scene at scale factor 2.0. The logical extent is halved, so the framebuffer is covered at the same physical size. | |
| `render_cpu/layer_small_40x40`, `render_cpu/layer_full_frame`, `render_cpu/layer_nested_3_small_40x40` | `render_scene` of one half-opaque group at scale 1.0: a 40x40 quad in one layer, a full-frame quad in one layer, and the 40x40 quad inside three nested layers (checklist B4). | `meta`: `layers`, `covered_pixels`, checksum. |

Each case also records a `meta` object: element counts such as the number of
widgets or quads, and for the render cases an FNV-1a checksum of the output
pixels. The checksum is computed once, outside the timer. If it changes
between runs of the same code, the rasterized output changed.

## Allocation counts

The runner installs a counting global allocator (`apps/benchmark/src/alloc.rs`).
For every timed sample it records the allocation events (`alloc`,
`alloc_zeroed`, `realloc`) and the bytes they requested during the call; frees
are not counted and a `realloc` counts its full new size. Each case reports the
smallest and largest values across its samples.

- Counts are exact for the call because the runner is single-threaded. They do
  not depend on machine load, so unlike timings they can be compared across
  runs and machines that use the same code, toolchain and target.
- Counting adds two relaxed atomic increments to every allocation inside the
  timed region. Timings from schema v2 include that cost; do not compare them
  with schema v1 timings.
- A `min` different from `max` means calls differ, for example because a cache
  fills up or a buffer grows during the samples.

## JSON output (schema v2)

```json
{
  "schema": "acmeui-bench",
  "schema_version": 2,
  "package": "acme-benchmark",
  "package_version": "0.2.0",
  "mode": "quick",
  "config": {"warmup": 2, "samples": 9},
  "environment": {"git_sha": "...", "rustc": "rustc 1.88.0 (...)", "os": "windows",
                  "arch": "x86_64", "profile": "release", "cpu_count": 24,
                  "cpu_model": "...", "timestamp_utc": "2026-11-07T00:00:00Z"},
  "benchmarks": [
    {"name": "layout/100_nodes",
     "stats": {"samples": 9, "min_ns": 0, "median_ns": 0.0, "p95_ns": 0,
               "mean_ns": 0.0, "max_ns": 0},
     "alloc": {"events_min": 601, "events_max": 601, "bytes_min": 542928, "bytes_max": 542928},
     "meta": {"layout_results": 100}}
  ]
}
```

- All durations are nanoseconds. `median_ns` and `mean_ns` may be fractional.
- `git_sha`, `rustc` and `cpu_model` are `null` when the probe is unavailable.
  The probes never fail the run.
- `profile` is `debug` or `release` from `cfg!(debug_assertions)`. Debug
  numbers are not comparable with release numbers.
- Statistics: `min` is the fastest sample; `median` is the middle sample (the
  mean of the two middle samples for an even count); `p95` is the nearest-rank
  95th percentile, always an observed sample; `mean` is the arithmetic mean.

## How to compare two runs

Numbers from one run on one machine are only a snapshot. To decide whether a
change made something faster or slower:

1. Use the **same machine**, a **release** build, and a quiet system: close
   browsers and other heavy programs, keep the machine on AC power, and keep
   the power plan fixed.
2. Build the baseline and the candidate from the same toolchain (`rust-toolchain.toml`,
   1.88.0) and record both `git_sha` values.
3. Run the **full** suite at least **three times per side**, alternating sides
   if possible, and write each run with `--json`.
4. Compare **medians**, per case, across runs. Report the spread (minimum to
   maximum of the three medians) next to each median.
5. Treat a difference as real only if it is larger than the spread observed
   within each side. Use p95 to check for tail regressions, not to rank runs.
6. Never compare percentages across different machines, power states, or
   toolchains. Re-measure the baseline on the new machine instead.

Do **not** use `--quick` output for comparisons. Nine samples cannot separate a
10% change from noise.

## Reference results

One full run (10 warm-up, 51 samples per case), recorded 2026-11-07 with
`cargo run --release --locked -p acme-benchmark -- --json ...` on the working
tree of ROADMAP 006 (base commit `9c4e629`, benchmark and atlas changes not yet
committed). Machine: Windows 10 Pro 19045, x86_64, AMD64 Family 23 Model 113
(24 logical CPUs), rustc 1.88.0, release profile, other desktop programs
running (not a quiet system).

```text
benchmark                                                 samples          min       median          p95         mean
layout/100_nodes                                               51    205.60 us    225.20 us    310.80 us    240.61 us
layout/500_nodes                                               51      1.58 ms      1.81 ms      2.23 ms      1.87 ms
layout/1000_nodes                                              51      2.97 ms      5.81 ms      7.09 ms      5.65 ms
reconcile/100_keys_5_rounds_fresh_tree                         51    188.00 us    194.00 us    252.00 us    202.93 us
retained/widget_to_views_1011_widgets                          51     38.80 us     39.60 us     52.90 us     41.36 us
retained/reconcile_steady_1011_widgets                         51    396.50 us    403.50 us    554.50 us    431.20 us
retained/bind_1011_widgets                                     51     66.90 us     69.50 us    101.30 us     80.51 us
retained/to_layout_with_binding_1011_widgets                   51    131.90 us    142.20 us    191.10 us    150.54 us
frame_build/1200_quads_100_clipped_50_text                     51     25.70 us     25.90 us     45.30 us     31.65 us
widget_tree/build_50_rows                                      51     31.10 us     33.30 us     51.30 us     37.26 us
text/shape_prepare_4_strings                                   51    439.00 us    476.20 us    661.40 us    503.42 us
render_cpu/2000_quads_scale_1.0                                51    103.01 ms    114.85 ms    126.55 ms    115.32 ms
render_cpu/2000_quads_scale_2.0                                51    385.45 ms    397.90 ms    429.95 ms    402.01 ms
```

These are a single run, so they show orders of magnitude, not a baseline. On
the same machine a `--quick` run minutes earlier measured `layout/1000_nodes`
at a median of 3.82 ms against 5.81 ms here, which is why comparisons need the
three-run procedure above.

## Allocation budgets (the CI gate)

`--check-budgets` compares each case's worst call in the run with the budget in
`apps/benchmark/src/budget.rs` (checklist B6, ROADMAP 085):

- A budget is a baseline of allocation events and bytes per call, measured in
  a release build. A case fails when either value exceeds the baseline plus
  10 % (rounded up). A zero baseline allows no allocation at all, so a CPU
  frame that starts allocating again fails at once.
- Every case needs an entry. A case without one, or an entry for a case the
  suite no longer runs, fails the check, so adding a case means deciding its
  budget.
- `text/shape_prepare_4_strings` and `text/atlas_pressure_multipage` are not
  gated: they shape with the host's system fonts, and their counts differ
  between machines (Windows 1,202 and Linux CI 11,636 allocations per call for
  `shape_prepare`).
- The baselines were identical on the Windows development machine and the
  Linux CI runner, in release and debug builds, which is why one table serves
  every platform.
- CI runs the gate twice: the `CPU renderer evidence` workflow runs the release
  quick suite with `--check-budgets`, and the `quick_suite` integration test
  passes the flag, so `cargo test` checks it on Windows, macOS and Ubuntu.
- A change that legitimately allocates more updates the baseline in the same
  pull request, so the reviewer sees the new cost. When a change allocates
  much less, lower the baseline so the improvement is protected.

Allocation counts measure work, not time. A change can keep its allocations and
still get slower; only a timing comparison on one machine shows that.

## No FPS targets and no timing thresholds

This guide does not define FPS targets, frame-time budgets, or pass/fail
thresholds for timings, and CI does not gate on time.

Why:

- Hosted CI runners share hardware with other jobs. Run-to-run variation on
  such runners is commonly larger than the effects a regression check would
  need to detect, so a threshold would fail or pass at random.
- The reference numbers above come from one run on one desktop. No target taken from them
  would transfer to other hardware, and an invented target would be a claim
  without evidence.
- Frame-rate targets belong to end-to-end measurements on the real display
  path (window, present, vsync), which this headless runner does not measure.

Timing thresholds may be added later, once a dedicated, quiet benchmark machine
exists and several runs show a stable spread. Until then timings are only
compared as medians on the same machine, as described above; allocation budgets
are the only automatic gate.

## Limitations

- **CPU only.** The rasterizer is the software `acmeui-render-cpu` backend. The
  GPU path (`acmeui-render-wgpu`) is not measured, so checklist B5 (per-frame GPU
  scratch and image reuse) has no case here. `frame_build` constructs
  `Frame` values but does not submit them.
- **Fonts are system fonts.** `text/shape_prepare_4_strings` uses the fonts the
  OS provides, so its numbers depend on the machine. Only compare it on the
  same machine.
- **No Gallery or screenshot measurements.** The Gallery uses system fonts,
  which differ between Windows, macOS, and CI images. Gallery screenshot
  goldens (ROADMAP 079) avoid this with a bundled font, but the benchmarks do
  not time Gallery frames.
- **Synthetic workloads.** Trees, orderings, and scenes are deterministic
  generators of a fixed shape. They measure the engine's cost for that shape,
  not for a real application screen.
- **Single process, single thread.** Each case runs on the main thread with
  no concurrency.
- **Allocator and cache state.** Warm-up gives the steady state, but the
  process allocator still shapes the numbers. Compare full runs, not single
  samples.

## Adding a case

1. Put it in the module of its area under `apps/benchmark/src/cases/`.
2. Build the input outside `measure`, return a value from the closure so the
   optimizer cannot remove the work, and record counts in `meta`.
3. Add its exact name to `EXPECTED_NAMES` in `apps/benchmark/tests/quick_suite.rs`.
4. Add a budget to `apps/benchmark/src/budget.rs`: the `events_max` and
   `bytes_max` of a release run, or `NotGated` with the reason.
5. Run `cargo test --locked -p acme-benchmark`.

## Changelog

| Version | Date | Change |
|---------|------|--------|
| 8 | 2026-12-23 | ROADMAP 235: `render_cpu/2000_quads_unchanged` and `render_cpu/2000_quads_one_quad_changed` time an incremental redraw; the other `render_cpu` cases still redraw in full. `text/layout_50_labels` makes no shape calls, and five budgets were lowered. |
| 7 | 2026-12-14 | `LayoutEngine` retains its Taffy tree (ROADMAP 087): `layout/*_nodes` now use a new engine per call to keep measuring a full build; `layout_frame/*` show the retained cost (no-op 4,149 → 1 allocation). Budgets lowered. |
| 6 | 2026-12-14 | `meta.shape_cache_hits_per_frame` for the label cases; their budgets were lowered after the `acmeui-text` shape cache (ROADMAP 086): `text/layout_50_labels` 100,680 → 680 allocations per call. |
| 5 | 2026-12-14 | `--check-budgets`: per-case allocation budgets (baseline + 10 %, zero stays zero) gate CI in the CPU evidence workflow and the `quick_suite` test (ROADMAP 085, checklist B6). Timings stay ungated. |
| 4 | 2026-12-14 | Schema v2: per-call allocation events and bytes from a counting global allocator. Cases for checklist B1 (`layout_frame/*`), B3 (`text/layout_*_labels`, `FontSystem::shape_calls`) and B4 (`render_cpu/layer_*`) (ROADMAP 083). |
| 3 | 2026-11-07 | `text/atlas_pressure_multipage` case (ROADMAP 011). Windows host, `--quick`: median 14.20 ms; 1 page: 2 evictions, 986 drawn; 4 pages: 3 pages open, 0 evictions, 1584 drawn (all non-space glyphs). |
| 2 | 2026-11-07 | Headless runner. Window path removed. Warm-up and sampled statistics, JSON schema v1, environment record, retained-tree and CPU-render cases added. |
| 1 | — | Single-run `tracing` output inside a window. |
