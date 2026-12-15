# ROADMAP 176 — about_dialog 和 bottom_sheet 套用 `open`

2026-12-15。基底 `master` @ `1fa1595`，#200 合併後 rebase 到 `6a8eb09`。分支 `sdk/roadmap-176-open`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描（`about_dialog.open`、`bottom_sheet.open`）。

## 變更

| 元件 | 之前 | 現在 |
|---|---|---|
| about_dialog | `open` 預設 false，但不管有沒有開，都畫出完整的對話框 | 關閉時是一個空的 column（保留 key、不佔空間）；開啟時跟以前一樣 |
| bottom_sheet | 同上 | 同上 |

這跟 drawer、mobile_drawer、lightbox 一致：它們關閉時都只留一個小的關閉狀態。

**行為改變**：沒有呼叫 `.open(true)` 的程式，原本看得到內容，現在什麼都不會顯示。Gallery 兩個範例本來就有 `.open(true)`，不受影響；examples 裡沒有用到這兩個元件。記在 MIGRATION M40。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 兩個元件各新增一個測試，檢查關閉時是空的 keyed column。既有測試補上 `.open(true)`；mobile contract 測試記錄的預設形狀改成 0 個子節點 |
| Mutation | 以下 4 種改動都會讓測試失敗：兩個元件各自「永遠開啟」和「永遠關閉」 |
| 畫面 | Gallery 的範例都是開啟狀態，畫面不變；Gallery 298 個測試通過 |
| 測試數量（rebase 後） | • workspace 2,709 個<br>• acmeui-ui full 1,156 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、overlay 和 mobile 單一 feature 檢查 | PASS |
