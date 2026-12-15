# ROADMAP 164 — password_input 的輸入框、遮罩和眼睛圖示

2026-12-15。基底 `master` @ `6d6bcc5`，#188 合併後快轉到 `7003cbe`。分支 `sdk/roadmap-164-password-input`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 163 截圖時看到的問題。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 輸入框 | 寬度自動的 row 把它壓到沒有寬度，畫面上看不到 | row 佔滿整列，輸入框撐滿剩下的寬度，外框畫得出來 |
| 遮罩 | 不管值多長都顯示 6 個點；空值也顯示 6 個點，看不到 placeholder | 每個字元一個「•」（依字元數計算，不是位元組）；空值不顯示點，placeholder 看得到 |
| `password` 標記 | 只有隱藏且空值時才設定 | 只要是隱藏狀態就設定 |
| 切換按鈕 | 「👁」文字，Gallery 字型沒有這個字，畫成缺字方框 | Eye 圖示，顯示密碼時改成 EyeOff；無障礙名稱「Show password」和切換狀態不變 |

樹狀結構的變動記在 MIGRATION M33。

## 缺字掃描

原本的 cmap 掃描只讀字面字元，不會解開 `\u{..}` 跳脫，所以漏掉了 `\u{1f441}`。改成會先解開跳脫再比對後，重新掃描 `acme-ui`、`acme-widgets` 和 Gallery 的原始碼，結果如下：

- 只有 password_input 這一處是真的會畫到畫面上的缺字。
- 其他結果都已經有紀錄：
  - `vector_icon` 裡的是圖示的純文字替代；
  - `icon_char` 和 `glyph` 只給呼叫端自己的文字使用；
  - sidebar 的「▸」是刻意保留的；
  - Gallery 的全形標點交給 CJK 字型處理。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • 遮罩依字元數（「密碼ab」是 4 個點）<br>• 空值時顯示 placeholder<br>• row 寬度和輸入框的 flex<br>• 隱藏和顯示時各自的圖示和 `password` 標記 |
| Mutation | 以下 6 種改動都會讓測試失敗：<br>• 固定 6 個點<br>• 依位元組數計算點數<br>• 不設 `password` 標記<br>• 拿掉 flex<br>• 拿掉 row 的寬度<br>• 兩種狀態都用 Eye |
| 畫面 | 看過 Inputs 頁 password_input 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量 | • workspace 2,684 個<br>• acmeui-ui full 1,132 個<br>• Gallery 297 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、inputs 單一 feature 檢查 | PASS |
