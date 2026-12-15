# ROADMAP 175 — tag 依 tone 或自訂顏色填色

2026-12-15。基底 `master` @ `1fa1595`，#199 合併後 rebase 到 `3fb59de`。分支 `sdk/roadmap-175-tag`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描（tag 的 `tone`、`color`）。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 外觀 | 一個不畫東西的 row，只看得到文字 | 圓角 4 的小框，padding 依 size（Sm 2、Md 4、Lg 6） |
| `tone` | 沒有作用 | 底色和文字色用 tone 的柔和色，和 badge 一樣；Neutral 用 Secondary |
| `color` | 沒有作用 | 底色用這個顏色，文字用 `contrasting_foreground` 算出的可讀顏色（對比至少 4.5:1） |
| 移除按鈕 | 一般大小的預設按鈕 | Subtle、XS |
| Gallery | 被 column 拉成整列寬 | 放在 row 裡，並多一個可移除的 warning tag |

`removable` 的按鈕仍然沒有送出訊息：tag 沒有 `on_remove`，要加的話是新的公開 API，留給 owner 決定。

樹狀結構的變動記在 MIGRATION M39。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 3 個測試：<br>• 4 種 tone 的底色和文字色<br>• 自訂顏色的底色，以及文字的對比<br>• 3 種 size 的 padding<br><br>既有的 2 個測試改成從 card 裡面讀 row |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• tone 固定用 Neutral<br>• 底色改用實色<br>• 文字改用實色的文字色<br>• 忽略自訂顏色<br>• padding 固定 4<br>• 圓角改成膠囊<br>• 自訂顏色時文字跟底色同色 |
| 畫面 | 看過 Foundations 頁 tag 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,707 個<br>• acmeui-ui full 1,154 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、foundations 單一 feature 檢查 | PASS |
