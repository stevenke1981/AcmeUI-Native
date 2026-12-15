# ROADMAP 165 — pin_input 的格子大小和停用狀態

2026-12-15。基底 `master` @ `7003cbe`，#189 合併後快轉到 `6e3dad5`。分支 `sdk/roadmap-165-pin-input`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 163 截圖時看到空格子非常窄。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 格子 | 大小跟著內容走；空格子只有一個空 label，縮到只剩 padding | 跟 input_otp 一樣，每格固定 40×48、數字置中；空格子不放任何東西 |
| 停用 | `disabled` 沒有作用 | 每格都用 Outlined 外框，數字改用 MutedForeground |

`on_change` 和 `on_complete` 要接上輸入事件、帶出新的值才有意義，留給帶值訊息的 API 決定。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 啟用和停用兩種狀態下，檢查每格的大小、外框樣式、數字和顏色，以及空格子沒有內容；原本 5 個測試保留 |
| Mutation | 以下 6 種改動都會讓測試失敗：<br>• 停用時外框不變<br>• 停用時數字不變淡<br>• 寬度用錯<br>• 拿掉高度<br>• 遮罩時不顯示「•」<br>• 空格子放 label |
| 畫面 | 看過 Inputs 頁 pin_input 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（快轉後） | • workspace 2,685 個<br>• acmeui-ui full 1,133 個<br>• Gallery 297 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、inputs 單一 feature 檢查 | PASS |
