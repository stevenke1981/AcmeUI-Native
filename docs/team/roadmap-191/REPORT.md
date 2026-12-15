# ROADMAP 191 — drawer 關閉時的提示改成小方塊

2026-12-15。基底 `master` @ `f726cc2`，#215 合併後 rebase 到 `ce963bb`。分支 `sdk/roadmap-191-drawer-indicator`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 189 截圖時看到的 Overlay 頁 Drawer。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 關閉時的提示（Menu icon） | Muted card，padding 4，被 column 拉成整列寬的長條 | 32 × 32、圓角 6 的 Muted 方塊，icon 置中 |

樹狀結構不變（一個帶 key 的 card，裡面一個 Menu icon），所以不需要 MIGRATION。

這個提示沒有訊息，不能點；要不要讓它可以開啟 drawer（例如加一個 `on_open`），牽涉公開 API，留給 owner 決定。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增一個測試，檢查提示的寬、高和兩個方向的置中 |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• 不設寬度<br>• 不設高度<br>• 垂直不置中<br>• 水平不置中 |
| 畫面 | 看過 Overlay 頁 Drawer 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,726 個<br>• acmeui-ui full 1,173 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、overlay 單一 feature 檢查 | PASS |
