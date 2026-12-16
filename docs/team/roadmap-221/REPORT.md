# ROADMAP 221 — file_upload 說明和 text_field 輔助文字變淡

2026-12-16。基底 `master` @ `9699143`，分支 `sdk/roadmap-221-muted-hints`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Inputs 頁時發現。

## 變更

- **`file_upload`：** `hint`（例如「PNG or PDF, up to 10 MB」）原本用 Foreground，和按鈕文字一樣顯眼。現在改用 MutedForeground，和其他次要文字一致，例如 ROADMAP 209–213 改過的說明文字。
- **`text_field`：** `helper_text` 的可見文字也改用 MutedForeground。它仍然會被讀出，也仍然是輸入框的 description。

只改了 Label 的 `text_color`，樹狀結構、key 和訊息都不變，所以不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • `file_upload_builds_trigger_and_hint` 新增檢查：說明的文字和淡色<br>• `text_field_builds_a_real_text_input` 新增檢查：輔助文字是淡色 |
| Mutation | 2 個都被抓到：兩處分別改回 Foreground |
| Gallery | 淺色和深色畫面都看過：file_upload 的說明變淡；三張 golden 截圖都沒變 |
| 測試數量 | • workspace 2,762 個<br>• acmeui-ui full 1,197 個<br>• Gallery 307 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
