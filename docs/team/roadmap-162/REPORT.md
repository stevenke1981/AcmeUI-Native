# ROADMAP 162 — slider 和 range slider 的軌道

2026-12-15。基底 `master` @ `6f7eada`，#186 合併後快轉到 `412ae6d`。分支 `sdk/roadmap-162-slider-tracks`。執行模式：Claude Opus 5.5 單一寫入者。

## 來源

依 ROADMAP 160 掃描清單檢查 range_slider 時發現，`min`、`max`、`disabled` 都沒有作用。進一步看發現，slider 和 range slider 在畫面上什麼都沒有畫：

- slider 是由不畫背景的 row 組成的；
- range slider 是由裝了空字串 label 的 card 組成的。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 軌道 | 什麼都沒畫 | 用 canvas 畫，佔滿寬度、高 20 px：<br>• 軌道：Border<br>• 填色：Primary<br>• 圓鈕：Surface 底色加 Primary 外框<br>disabled 時填色和外框改用 MutedForeground |
| slider 的無障礙標籤 | 沒有 | 「Slider — 值 (min to max)」 |
| range_slider 的 `min` / `max` | 沒有作用 | 會先排好大小；不是有限數值時改用 0 到 100 |
| range_slider 的低值 / 高值 | 直接顯示 | 先夾在範圍內、排好大小，下方標籤顯示調整後的值 |
| range_slider 的無障礙標籤 | 沒有 | 「Range — 低 to 高 (min to max)」 |
| range_slider 的 disabled | 沒有作用 | 不送出 `on_change`，填色變淡 |

`on_change` 仍然只是單一訊息，帶不出新的值，range_slider 的 `step` 也還是沒有作用，這兩點都要新增公開 API，留給 API 決定。樹狀結構的變動記在 MIGRATION M32。

## 驗證

| Gate | 狀態 |
|---|---|
| slider | 13 個比例測試保留下來，改成從畫出來的圓鈕位置換算比例。這些測試涵蓋 NaN、無限大、min 和 max 反過來、範圍為 0、step 是負數。另外在淺色和深色下測試軌道、填色、圓鈕的顏色和寬度，以及無障礙標籤 |
| range_slider | • 圓鈕位置正確<br>• 超出範圍或順序顛倒的值會被夾住並排好<br>• 標籤顯示調整後的值<br>• disabled 時不送訊息，填色是 MutedForeground |
| Mutation | 以下 8 種改動都會讓測試失敗：<br>• 不畫填色<br>• disabled 時不變淡<br>• 忽略 disabled 照樣送訊息<br>• 不排 min / max 的大小<br>• 不把值夾在範圍內<br>• 圓鈕位置沒有內縮<br>• 軌道改用 Muted 色<br>• 不排低值 / 高值的大小 |
| 畫面 | 看過 Inputs 頁 slider 和 range_slider 的淺色、深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（快轉後） | • workspace 2,682 個<br>• acmeui-ui full 1,130 個<br>• Gallery 297 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、inputs 單一 feature 檢查 | PASS |
