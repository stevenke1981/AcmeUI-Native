# ROADMAP 156 — Gallery 導覽聚光燈加上 scrim

2026-12-15。基底 `master` @ `41957d5`，分支 `sdk/roadmap-156-status-glyphs`。執行模式：Claude Opus 5.5 單一寫入者。

## 來源

- **ROADMAP 108 的待辦**：「There is no dimming scrim」。
- **ROADMAP 155 重新掃描時留下的待確認項目**：mobile_banner 和 notification 的 ✓ ⚠ ✗。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 導覽聚光燈 | 只在目前的目標外面畫一圈 ring 色外框 | 先用 `scrim` token 把目標列中目前目標以外的部分調暗，再畫外框 |
| 調暗範圍 | — | 三個目標卡片的聯集，往外多留 6 px 蓋過外框。頁面其他部分和導覽本身的步驟按鈕都不會變暗 |

新增的純函式 `scrim_pieces(area, hole)` 把「範圍扣掉洞」切成最多四個矩形：洞上方、洞下方，以及洞左右兩側。洞會先裁進範圍內；如果洞完全在範圍外，就回傳整個範圍。

## 過程中的修正

第一次截圖時，調暗的範圍是整個目標列，一路延伸到頁面右緣，看起來像一條灰色長條。所以範圍改成三個目標卡片的聯集。

## 刻意保留的字元

mobile_banner 和 notification 的 ✓ ⚠ ✗ 來自 `icon_char()`。沒有任何 widget 會畫它們；這兩個元件從 ROADMAP 140 起就改畫向量圖示了，所以保留給呼叫端自己的文字使用。到這一輪為止，ROADMAP 149 掃描列出的缺字已全部處理完畢。

## 已知限制

洞是方形的，外框是圓角。外框弧線外側那四個小角落不會被調暗。

## 驗證

| Gate | 狀態 |
|---|---|
| `scrim_pieces` | 測試三種洞：在範圍內、被邊緣裁切、完全在範圍外。切出來的矩形面積加起來剛好等於範圍扣掉洞，而且沒有任何一塊伸進洞裡或超出範圍 |
| Gallery | 淺色和深色主題下逐步檢查：其他兩個目標的中心都在 scrim quad 底下，目前的目標不在 |
| Mutation | 以下 5 種改動都會讓測試失敗：<br>• scrim 改用 border 色<br>• 整個範圍都填滿、不留洞<br>• 不畫 scrim<br>• 下方那塊高度算錯<br>• 右側那塊寬度少 1 px |
| 畫面 | 看過 Overlay 頁導覽的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量 | • workspace 2,673 個<br>• Gallery 296 個 |
| Clippy `-D warnings`、`cargo fmt --check` | PASS |
