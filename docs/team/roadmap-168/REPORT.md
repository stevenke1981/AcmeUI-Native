# ROADMAP 168 — tag_input 的標籤和 toggle_button

2026-12-15。基底 `master` @ `a451537`，#192 合併後 rebase 到 `d597aea`。分支 `sdk/roadmap-168-tag-toggle`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 167 截圖時看到的問題，以及 ROADMAP 160 的欄位掃描（`max_tags`）。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| tag_input 的標籤 | 每個標籤是一個不會畫背景的 row，文字和刪除按鈕分開排列 | 每個標籤是一個 Muted card（padding 4），裡面放文字和 Subtle XS 的刪除按鈕；刪除按鈕的名稱和訊息不變 |
| tag_input 的 placeholder | 沒有標籤時，顯示一般顏色的 label | 改用 MutedForeground |
| `max_tags` | 沒有作用 | 不為 0 且標籤數已達上限時，停用輸入框 |
| toggle_button 的按下狀態 | 只用顏色表示有沒有按下 | 也回報給無障礙工具（`with_accessibility_toggled`） |
| Gallery 的 toggle_button | 被 column 拉成整列寬度 | 外面包一層 row，只佔按鈕自己的寬度 |

樹狀結構的變動記在 MIGRATION M34。按鈕在 column 裡被拉寬是一般 flex 的行為，所以這部分只改 Gallery 範例，沒有改函式庫。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • 4 種 `max_tags` 值下，輸入框有沒有停用<br>• 刪除按鈕的樣式、大小、名稱和訊息<br>• placeholder 的顏色<br>• toggle_button 的按下狀態<br>• 既有的標籤測試改成檢查 Muted card |
| Mutation | 以下 6 種改動都會讓測試失敗：<br>• `max_tags` 為 0 也停用<br>• 用 `>` 取代 `>=`<br>• 標籤改用 Outlined<br>• 刪除按鈕改用 Secondary<br>• placeholder 不變淡<br>• 不回報按下狀態 |
| 畫面 | 看過 Inputs 頁 tag_input 和 toggle_button 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,690 個<br>• acmeui-ui full 1,138 個<br>• Gallery 297 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、inputs 單一 feature 檢查 | PASS |
