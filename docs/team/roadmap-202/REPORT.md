# ROADMAP 202 — stepper 用 chevron 串起步驟，並依進度上色

2026-12-16。基底 `master` @ `8cbc43f`，#226 合併後 rebase 到 `3281162`。分支 `sdk/roadmap-202-stepper`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 201 期間看到的 Layout 頁 catalog `stepper`。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 步驟之間 | 一個 `separator()`；放在 row 裡寬度是 0，看不到 | 一個 14px、muted 的 ChevronRight |
| 目前步驟 | 前面加一個 ChevronRight 當標記，所以畫面讀起來是「Cart › Pay Done」 | 沒有標記，文字用 Primary，仍回報 `current: step` |
| 已完成的步驟 | 一般文字 | 不變 |
| 還沒到的步驟 | 一般文字 | MutedForeground |

畫面現在是「Cart › Pay › Done」，看得出目前在哪一步。

**樹狀結構改變**（記在 MIGRATION M48）：

- 子節點是「步驟、chevron、步驟……」交錯排列；
- n 個步驟有 2n − 1 個子節點；
- 之前是每個間隔一個 separator，目前步驟前面多一個 icon。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `steps_are_joined_by_chevrons_and_coloured_by_progress`（4 步、目前在第 2 步：顏色依序是一般、primary、muted、muted，每個間隔都是 chevron）。既有的 3 個測試改成新的子節點數量和位置 |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• 目前步驟不是 primary<br>• 之後的步驟不是 muted<br>• 第一個間隔沒有 chevron<br>• 不回報 current |
| 畫面 | 看過 Layout 頁 catalog `stepper` 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,734 個<br>• acmeui-ui full 1,178 個<br>• Gallery 301 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、layout 單一 feature 檢查 | PASS |
