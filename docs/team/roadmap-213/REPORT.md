# ROADMAP 213 — timeline 的標記依種類上色

2026-12-16。基底 `master` @ `115d81e`（疊在 ROADMAP 212 上），#237 合併後 rebase 到 `5d785d8`。分支 `sdk/roadmap-213-timeline-markers`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 212 期間看到的 Foundations 頁 catalog `timeline`。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 標記 | 圓點一律是 Foreground，放在依種類選 variant 的 card 裡：<br>• Success、Danger → Interactive（類似焦點的藍框）<br>• Warning → Outlined<br>• Info → Muted<br>• Default → Plain<br>所以看不出種類，Success 和 Danger 看起來一樣 | 不畫底色的 column（padding 6），裡面的圓點依種類上色：<br>• Default → MutedForeground<br>• Success → Success<br>• Warning → Warning<br>• Danger → Danger<br>• Info → Info |
| 說明、時間戳記 | 和標題同樣顏色 | MutedForeground |

padding 6 讓圓點維持在標題第一行的高度。

**樹狀結構改變**（記在 MIGRATION M50）：每一項的第一個子節點從 `WidgetNode::Card` 變成 `WidgetNode::Column`，圓點仍是它唯一的子節點。私有函式 `kind_to_variant` 換成 `kind_to_token`。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • `timeline_bullets_are_drawn_discs` 改成檢查五種種類：標記是 padding 6 的 column，圓點是實心、顏色是該種類的 token<br>• 新增 `descriptions_and_timestamps_are_muted`：標題一般、說明和時間戳記 muted |
| Mutation | 以下 6 種改動都會讓測試失敗：<br>• Success 用 Foreground<br>• Danger 用 Info<br>• Default 用 Foreground<br>• 說明不變淡<br>• 時間戳記不變淡<br>• padding 改成 4 |
| 畫面 | 看過 Foundations 頁 catalog `timeline` 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,751 個<br>• acmeui-ui full 1,189 個<br>• Gallery 304 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、foundations 單一 feature 檢查 | PASS |
