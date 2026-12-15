# ROADMAP 199 — data_list 的項目名稱改用 muted；Gallery 範例加內距

2026-12-16。基底 `master` @ `8cbc43f`，#223 合併後 rebase 到 `0b0aa2c`。分支 `sdk/roadmap-199-data-list`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 198 期間看到的 Data 頁 DataList。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| data_list 項目名稱（例如「Name」「Role」） | 和值一樣是一般文字，看不出哪個是名稱、哪個是值 | MutedForeground（次要文字），值維持一般文字；直向和橫向都一樣 |
| Gallery DataList 範例 | 外框 Outlined card 沒有內距，標題和內容貼著邊框 | card 內距 12、間距 4 |

descriptions 的 key 也是一般文字，但 181 分支正在改 descriptions.rs，現在一起改 rebase 時會衝突，所以留到之後處理。

樹狀結構不變，不需要 MIGRATION。

Gallery 的 `density_gallery_keeps_real_extents…` 原本要求所有文字都是 foreground，現在改成檢查：剛好 12 段 muted 文字（6 個範例 × 2 個名稱），其餘都是 foreground。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 既有的 data_list 驗收測試增加檢查：名稱是 MutedForeground，值沒有顏色 |
| Mutation | 橫向、直向各自把名稱改回一般 label，都會讓測試失敗 |
| 畫面 | 看過 Data 頁 DataList 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,731 個<br>• acmeui-ui full 1,177 個<br>• Gallery 299 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、foundations 單一 feature 檢查 | PASS |
