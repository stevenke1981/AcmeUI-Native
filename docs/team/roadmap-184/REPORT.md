# ROADMAP 184 — image_view 的佔位框撐滿外框

2026-12-15。基底 `master` @ `6a8eb09`，#208 合併後 rebase 到 `89632ed`。分支 `sdk/roadmap-184-image-view`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 182 截圖時看到的 Layout 頁 image_view。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 佔位框 | 一張沒有 padding 的 Outlined card，只包住文字，外框剩下的部分是空白 | card 撐滿 `width` × `height`，padding 8，內容垂直、水平置中 |
| 圖示 | 沒有 | 最上面一個 20 px 的淡色 Image 圖示，表示這裡是圖片 |
| description | 跟標題同樣大小和顏色，在 160 px 的框裡會碰到邊框 | 12 px 的 caption 字級、MutedForeground |

`fit` 仍然沒有作用：目前沒有真正畫圖片，等繪製端支援圖片後才有意義。

樹狀結構從「card 裡放 label」改成「card 裡放圖示、label」，記在 MIGRATION M43。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增一個測試，檢查：<br>• padding<br>• 撐滿寬高<br>• 置中<br>• 圖示<br>• description 的字級和顏色 |
| Mutation | 以下 5 種改動都會讓測試失敗：<br>• 沒有 padding<br>• 不撐滿高度<br>• 不垂直置中<br>• description 不用 caption 字級<br>• description 不變淡 |
| 畫面 | 看過 Layout 頁 desktop catalog 裡 image_view 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,720 個<br>• acmeui-ui full 1,167 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、desktop 單一 feature 檢查 | PASS |
