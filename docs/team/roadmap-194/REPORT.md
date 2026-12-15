# ROADMAP 194 — dialog 類 overlay 的內容加上內距

2026-12-15。基底 `master` @ `0e5302e`，#218 合併後 rebase 到 `9a656d8`。分支 `sdk/roadmap-194-dialog-inset`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 193 讓 Gallery 畫出 inline dialog 的面板之後，看到 command_palette 的內容緊貼面板邊緣。

## 變更

| 元件 | 之前 | 現在 |
|---|---|---|
| `command_palette` | 內容 column 沒有內距；`dialog` 本身也不加內距（SDK 的 dialog 版面只設寬高），所以標題、搜尋框和指令都貼著面板邊緣 | 內容 column 四邊各 16px 內距 |
| `confirm_dialog` | 同上 | 同上 |
| `modal` | 同上 | 同上 |

內距值是 overlay 模組內部的常數 `DIALOG_INSET`（`pub(crate)`），不是公開 API。樹狀結構不變，不需要 MIGRATION。

還沒處理：modal 的關閉按鈕緊接在標題後面，沒有推到最右邊。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `overlay::dialog_inset_tests`，檢查三個元件的內容 column 內距都是 16 |
| Mutation | 三個元件各自拿掉內距，都會讓測試失敗 |
| 畫面 | 看過 Overlay 頁 command_palette 和 Modal demo 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,728 個<br>• acmeui-ui full 1,174 個<br>• Gallery 299 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、overlay 單一 feature 檢查 | PASS |
