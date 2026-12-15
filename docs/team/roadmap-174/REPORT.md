# ROADMAP 174 — dock 的分頁標示目前頁，可關閉的分頁有關閉按鈕

2026-12-15。基底 `master` @ `1fa1595`，#198 合併後 rebase 到 `f03df9c`。分支 `sdk/roadmap-174-dock`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描（dock panel 的 `closable`、`on_close`）。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 分頁 | 一排沒有外框的 label，看不出哪一頁是目前頁 | 每個分頁是一個小 card：目前頁用 Muted 底，並標示為 selected；其他分頁用淡色文字 |
| `closable`、`on_close` | 沒有作用 | 可關閉的分頁多一個 Close 按鈕，無障礙名稱是「Close 分頁名稱」，按下會送出 `on_close` |
| 內容 | 直接放在分頁下面，沒有邊界 | 放進 Outlined 框，padding 8 |

欄位掃描說 `title`、`child` 沒有作用，其實不正確：掃描只看 builder 自己的程式碼，沒看到 dock 會讀這兩個欄位，所以是誤報。

樹狀結構的變動記在 MIGRATION M38。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增一個測試，檢查：<br>• 目前頁和其他分頁的 card 樣式、selected 狀態和文字顏色<br>• 不可關閉的分頁沒有按鈕<br>• Close 按鈕的名稱和送出的訊息<br>• 內容放在 Outlined 框裡 |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• 目前頁改用 Plain<br>• 每個分頁都標示 selected<br>• 其他分頁不用淡色<br>• 不畫 Close 按鈕<br>• Close 按鈕不送訊息<br>• Close 按鈕名稱不帶分頁名稱<br>• 內容框改用 Plain |
| 畫面 | 看過 Layout 頁 desktop catalog 裡 dock 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,704 個<br>• acmeui-ui full 1,151 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、desktop 單一 feature 檢查 | PASS |
