# ROADMAP 157 — 散佈圖 x 軸的中間刻度

2026-12-15。基底 `master` @ `55519cf`，分支 `sdk/roadmap-157-scatter-ticks`。執行模式：Claude Opus 5.5 單一寫入者。來源：todos 裡 ROADMAP 134 底下的「Scatter x-axis intermediate ticks」。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| x 軸標籤 | 只有最小值和最大值 | 每個刻度都有標籤，刻度間距和 y 軸一樣是 1、2 或 5 乘以 10 的次方（`nice_ticks`） |
| 標籤位置 | 頭尾貼在繪圖區兩側 | 頭尾仍貼齊繪圖區邊緣，中間的標籤置中在刻度上 |
| 格線 | 只有橫向 | x 刻度上加畫直向格線；`.show_grid(false)` 時橫向和直向都不畫 |
| 空間不夠時 | — | 刻度間距比文字窄的時候只標頭尾，格線照畫 |

### 實作

- **`XLabels::Ends`** 換成 `XLabels::Ticks`，這是 crate 內部的型別。
- **標籤 cell 的寬度**：頭尾兩格各佔半個刻度間距，中間每格佔一個間距。這樣每個刻度都剛好落在它那一格的對齊邊緣或中心。
- **共用的 `plot()`** 多了直向格線參數，area chart 傳空陣列。
- 公開 API 沒有改變。

## 驗證

| Gate | 狀態 |
|---|---|
| 標籤位置 | 每個標籤的對齊點都在對應直向格線的 0.75 px 以內；文字對齊方式依序是 Left、Center ×4、Right；頭尾兩條格線就是繪圖區的內緣 |
| 窄圖 | 120 px 寬的圖只標頭尾，6 條直向格線照畫 |
| 不畫格線 | `.show_grid(false)` 時沒有直向格線 |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• 不畫直向格線<br>• 忽略 `show_grid`<br>• 刻度順序沒有反轉<br>• 頭尾 cell 也用整個間距<br>• 第一個標籤改成置中<br>• 永遠不判定為太擠<br>• 直向格線長度不對<br>第一次跑的時候「第一個標籤改成置中」沒被抓到：標籤會撐滿整個 cell，版面矩形看不出對齊差異，所以補上直接檢查 `text_align` 的斷言 |
| 畫面 | 看過 Charts 頁散佈圖的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量 | • workspace 2,674 個<br>• acmeui-ui full 1,123 個<br>• Gallery 296 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、charts 單一 feature 檢查 | PASS |

## 還沒做的

area 和 scatter 的固定數值範圍要新增公開 API，留在 todos。
