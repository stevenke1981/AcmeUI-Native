# ROADMAP 198 — radio_cards 和 checkbox_cards 的說明文字改用 muted

2026-12-15。基底 `master` @ `8cbc43f`，#222 合併後 rebase 到 `3dd1364`。分支 `sdk/roadmap-198-card-descriptions`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 197 期間看到的 Inputs 頁 RadioCards。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 選項卡片的說明（`description`） | 一般文字顏色，和標題一樣醒目 | MutedForeground（次要文字），和 list、image_view 的說明一致 |

兩個元件共用一個新的內部輔助函式 `foundations::icon::option_description`（`pub(crate)`），就放在既有的 `marked_label` 旁邊，不是公開 API。這樣 checkbox_cards 的 production 程式碼不會出現顏色型別：它有一個 source guard 測試，禁止 production 程式碼出現「Color」字串。

兩個測試用的 legacy tree 複本也跟著改，passive 的樹比對仍然成立。樹狀結構不變，不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 兩個元件既有的說明測試增加顏色檢查（MutedForeground） |
| Mutation | 以下 3 種改動都會讓測試失敗：<br>• 輔助函式用 Foreground<br>• checkbox_cards 的 production 改回一般 label<br>• radio_cards 的 production 改回一般 label |
| 畫面 | 看過 Inputs 頁 RadioCards 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,731 個<br>• acmeui-ui full 1,177 個<br>• Gallery 299 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、inputs 和 foundations 單一 feature 檢查 | PASS |
