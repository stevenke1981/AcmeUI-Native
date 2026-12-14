# ROADMAP 083 — Benchmark allocation counts and B-series cases

2026-12-14。基底 `master` @ `10ad02d`，分支 `sdk/roadmap-083-bench-instrumentation`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

2026-11-10 檢查清單的 B1、B3、B4、B5 都要求先量測再改：B1 要 layout 四種情境的建樹時間與配置量，B3 要每幀 shape 次數與配置量，B4 要小區域、全畫面、巢狀 layer 的配置 bytes。`acme-benchmark` 原本只記錄時間，沒有配置計數，也沒有這些情境。

這一批只補量測工具與基準數字，不修改任何引擎行為。

## 變更

- `apps/benchmark/src/alloc.rs`：計數用的全域 allocator，轉交給 `System`，並以 atomic 記錄配置次數與要求的 bytes。`alloc`、`alloc_zeroed`、`realloc` 都算一次配置事件，`realloc` 以新大小計；釋放不計。
- `harness::measure`：每個計時樣本同時記錄該次呼叫的配置量。`CaseResult` 加上 `alloc`，內容為各樣本的最小值與最大值。
- JSON schema v1 → v2：每個 benchmark 多一個 `alloc` 物件（`events_min/max`、`bytes_min/max`）。文字摘要也加上配置次數與 bytes 兩欄。
- `acme_text::FontSystem::shape_calls()`：新增的公開方法，只做加法，回傳累計的 shaping 次數，`measure`、`shape_with_ellipsis` 與 layout 內的文字量測都會計入。B3 要求記錄每幀 shape 次數，必須有這個計數器。
- 新增 9 個 case：
  - B1：`layout_frame/{noop,paint_only,leaf_resize,keyed_reorder}_500_nodes`
  - B3：`text/layout_50_labels`、`text/layout_then_paint_50_labels`，只用內建 Noto Sans，因此不受主機字型影響
  - B4：`render_cpu/layer_small_40x40`、`render_cpu/layer_full_frame`、`render_cpu/layer_nested_3_small_40x40`
- 文件：`docs/guides/BENCHMARKS.md`（case 表、配置計數說明、schema v2、限制、changelog v4）、CHANGELOG、todos。

## 基準結果

release、完整模式（10 次暖機、51 個樣本），Windows x86_64，AMD64 Family 23 Model 113，rustc 1.88.0，git `10ad02d` 加上本分支的工作樹，桌面有其他程式在執行。原始輸出：[`evidence/full-run-1.json`](evidence/full-run-1.json)。

| Case | median | 每次呼叫配置次數 | 每次呼叫 bytes | meta |
|---|---|---|---|---|
| `layout_frame/noop_500_nodes` | 1.61 ms | 4,149 | 2,958,384 | |
| `layout_frame/paint_only_500_nodes` | 1.78 ms | 4,149 | 2,958,384 | |
| `layout_frame/leaf_resize_500_nodes` | 1.67 ms | 4,149 | 2,958,384 | |
| `layout_frame/keyed_reorder_500_nodes` | 1.76 ms | 4,149 | 2,958,384 | |
| `text/layout_50_labels` | 31.77 ms | 100,680 | 33,802,984 | shape 200 次／幀 |
| `text/layout_then_paint_50_labels` | 40.82 ms | 125,831 | 42,212,674 | shape 250 次／幀 |
| `render_cpu/layer_small_40x40` | 4.28 ms | 2 | 3,344,128 | 覆蓋 1,600 px |
| `render_cpu/layer_full_frame` | 51.75 ms | 2 | 3,344,128 | 覆蓋 836,000 px |
| `render_cpu/layer_nested_3_small_40x40` | 11.94 ms | 4 | 10,032,128 | 覆蓋 1,600 px |

這些數字支持檢查清單的假設：

- **B1**：四種情境每次呼叫都一樣是 4,149 次配置、2.96 MB，和第一次 layout 完全相同。沒有變化的 frame 也要付全額建樹成本。
- **B3**：50 個 label 在 layout 時共 shape 200 次（Taffy 對每個葉節點呼叫 4 次 measure），繪製時每個再 shape 1 次。每次 shape 約 500 次配置、約 170 KB。
- **B4**：一個 40×40 的 layer 配置 3,344,128 bytes，相當於整張 1100×760 的 framebuffer（3,344,000 bytes）加上少量額外配置；三層巢狀是三倍。layer 覆蓋的面積不影響配置量。

除了 `reconcile/100_keys_5_rounds_fresh_tree` 以外，每個 case 的配置量在 51 個樣本間都完全相同（min = max）。配置量不受機器負載影響，可以作為 B6 回歸門檻的穩定指標；這一點只是觀察，這批沒有加門檻。

## 驗證

| Gate | 狀態 |
|---|---|
| `cargo test --locked -p acme-benchmark` | 單元 41/0/0（含配置計數、AllocRange、情境內容的新測試），quick suite 2/0/0（23 個 case 名稱、schema v2、`alloc` 欄位、layout 有配置、shape 次數下限） |
| `cargo test --locked -p acme-text` | 通過，含 `shape_calls_count_every_shaping_run` |
| `cargo run --release --locked -p acme-benchmark -- --json ...` | 完整模式跑完，數字見上表 |
| `cargo clippy --locked --workspace --all-targets -D warnings`、`cargo fmt --all -- --check` | PASS |

## 未涵蓋

- B5（GPU 每幀 scratch 與 image 重用）：headless runner 不建立 GPU 裝置，無法量測，NOT_RUN。
- B1、B3、B4 的修正都還沒做；下一步可以依上表的基準逐項修改，並用同一組 case 比較配置量。
- 時間只跑了一次，桌面也不是安靜狀態，只能看數量級；配置量則是確定值。
