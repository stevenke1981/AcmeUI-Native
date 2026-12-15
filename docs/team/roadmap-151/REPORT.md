# ROADMAP 151 — time_picker 的上下箭頭

2026-12-15。基底 `master` @ `f9d1811`，分支 `sdk/roadmap-151-time-picker-icons`。執行模式：Claude Opus 5.5 單一寫入者。來源：150 補上 `ChevronUp` 之後，todos 裡的 time_picker 項目。

## 變更

- **上下按鈕**：展開時的 4 個按鈕改成只有圖示的按鈕，分別是 ChevronUp 和 ChevronDown，取代原本的「▲」「▼」文字。螢幕閱讀器念的名稱不變，仍然是「Increase hour」「Decrease hour」「Increase minute」「Decrease minute」。
- **冒號對齊**：展開後那一列改成垂直置中。第一次截圖時冒號貼在頂端，沒有和數字對齊，這是原本就有的問題。

公開 API 沒有改變。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 4 個按鈕的文字都是空的，圖示和名稱依序正確；展開的那一列設為置中 |
| Mutation | 以下 2 種改動都會讓測試失敗：<br>• 分鐘的向下按鈕改成 ChevronUp<br>• 拿掉置中 |
| 畫面 | Gallery 平常只顯示收合狀態，所以我暫時把它改成 `.open(true)`，看過淺色和深色的畫面，置中後再看一次淺色，之後已還原 catalog 和 golden 測試檔。golden 截圖沒有變 |
| 測試數量 | • workspace 2,662 個<br>• acmeui-ui full 1,113 個<br>• Gallery 294 個<br>• SDK consumer 31 個 |
| 單一 feature 檢查 | 8 個都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 後續

- **選取標記**：sidenav、sidebar（沒有圖示的項目）和 anchor 用「▸ 」標示目前的項目，未選取的項目用空白補齊寬度。
- **視窗元件**：title_bar、window_controls、resize_handle、drag_region 和 resizable 的符號。
- **其他**：input_otp、lightbox、radial 圖表、pull_to_refresh 的符號。
