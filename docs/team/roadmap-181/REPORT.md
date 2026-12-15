# ROADMAP 181 — descriptions 的 `column` 有作用

2026-12-15。基底 `master` @ `3fb59de`，#205 合併後 rebase 到 `12d9c5e`。分支 `sdk/roadmap-181-descriptions`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描（`DescriptionsBuilder.column`）。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| `column` | 沒有作用，每組「名稱：值」各佔一列 | `column(n)` 時每 n 組排成一列，組與組之間 16 px；最後一列可以不滿 |
| `column(1)`（預設） | 每組一列 | 不變，樹狀結構也完全一樣 |
| `column(0)` | — | 當成 1 |
| Gallery | 兩組各一列 | 改成 `.column(2)`，兩組排在同一列 |

這和 checkbox_cards 的 `columns` 不同：descriptions 的預設是 1，讓它生效不會改變任何沒設定 `column` 的畫面，所以直接做了。只有設了 `column(n > 1)` 的程式會多一層 row，記在 MIGRATION M42。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增一個測試，檢查 `column` 為 1、2、3、0 時每一列的項目數，以及第二組的內容 |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• 固定一欄<br>• 0 不換成 1（迴圈跑不完，測試程式中止）<br>• 固定每列兩組<br>• 一欄時也多包一層 row |
| 畫面 | 看過 Foundations 頁 descriptions 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,717 個<br>• acmeui-ui full 1,164 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、foundations 單一 feature 檢查 | PASS |
