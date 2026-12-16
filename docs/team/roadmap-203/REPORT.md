# ROADMAP 203 — pagination 的目前頁改用 primary；頁碼和按鈕對齊

2026-12-16。基底 `master` @ `12d9c5e`，#227 合併後 rebase 到 `e1d6f97`。分支 `sdk/roadmap-203-pagination`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 202 期間看到的 Layout 頁 catalog `pagination`。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 目前頁 | 文字是「[3]」 | 文字是「3」，用 Primary 顏色，並回報 `current: page` |
| 版面 | row 沒有置中，頁碼貼在列的上緣；間距 4px，數字擠在一起 | row 垂直置中；間距 8px |

**行為改變：** 目前頁的文字從「[3]」變成「3」。比對文字的程式要改成看 `access.current`。樹狀結構不變，不需要 MIGRATION。

頁碼本身仍不能點：每一頁要送不同的訊息，這牽涉公開 API，留給 owner 決定。「« »」維持原樣：沒有對應的雙箭頭圖示，而且這兩個是 Latin-1 字元，字型有涵蓋。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `the_current_page_is_primary_and_reports_current`，檢查：<br>• row 置中、間距 8<br>• 三個頁碼的文字、顏色和 current 狀態 |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• 目前頁不是 primary<br>• current 回報成 step<br>• row 不置中<br>• 間距 4 |
| 畫面 | 看過 Layout 頁 catalog `pagination` 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,735 個<br>• acmeui-ui full 1,179 個<br>• Gallery 301 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、layout 單一 feature 檢查 | PASS |
