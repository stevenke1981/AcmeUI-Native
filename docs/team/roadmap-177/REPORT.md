# ROADMAP 177 — list item 可點選、可停用，list 的 size 有作用

2026-12-15。基底 `master` @ `3fb59de`，#201 合併後 rebase 到 `319a0cf`。分支 `sdk/roadmap-177-list`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描（`ListItemBuilder.disabled`、`on_click`，`ListBuilder.size`）。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| `on_click` | 沒有作用 | 啟用中的 item，整列點下去會送出 `on_click` |
| `disabled` | 沒有作用 | 不送出 `on_click`，標題和 description 都用 DisabledForeground |
| `selected` | 只多一個勾勾 | 也標示無障礙的 selected 狀態 |
| description | 跟標題同色 | 用 MutedForeground |
| list 的 `size` | 沒有作用 | 決定每個 item 的 padding：Sm 2、Md 4、Lg 6、Xl 8；單獨使用的 item 維持 4 |
| Gallery | list 只有兩個一般項目 | 多一個 disabled 的「Spam · 垃圾郵件」 |

樹狀結構沒變（item 仍然是 row，裡面是 label），所以不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 3 個測試：<br>• 啟用時送出訊息、description 變淡；停用時不送、文字用 disabled 顏色<br>• selected 的無障礙狀態<br>• 4 種 size 在 Plain、Bordered 兩種 list 的 padding |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• 停用時照樣送訊息<br>• 從不送訊息<br>• 不標示 selected<br>• description 不變淡<br>• 停用時文字不變色<br>• Lg 的 padding 改成 4<br>• Plain list 不套用 size |
| 畫面 | 看過 Foundations 頁 list 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,712 個<br>• acmeui-ui full 1,159 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、foundations 單一 feature 檢查 | PASS |
