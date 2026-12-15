# ROADMAP 173 — Foundations 元件的外框和 padding

2026-12-15。基底 `master` @ `d89c6a3`，#197 合併後 rebase 到 `1fa1595`。分支 `sdk/roadmap-173-foundations-chrome`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 172 截圖時看到的 Foundations catalog 問題。

## 變更

| 元件 | 之前 | 現在 |
|---|---|---|
| callout | 沒有 padding 的 Plain card，文字貼著邊 | Muted card，padding 12 |
| notice | 同上 | Outlined card，padding 8 |
| chip | 單純一個 label，沒有任何外框 | Muted 膠囊（圓角 999、padding 4） |
| kbd | 12 px 的 label，沒有外框 | 12 px label 放進 Outlined 小框（圓角 4、padding 4） |
| kbd_combo | 「[Ctrl] + [Shift] + [P]」，用方括號代替按鍵外框 | 每個按鍵都是 kbd 小框，中間用「+」連接 |
| avatar | Plain card（不會畫東西）加上一個貼在左上角的 label | Muted 圓形（圓角是尺寸的一半），名字縮寫置中 |
| Gallery 的 chip、kbd | 被 column 拉成整列寬 | 外面包一層 row |

樹狀結構的變動記在 MIGRATION M37。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 6 個元件各自檢查 card 樣式、padding 或圓角，以及裡面的內容；kbd 和 avatar 的既有測試改成從 card 裡面讀 label |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• callout 沒有 padding<br>• notice 改用 Plain<br>• chip 沒有圓角<br>• kbd 改用 Plain<br>• kbd_combo 放回方括號<br>• avatar 圓角改成 4<br>• avatar 改用 Plain |
| 畫面 | 看過 Foundations 頁的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,703 個<br>• acmeui-ui full 1,150 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、foundations 單一 feature 檢查 | PASS |
