# ROADMAP 163 — number_input 的範圍和步進按鈕

2026-12-15。基底 `master` @ `412ae6d`，#187 合併後快轉到 `6d6bcc5`。分支 `sdk/roadmap-163-number-input`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| `min` / `max` | 沒有作用 | 先排好大小；不是有限數值時改用 0 到 100 |
| 顯示的值 | 原樣顯示 | 夾在範圍內再顯示，置中、至少 32 px 寬；不是有限數值時顯示 min |
| 步進按鈕 | 「−」「+」文字按鈕 | Minus、Plus 圖示按鈕，無障礙名稱仍是 Decrease、Increase |
| 停用 | `disabled` 沒有作用 | 到達下限停用減號、到達上限停用加號；disabled 時兩個都停用 |

`step` 和 `on_change` 仍然沒有用到：步進訊息要帶出新的值，得先決定公開 API。

## 截圖時看到的問題

- **password_input**：
  - 眼睛切換按鈕寫的是 `\u{1f441}`，Noto Sans 沒有這個字。cmap 掃描只讀字面字元，不會解開 `\u{..}` 跳脫，所以之前沒抓到。
  - 輸入框本身看不出外框。
- **pin_input**：空格子非常窄。

這兩個都已記到 todos。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 7 種組合的值、上下限、disabled，以及按鈕的圖示和名稱 |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• 下限不停用<br>• 上限不停用<br>• 值不夾在範圍內<br>• 不排 min / max 的大小<br>• 忽略 disabled<br>• 加號用錯圖示<br>• NaN 改顯示 max |
| 畫面 | 看過 Inputs 頁 number_input 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量 | • workspace 2,683 個<br>• acmeui-ui full 1,131 個<br>• Gallery 297 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、inputs 單一 feature 檢查 | PASS |
