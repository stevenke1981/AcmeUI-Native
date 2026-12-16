# ROADMAP 210 — RadioCards、CheckboxCards 的選項標題靠左

2026-12-16。基底 `master` @ `12d9c5e`，#234 合併後 rebase 到 `1ae28f6`。分支 `sdk/roadmap-210-option-titles`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 209 期間看到的 Inputs 頁畫面。

## 變更

| 元件 | 之前 | 現在 |
|---|---|---|
| `radio_cards` 有 `on_select` 時 | 選項標題按鈕是整列寬、文字置中；下方說明靠左，兩者對不齊 | 標題按鈕 `text_align(Left)`，和下方說明從同一個左邊開始 |
| `checkbox_cards` 有 `on_toggle` 時 | 同上 | 同上 |

樹狀結構不變（只改按鈕的 `style.text_align`），不需要 MIGRATION。沒有 handler 的選項原本就是靠左的 label，不受影響。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 既有的兩個測試加上斷言：<br>• radio_cards 每個選項按鈕都是 `TextAlign::Left`<br>• checkbox_cards 每個選項按鈕都是 `TextAlign::Left` |
| Mutation | 以下 2 種改動都會讓測試失敗：<br>• radio_cards 改回置中<br>• checkbox_cards 改回置中 |
| 畫面 | 看過 Inputs 頁 RadioCards、CheckboxCards 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,746 個<br>• acmeui-ui full 1,184 個<br>• Gallery 304 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、inputs 單一 feature 檢查 | PASS |
