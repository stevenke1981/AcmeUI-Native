# ROADMAP 182 — taskbar 套用 `height`，系統匣靠右

2026-12-15。基底 `master` @ `3fb59de`，#206 合併後 rebase 到 `d26c0bc`。分支 `sdk/roadmap-182-taskbar`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描（`TaskbarBuilder.height`）。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| `height` | 沒有作用（預設 40） | 工作列至少有 `height` 高，內容垂直置中 |
| 系統匣前的 spacer | 一個空的 row，寬度 0，系統匣緊接在視窗按鈕後面 | `flex_1`，會撐開，把系統匣推到右邊 |
| 按鈕 | 沿用 row 的預設對齊 | 垂直置中 |

預設的 40 比內容（36 px 按鈕加上 padding 8）矮，所以預設畫面不變；Gallery 的 taskbar 沒有系統匣圖示，畫面也一樣。樹狀結構沒變，不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增一個測試，檢查最小高度、垂直置中、按鈕置中，以及 spacer 的 `flex_grow` |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• 高度固定 40<br>• 不垂直置中<br>• spacer 不撐開<br>• 按鈕不置中 |
| 畫面 | 看過 Layout 頁 desktop catalog 裡 taskbar 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,718 個<br>• acmeui-ui full 1,165 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、desktop 單一 feature 檢查 | PASS |
