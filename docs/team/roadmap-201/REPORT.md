# ROADMAP 201 — Gallery painter 把 ScrollView 的內容裁在 viewport 內

2026-12-16。基底 `master` @ `8cbc43f`，#225 合併後 rebase 到 `3e1d3d8`。分支 `sdk/roadmap-201-scroll-clip`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 200 期間看到的 Layout 頁 Scroll 區塊。

## 變更

| 項目 | SDK `painter_bridge` | Gallery（之前） | Gallery（現在） |
|---|---|---|---|
| ScrollView 的子節點 | 用 `with_clip` 裁在 viewport 內 | 沒有特別處理，子節點畫到 viewport 外面：<br>• 「40 px viewport」範例三行全部顯示<br>• 內層的 Line 1–8 壓到下一段「Sidebar」的標題上 | 子節點包在 viewport 的 `with_clip` 裡 |

Painter push clip 時會和目前的 clip 取交集，所以子節點自己的 clip（label、按鈕）也會留在 viewport 內。

一開始也同步縮小了 Gallery 自己的 `cx.clip`，但 mutation 顯示那一層拿掉也沒有差別，所以最後只保留 painter 的 clip。

這次只處理裁切。Gallery 的內層 ScrollView 沒有自己的捲動位移（一律從頂端開始），這點和之前一樣。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `scroll_clip_tests`：在淺色和深色下畫一個 40px viewport、6 行文字的 ScrollView，後面接一個 label。從 Scene 的 clip stack 確認：<br>• 只有 viewport 內的行可見<br>• 確實有行被裁掉<br>• 後面的 label 仍然可見 |
| Mutation | 以下 2 種改動都會讓測試失敗：<br>• 拿掉 ScrollView 分支<br>• clip 比 viewport 高 400px |
| 畫面 | 看過 Layout 頁 Scroll 區塊的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,733 個<br>• acmeui-ui full 1,177 個<br>• Gallery 301 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
