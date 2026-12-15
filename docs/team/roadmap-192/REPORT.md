# ROADMAP 192 — backdrop 的內容置中在 scrim 上

2026-12-15。基底 `master` @ `f726cc2`，#216 合併後 rebase 到 `5df71f7`。分支 `sdk/roadmap-192-backdrop-center`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 191 截圖時看到的 Overlay 頁 catalog `backdrop` 預覽。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| backdrop 的內容（例如「Loading」） | stack 的直接子節點，畫在左上角，和 scrim 底下的內容疊在一起（Gallery 裡「Page behind」和「Loading」重疊） | 包進一個填滿的 column（key `{id}_content`），水平和垂直都置中 |
| Gallery catalog 註解 | 「`backdrop` 不畫 scrim、主題沒有 scrim token」 | 刪掉；ROADMAP 128 之後這段已經不對 |

內容多包了一層 column，樹狀結構有變，記在 MIGRATION M47。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | `backdrop_with_child` 增加檢查：內容在一個寬高 100%、兩個方向都置中的 column 裡 |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• 水平不置中<br>• 垂直不置中<br>• 高度不填滿<br>• 不包 column |
| 畫面 | 看過 Overlay 頁 catalog `backdrop` 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,726 個<br>• acmeui-ui full 1,173 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、overlay 單一 feature 檢查 | PASS |
