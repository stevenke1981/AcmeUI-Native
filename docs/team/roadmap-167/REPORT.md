# ROADMAP 167 — search_input 和 textarea

2026-12-15。基底 `master` @ `938ef84`，#191 合併後 rebase 到 `a451537`。分支 `sdk/roadmap-167-search-textarea`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描，以及 ROADMAP 163 截圖時看到的問題。

## 變更

| 元件 | 之前 | 現在 |
|---|---|---|
| search_input 輸入框 | 寬度自動的 row 把它壓到沒有寬度，畫面上只看到搜尋圖示 | row 佔滿整列，輸入框撐滿剩下的寬度（跟 input_group 的做法一樣） |
| search_input 的 `disabled`、`on_input` | 沒有作用 | `disabled` 傳給輸入框；`on_input` 照 input_group 的方式，設成輸入框的變更訊息 |
| textarea 大小 | 高度跟著內容走，`rows` 沒有作用 | 佔滿寬度；最小高度是 `rows` 行，每行 20 px 加上上下 padding，至少 1 行 |
| textarea 文字顏色 | 提示文字和一般文字一樣深，`disabled` 沒有作用 | 提示文字、停用時的文字改用 MutedForeground |

textarea 的 `on_input` 在文件上已經註明「目前不會送出」，這次不改。

## 截圖時看到的問題

已記到 todos：

- tag_input 的標籤文字和刪除按鈕分開排列，看起來不像一個標籤。
- toggle_button 被拉成整列寬度。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • search_input：row 寬度、輸入框的 flex，以及 `disabled` 和 `on_input` 有傳下去或預設沒有<br>• textarea：3 種行數、值和停用組合下的寬度、最小高度和文字顏色 |
| Mutation | 以下 8 種改動都會讓測試失敗：<br>• 不傳 `on_input`<br>• 不傳 `disabled`<br>• 拿掉 flex<br>• 拿掉 row 的寬度<br>• 停用時文字不變淡<br>• 0 行時不補成 1 行<br>• 固定高度<br>• 提示文字不變淡 |
| 畫面 | 看過 Inputs 頁 search_input 的淺色和深色畫面，以及 textarea 的淺色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,688 個<br>• acmeui-ui full 1,136 個<br>• Gallery 297 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、inputs 單一 feature 檢查 | PASS |
