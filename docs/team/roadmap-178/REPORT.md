# ROADMAP 178 — accordion 標題加上 chevron，展開的內容縮排

2026-12-15。基底 `master` @ `3fb59de`，#202 合併後 rebase 到 `f726cc2`。分支 `sdk/roadmap-178-accordion`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 177 截圖時看到的 Foundations 頁 accordion。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 標題 | 只有文字，看不出這一段是展開還是收合 | 前面加上 chevron：展開時向下、收合時向右，和 collapsible 一樣 |
| 展開的內容 | 直接貼在標題下面，和頁面左緣對齊 | 放進 padding 8 的 column |

標題文字仍然置中：這是 button 的對齊方式，要靠左對齊得改 button 本身。section 也沒有切換訊息，標題按下去不會送任何東西；要加的話是新的公開 API。

樹狀結構的變動記在 MIGRATION M41。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增一個測試，檢查展開和收合的 chevron，以及內容的縮排和內容本身 |
| Mutation | 以下 3 種改動都會讓測試失敗：<br>• 展開時也向右<br>• 沒有縮排<br>• chevron 放到後面 |
| 畫面 | 看過 Foundations 頁 accordion 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,713 個<br>• acmeui-ui full 1,160 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、foundations 單一 feature 檢查 | PASS |
