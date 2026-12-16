# ROADMAP 209 — statistic、metric_card、quote 有文字層次

2026-12-16。基底 `master` @ `12d9c5e`，#233 合併後 rebase 到 `1ff766e`。分支 `sdk/roadmap-209-figures`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 208 期間看到的 Foundations 頁 catalog。

## 變更

| 元件 | 之前 | 現在 |
|---|---|---|
| `statistic` | 程式註解寫「Title (caption, muted)」「value … in large text」，實際上每一段都是一般內文，數字不突出 | • 標題和說明用 MutedForeground<br>• 數值、前綴、後綴都是 24px<br>• 數值列垂直置中 |
| `metric_card` | card 沒有 padding，文字貼著 card 邊緣；標籤和數值同樣大小 | • card padding 12<br>• 標籤 muted<br>• 數值 20px |
| `quote` | 作者和引文是一樣的文字 | 作者用 muted，和引文區分開 |

樹狀結構不變，只改了 label 的顏色、字級和 card 的 padding，不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 3 個測試：<br>• statistic 的標題和說明 muted、數值列置中、前綴、數值、後綴 24px<br>• metric_card 的 padding、標籤顏色、數值字級<br>• quote 的引文是一般文字、作者 muted |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• statistic 數值改回 14px<br>• statistic 標題變大<br>• statistic 說明不變淡<br>• statistic 前綴不放大<br>• metric_card 沒有 padding<br>• metric_card 數值改回 14px<br>• quote 作者不變淡 |
| 畫面 | 看過 Foundations 頁 catalog 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,746 個<br>• acmeui-ui full 1,184 個<br>• Gallery 304 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、foundations 單一 feature 檢查 | PASS |
