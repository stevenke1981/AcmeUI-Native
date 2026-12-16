# ROADMAP 211 — mobile_list_item 的尾端圖示置中、說明變淡

2026-12-16。基底 `master` @ `9959697`，#235 合併後 rebase 到 `a9e7547`。分支 `sdk/roadmap-211-list-item`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 210 期間看到的 Mobile 頁 Mobile List Items。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 尾端圖示（chevron、info） | 列沒有設定交叉軸對齊，圖示貼在頂端，和標題同一行 | 列 `items_center`，圖示在整列高度的中央 |
| 說明（detail） | 和標題同樣的顏色 | MutedForeground，和標題區分開（與 ROADMAP 198、199 的選項說明一致） |

樹狀結構不變，只改了列的 `align_items` 和說明 label 的 `text_color`，不需要 MIGRATION。

`swipe_actions` 的內容也是 `mobile_list_item`，所以 Mobile 頁 Swipe Actions 的說明行一起變淡。Gallery golden `mobile_start_light.png` 因此有 1,496 個像素不同（範圍 (238, 338)–(542, 353)，只有說明那一行），已更新 golden。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 既有的兩個測試加上斷言：<br>• 列的 `align_items` 是 Center；標題沒有設定文字顏色、說明是 MutedForeground<br>• 在 180／320／640 寬度下，尾端圖示的中線和列的中線相差小於 1px |
| Mutation | 以下 2 種改動都會讓測試失敗：<br>• 拿掉 `items_center`<br>• 說明改回 Foreground |
| 畫面 | 看過 Mobile 頁 Mobile List Items 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；更新了 `mobile_start_light.png`，比對過新舊兩張的差異區域 |
| 測試數量（rebase 後） | • workspace 2,746 個<br>• acmeui-ui full 1,184 個<br>• Gallery 304 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、mobile 單一 feature 檢查 | PASS |
