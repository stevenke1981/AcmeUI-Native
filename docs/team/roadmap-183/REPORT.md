# ROADMAP 183 — markdown_view 的引用框加上 padding

2026-12-15。基底 `master` @ `3fb59de`，#207 合併後 rebase 到 `79ea0a9`。分支 `sdk/roadmap-183-quote`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 182 截圖時看到的 Layout 頁 markdown_view。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 引用（`> ...`） | 沒有 padding 的 Outlined card，文字貼著外框 | Muted card、padding 8，文字用 MutedForeground，和 callout 一致 |

樹狀結構仍然是一個 card 裡面放 label，不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增一個測試，檢查引用框的樣式、padding、文字和文字顏色 |
| Mutation | 以下 3 種改動都會讓測試失敗：<br>• 改回 Outlined<br>• 沒有 padding<br>• 文字不變淡 |
| 畫面 | 看過 Layout 頁 desktop catalog 裡 markdown_view 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,719 個<br>• acmeui-ui full 1,166 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、desktop 單一 feature 檢查 | PASS |
