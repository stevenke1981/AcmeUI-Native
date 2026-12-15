# ROADMAP 197 — anchor 連結改成靠左的 Ghost 按鈕

2026-12-15。基底 `master` @ `0e5302e`，#221 合併後 rebase 到 `34aee85`。分支 `sdk/roadmap-197-anchor-links`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 196 期間看到的 Layout 頁 Anchor。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 可點的連結（有 `on_navigate`） | 預設 Secondary 按鈕，文字置中；子項目的「  · 」前綴在置中時看不出縮排 | 非目前項目是 Ghost，目前項目仍是 Primary；整列寬、文字靠左，所以子項目的「  · 」前綴直接形成縮排，讀起來像目錄 |
| 不可點的連結（沒有 `on_navigate`） | label | 不變 |

按鈕的文字、key、導覽語意和訊息都不變，樹狀結構也不變，不需要 MIGRATION。

Gallery 的 `anchor_demo_has_bounded_distinct_hit_slots…` 原本檢查畫面裡有 Secondary 顏色的 quad，現在改成檢查目前項目的 Primary 顏色。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `links_are_left_aligned_ghost_buttons`，檢查每個連結都靠左、整列寬，variant 依序是 Primary、Ghost、Ghost |
| Mutation | 以下 3 種改動都會讓測試失敗：<br>• 非目前項目仍是 Secondary<br>• 文字置中<br>• 不設整列寬 |
| 畫面 | 看過 Layout 頁 Anchor 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,731 個<br>• acmeui-ui full 1,177 個<br>• Gallery 299 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、layout 單一 feature 檢查 | PASS |
