# ROADMAP 084 — CPU layer buffer reuse and damage regions (checklist B4)

2026-12-14。基底 `master` @ `700f047`，分支 `sdk/roadmap-084-cpu-layer-reuse`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 083 的基準顯示，CPU 渲染器每遇到一個 `BeginLayer` 就配置一整張 framebuffer，`EndLayer` 再把整張合成回去。40×40 的 layer 每幀配置 3.34 MB，巢狀 3 層是 10 MB，而且合成成本和 layer 實際畫到的面積無關。

B4 驗收條件：比較小區域、全畫面、巢狀 layer 的配置 bytes；採用 buffer 重用或 bounded damage region 後，goldens 逐位元相同，且 budget 仍然生效。

## 變更

新增 `crates/acme-render-cpu/src/layer.rs`，`render_scene` 改用它：

- **Buffer 重用**：`LayerPool` 保存已清為透明的 layer buffer，跨 frame 重用。不變量是 pool 裡的 buffer 一定全是 0。
- **Damage region**：layer 內每個繪製命令都計算保守的像素矩形，記在 layer 上。矩形是命令的物理範圍 ∩ clip ∩ framebuffer，四邊取 floor／ceil 後再各外擴 1px；幾何非有限值時退回整張畫面。quad、image 用其矩形，mesh 用全部頂點的外框，text 用所有 glyph 的聯集。
- **合成**：`EndLayer` 只在 damage 矩形內合成並清回 0，再把矩形併入上一層的 damage。透明的 layer 像素混合後不會改變目標，所以結果與合成整張畫面相同。
- **回收政策**：每幀結束時，pool 只保留本幀用到的最大巢狀深度；尺寸改變時清空 pool。保留的記憶體因此不超過「上一幀深度 × framebuffer」，也在既有的 layer budget 之內。
- **Budget**：`validate_scene` 的 layer 數量與像素上限檢查沒有改動。
- layer 堆疊的 `Vec` 也保留在 renderer 上，以免每幀重新配置。
- 測試專用的 oracle（`full_layer_damage`，只在 `cfg(test)` 存在）讓每個 layer 的 damage 都是整張畫面，等同改動前的行為。

## 驗證

| Gate | 狀態 |
|---|---|
| `damaged_layers_match_whole_frame_compositing` | 3 種 scale × 400 個隨機場景（巢狀 layer、clip、quad 含圓角與邊框、mesh、image、text，座標含小數與畫面外），同一個 renderer 連續繪製，每幀都與全新的 oracle renderer 逐像素相同 |
| `layer_buffers_are_reused_then_released_to_the_frame_depth` | pool 重用不增加 buffer、較淺的 frame 釋放多餘 buffer、resize 清空 pool |
| Mutation：合成後不清除 | 2 個測試失敗 |
| Mutation：子 layer 的 damage 不併入上一層 | 1 個測試失敗 |
| Mutation：damage 右緣窄化 | 1 個測試失敗 |
| `cargo test --locked -p acme-render-cpu` | 全部通過，含 7 個 golden（逐位元相同）與 regression 的 budget 測試 |
| `cargo test --locked -p acme-ui-gallery screenshot_golden` | 3/0/0，Gallery 截圖 golden 不變 |
| `python scripts/verify_sdk.py --profile cpu` | 3/3 PASS |
| `cargo clippy --locked --workspace --all-targets -D warnings`、`cargo fmt --all -- --check` | PASS |

## Benchmark（release、完整模式，同一台機器，桌面非安靜狀態）

改動前取自 [ROADMAP 083](../roadmap-083/evidence/full-run-1.json)，改動後見 [`evidence/full-run-after.json`](evidence/full-run-after.json)。輸出 checksum 五個 render case 全部相同。

| Case | median | 每次呼叫配置次數 | 每次呼叫 bytes |
|---|---|---|---|
| `render_cpu/layer_small_40x40` | 4.28 → 0.68 ms | 2 → 0 | 3,344,128 → 0 |
| `render_cpu/layer_full_frame` | 51.75 → 46.87 ms | 2 → 0 | 3,344,128 → 0 |
| `render_cpu/layer_nested_3_small_40x40` | 11.94 → 0.85 ms | 4 → 0 | 10,032,128 → 0 |
| `render_cpu/2000_quads_scale_1.0`（無 layer） | 9.40 → 9.91 ms | 0 → 0 | 0 → 0 |

時間各只跑一次，差距在雜訊範圍內的（例如無 layer 的 case）不能解讀為變快或變慢；配置量則是確定值。暖機的第一幀仍會配置 layer buffer，之後的穩定狀態為 0。
