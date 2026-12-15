# ROADMAP 195 — modal 的關閉按鈕推到標題列最右邊

2026-12-15。基底 `master` @ `0e5302e`，#219 合併後 rebase 到 `754e128`。分支 `sdk/roadmap-195-modal-header`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 194 截圖時看到的 Overlay 頁 Modal demo。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| modal 標題列 | 關閉按鈕緊接在標題文字後面 | 標題列設成 `justify_between`，關閉按鈕在最右邊 |

樹狀結構不變（標題列仍是 [title row, close]），不需要 MIGRATION。

一開始也加了 `items_center`，但 mutation 顯示拿掉它版面完全一樣：row 預設的 Stretch 已經讓標題和按鈕一樣高，畫面上也是置中的。所以最後拿掉，只保留真正有作用的 `justify_between`。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `the_close_control_sits_at_the_header_end`，用實際版面檢查：<br>• 關閉按鈕的右緣等於標題列的右緣<br>• 和標題之間有間隔<br>• 和標題文字垂直置中（回歸保護） |
| Mutation | 拿掉 `justify_between` 會讓測試失敗 |
| 畫面 | 看過 Overlay 頁 Modal demo 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,729 個<br>• acmeui-ui full 1,175 個<br>• Gallery 299 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、overlay 單一 feature 檢查 | PASS |
