# ROADMAP 190 — About 卡片的 app icon 改成方塊；版本號改用 muted 文字

2026-12-15。基底 `master` @ `f726cc2`，#214 合併後 rebase 到 `c8023e2`。分支 `sdk/roadmap-190-about-icon`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 189 截圖時看到的 Overlay 頁 About card。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| App icon（名稱的第一個字母） | `Interactive` card，被 column 拉成整列寬，加上類似焦點的藍框，看起來像一個裡面寫著「A」的輸入框 | 和 avatar 一樣：48 × 48、圓角 12 的 Muted 方塊，字母置中、字級 20 |
| 版本號 | 一般文字 | MutedForeground（次要文字） |

子節點的數量和順序不變（icon、名稱、版本、說明、credits、Close），所以不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增一個測試，檢查 icon 的 variant、寬、高、圓角、置中、字母字級，以及版本號的顏色 |
| Mutation | 以下 5 種改動都會讓測試失敗：<br>• icon 仍是 Interactive<br>• 不設寬度<br>• 不設字級<br>• 版本號不是 muted<br>• 字母不置中 |
| 畫面 | 看過 Overlay 頁 About card 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,725 個<br>• acmeui-ui full 1,172 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、overlay 單一 feature 檢查 | PASS |
