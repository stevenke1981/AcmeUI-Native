# ROADMAP 206 — Gallery 折線圖的第一條線命名為「Actual」

2026-12-16。基底 `master` @ `12d9c5e`，#230 合併後 rebase 到 `118c1b3`。分支 `sdk/roadmap-206-line-legend`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 205 期間看到的 Charts 頁。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| LineChart 範例的第一條線 | 用沒有名字的 `points`，圖例顯示「Series 1」，和標題「Actual and target」對不上 | 改用 `categories`（Jan–May），加上名為「Actual」的 series，數值不變；圖例顯示「Actual」和「Target」 |

只改 Gallery 範例，SDK 不變。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `the_line_chart_legend_names_actual_and_target`：Charts 頁的 `demo_line` 有「Actual」和「Target」兩個標籤，沒有「Series …」。既有的圖表顏色測試（兩條線的顏色）也通過 |
| Mutation | 第一條線的名字改成空字串時，測試會失敗 |
| 畫面 | 看過 Charts 頁 LineChart 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,741 個<br>• acmeui-ui full 1,179 個<br>• Gallery 304 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
