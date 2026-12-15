# ROADMAP 144 — 圖表數值刻度與格線

2026-12-15。基底 `master` @ `140b798`，分支 `sdk/roadmap-144-chart-ticks`。執行模式：Claude Opus 5.5 單一寫入者。來源：138 和 143 的後續項目「中間刻度與對應格線」「數值標籤貼齊 canvas 而非繪圖區」。

## 變更

- **刻度**：`bar_chart`、`line_chart`、`area_chart`、`scatter_chart` 開啟 `.axis_labels(true)` 後，數值軸改用 1、2、5 乘以 10 的次方做刻度，每個刻度都有標籤和對應的格線。
  - 範圍會擴大到最近的刻度。例如 Gallery 的 area 圖原本是 0–72，現在是 0–80。
  - bar 和 line 若用 `value_range` 指定範圍，會照原樣保留，只標頭尾。
  - scatter 的 X 範圍也會對齊刻度，但 X 軸只標頭尾。
- **格線**：
  - bar 原本沒有格線，現在每個刻度一條。
  - line 原本只有中間一條，現在每個刻度一條。
  - area 和 scatter 原本是四等分，現在跟著刻度走。
- **標籤位置**：每個數值標籤放在固定高度、垂直置中的容器裡，容器中心就是刻度的位置，所以不受字型量出的高度影響。數值標籤現在對齊繪圖區內緣，不再像 143 那樣貼齊 canvas 邊緣，差了 12 px。
- **矮圖表**：刻度間距不到 18 px 時只標頭尾，但每個刻度都保留格線。
- **範圍為零**：只有一個刻度時，格線放在中間；原本會算出 NaN。
- **不受影響**：沒開座標軸標籤的圖表維持原樣。
- **相容性**：公開 API 沒有改變，不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 標籤對齊格線 | 用實際版面計算 bar 和 line。每個數值標籤中心與它的格線相差 1 px 以內，數量也一致：line 是 `60…-20`，bar 是 `100…0` |
| 刻度步距 | 0–93 → 0–100，步距 20<br>-10–60 → -20–60<br>24–80 → 20–80<br>0–1 → 步距 0.2<br>範圍為零時只有一個刻度<br>`f32::MIN..MAX` 不會溢位 |
| 矮圖表 | 高 100 的 bar 只標 `100` 和 `0`，兩個標籤都在內緣，6 條格線都在 |
| scatter | 3–97 × 24–80 的標籤是 `80, 60, 40, 20, 0, 100`。原本的對齊與空圖測試也改成檢查繪圖區內緣 |
| Gallery | `charts_light` 和 `charts_meshes_light` 的 golden 截圖看過後重新 bless。另外暫時捲到深色的 scatter 確認畫面，之後已還原測試檔。Gallery 的 bar 測試改成檢查新的刻度標籤 |
| Mutation | 以下 9 種改動都會讓測試失敗：<br>• 步距用錯<br>• 上限沒有往上取<br>• 標籤欄少了內縮<br>• 範圍為零時格線不在中間<br>• line 只畫中線<br>• bar 不對齊刻度<br>• scatter 的 X 沒有對齊刻度<br>• 擠在一起時仍標全部刻度<br>• 一開始存活的 M3 補了矮圖表測試後也會失敗 |
| 等價 mutation | 1 種：bar 上下內縮改用主題的 `spacing.px3`。預設主題的這個值剛好也是 12，所以測試分不出來 |
| 測試數量 | • workspace 2,643 個<br>• acmeui-ui full 1,094 個<br>• Gallery 294 個<br>• SDK consumer 31 個 |
| 只開 charts feature 的檢查 | 沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 限制與後續

- **scatter X 軸**：只標頭尾，沒有中間刻度。
- **area 和 scatter**：沒有 `value_range` 可以指定範圍。
- **bar 和 line 指定 `value_range` 時**：不會產生中間刻度。
