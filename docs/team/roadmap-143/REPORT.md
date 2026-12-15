# ROADMAP 143 — area 和 scatter 圖表的座標軸標籤

2026-12-15。基底 `master` @ `ce2b607`，分支 `sdk/roadmap-143-area-scatter-axes`。執行模式：Claude Opus 5.5 單一寫入者。來源：138 的後續項目「area_chart 和 scatter_chart 的座標軸標籤」。

## 變更

- **新選項**：`area_chart` 和 `scatter_chart` 新增 `.axis_labels(bool)`，預設關閉，也是同名的公開欄位。兩個 struct 本來就有私有欄位，所以不需要 MIGRATION。
- **area**：
  - 繪圖區旁顯示數值範圍，下方顯示每個點的標籤。
  - 開啟後，點移到每格的中心，和 138 的折線圖一樣。
- **scatter**：
  - 繪圖區旁顯示 y 範圍，下方顯示 x 範圍：最小值貼齊繪圖區左緣，最大值貼齊右緣。
  - 新增的 `XLabels::Ends` 模式負責這種標法；138 原本的模式改名為 `XLabels::Slots`。
- **邊界情況**：
  - 沒有點的 scatter 維持單一 canvas，不會顯示「inf」。
  - 只有一個值時只顯示一個標籤，數值欄置中。
- **共用部分**：
  - `plot()` 可以傳入固定的左右內縮。開啟標籤時用 12 px，和標籤列共用，所以不受主題間距影響。
  - `Decorations.domain` 改成 `Option`，`None` 時不畫數值欄。
- **Gallery**：Charts 頁的 area 和 scatter 都開啟標籤。原本為了說明範圍寫在 section 標題裡的「(0–72)」「10–95% … 24–80 ms」已經移除。

## 驗證

| Gate | 狀態 |
|---|---|
| area 對齊 | 用實際版面計算。填色三角形頂點的 x，和 Mon、Tue、Wed 標籤中心相差 0.75 px 以內；文字依序是 `60, 0, Mon, Tue, Wed` |
| scatter 對齊 | x 最小值標籤的左緣對齊最左邊的點，x 最大值標籤的右緣對齊最右邊的點；y 最大值在頂端、最小值在底端，整欄都在繪圖區左側 |
| 邊界情況 | 空的 scatter 維持單一 canvas；只有一個點時，文字是 `5` 和 `3`；不開選項時兩種圖表都是單一 canvas |
| Gallery | `charts_meshes_light` 的 golden 截圖看過後重新 bless。另外暫時捲到深色的 scatter 確認畫面，之後已還原測試檔 |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• area 點不放在格子中心<br>• 內縮值不一致<br>• Ends 沒有左右分開<br>• 空的 scatter 仍顯示標籤<br>• 單一值仍顯示兩個標籤<br>• 單一 x 仍用 Ends<br>• 標籤列少了內縮 |
| 測試數量 | • workspace 2,641 個<br>• acmeui-ui full 1,092 個<br>• Gallery 294 個<br>• SDK consumer 31 個 |
| 只開 charts feature 的檢查 | 沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 限制與後續

- **刻度**：只標最大值和最小值，沒有中間刻度，也沒有對應刻度的格線。
- **數值標籤位置**：數值標籤貼齊 canvas 的上下緣，不是繪圖區內縮後的上下緣，所以和畫出來的極值點大約差 12 px。
- **area 和 scatter 沒有圖例**：兩者都只有單一系列。
