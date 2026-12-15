# ROADMAP 179 — hero 置中、link 底線

2026-12-15。基底 `master` @ `3fb59de`，#203 合併後 rebase 到 `0e5302e`。分支 `sdk/roadmap-179-hero-link`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描（`HeroBuilder.centered`、`LinkBuilder.underline`）。

## 變更

| 元件 | 之前 | 現在 |
|---|---|---|
| hero | `centered` 預設是 true，文件也寫「centered Column」，但標題、副標題和按鈕都靠左 | `centered` 時內容置中；設成 false 維持靠左 |
| link | `underline` 沒有作用 | 靜態 link（沒有 `on_click`）設 `underline(true)` 時畫出底線。可點的 link 是 Ghost 按鈕，按鈕沒有底線的樣式，所以維持原樣 |
| Gallery | 沒有 link 範例 | 在 hero 前面加上一般和加底線的靜態 link 各一個；catalog 項目數從 22 改成 23 |

**行為改變**：沒有呼叫 `.centered(false)` 的 hero 現在會置中（這本來就是預設值）。樹狀結構沒變，不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 2 個測試：hero 在 centered 為 true、false 時的對齊；link 在 underline 為 true、false 時的 decoration |
| Mutation | 以下 4 種改動都會讓測試失敗：兩個元件各自「永遠套用」和「永遠不套用」 |
| 畫面 | 看過 Foundations 頁 hero 和 link 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,715 個<br>• acmeui-ui full 1,162 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、foundations 單一 feature 檢查 | PASS |
