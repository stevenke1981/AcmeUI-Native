# ROADMAP 207 — icon_button 是固定大小的正方形

2026-12-16。基底 `master` @ `12d9c5e`，#231 合併後 rebase 到 `926a02f`。分支 `sdk/roadmap-207-icon-button-square`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 206 期間看到的 Inputs 頁 catalog `icon_button`。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| `icon_button` 的大小 | 一般 button，沒有固定寬度，在 column 裡被撐成整列寬，放大鏡圖示孤零零地在中間 | 寬、高都等於 size 對應的高度（Sm 30、Md 36、Lg 42），padding 0，圖示置中 |

檔案開頭的說明本來就寫「a compact square button」，現在行為和說明一致。樹狀結構不變，不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `an_icon_button_is_a_square_of_its_size`：Sm、Md、Lg 三種大小的寬、高和 padding |
| Mutation | 以下 3 種改動都會讓測試失敗：<br>• 不設寬度<br>• 不設高度<br>• 不清 padding |
| 畫面 | 看過 Inputs 頁 catalog `icon_button` 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,742 個<br>• acmeui-ui full 1,180 個<br>• Gallery 304 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、inputs 單一 feature 檢查 | PASS |
