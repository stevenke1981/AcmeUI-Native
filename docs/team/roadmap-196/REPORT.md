# ROADMAP 196 — image_gallery 的縮圖佔位填滿整格

2026-12-15。基底 `master` @ `0e5302e`，#220 合併後 rebase 到 `8dcaed0`。分支 `sdk/roadmap-196-gallery-thumbs`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 195 期間看到的 Mobile 頁 Image Gallery。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 縮圖佔位（Muted card 加標籤） | 外層 column 有固定的寬高，但 card 只有標籤的高度；每格上方一個小框，下面一大片空白 | card 寬高 100%，填滿整格，標籤水平和垂直都置中 |

樹狀結構不變，不需要 MIGRATION。193 合併後，Gallery 會把這些 Muted card 畫成 muted 底色。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `a_placeholder_fills_its_thumbnail`，用量過文字的實際版面檢查：card 的大小等於縮圖格，標籤在 card 中央 |
| Mutation | 以下 3 種改動都會讓測試失敗：<br>• 不填滿高度<br>• 不垂直置中<br>• 不水平置中<br>（水平置中一開始沒被抓到：沒有量文字時標籤寬度是 0，看不出差別；改用 `compute_with_text` 後抓到） |
| 畫面 | 看過 Mobile 頁 Image Gallery 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,730 個<br>• acmeui-ui full 1,176 個<br>• Gallery 299 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、mobile 和 browser 單一 feature 檢查 | PASS |
