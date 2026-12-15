# ROADMAP 188 — notification 的按鈕排成一列並靠右

2026-12-15。基底 `master` @ `319a0cf`，#212 合併後 rebase 到 `9959697`。分支 `sdk/roadmap-188-notification`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 186 截圖時看到的 Overlay 頁 notification。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 動作按鈕（Undo）和關閉按鈕 | 都是 card 的直接子節點，各自被拉成整列寬，上下疊在一起 | 放進同一個靠右的 row（key 是 `{id}_actions`），間距 8 |
| 關閉按鈕 | 預設樣式、整列寬的 × | Subtle 樣式的圖示按鈕 |
| 沒有任何按鈕時 | — | 不加這一列 |

兩個按鈕的 key 和順序都沒變，所以既有的身分和焦點測試仍然通過；這些測試改成從按鈕列裡讀按鈕。

Gallery 的 `notification_demo_hit_and_paint_slots…` 原本要求按鈕上下排列，現在改成檢查「每個按鈕不和前一個重疊」（左右或上下都可以）。

樹狀結構的變動記在 MIGRATION M45。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 既有測試改成從按鈕列讀按鈕；新增兩項檢查：按鈕列靠右、關閉按鈕是 Subtle；沒有按鈕時沒有按鈕列 |
| Mutation | 以下 3 種改動都會讓測試失敗：<br>• 不靠右<br>• 關閉按鈕不是 Subtle<br>• 沒有按鈕時也加空的 row（一開始沒被抓到，補了測試後抓到） |
| 畫面 | 看過 Overlay 頁 notification 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,723 個<br>• acmeui-ui full 1,170 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、overlay 單一 feature 檢查 | PASS |
