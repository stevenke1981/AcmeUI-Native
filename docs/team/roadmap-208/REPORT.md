# ROADMAP 208 — fullscreen 的關閉鈕在右上角

2026-12-16。基底 `master` @ `12d9c5e`，#232 合併後 rebase 到 `8b233ab`。分支 `sdk/roadmap-208-fullscreen-close`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 207 期間看到的 Overlay 頁 Fullscreen 預覽。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| header 的 spacer | 一個空的 row，寬度 0，關閉鈕（×）停在左上角 | `flex_1`，會撐開，把關閉鈕推到 header 右端 |
| header 對齊 | 預設 | 垂直置中 |

這和 ROADMAP 182 的 taskbar 是同一類問題。樹狀結構不變，不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `the_close_control_sits_at_the_right_end`：fullscreen 放在 400px 寬的 column 裡，關閉鈕的右緣和 card 右緣只差 16px 的 padding；header 垂直置中 |
| Mutation | 以下 2 種改動都會讓測試失敗：<br>• spacer 不撐開<br>• header 不置中 |
| 畫面 | 看過 Overlay 頁 Fullscreen 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,743 個<br>• acmeui-ui full 1,181 個<br>• Gallery 304 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、overlay 單一 feature 檢查 | PASS |
