# ROADMAP 204 — Table 的儲存格排在欄位上；Data 頁有實際的表格範例

2026-12-16。基底 `master` @ `12d9c5e`，#228 合併後 rebase 到 `1f301e1`。分支 `sdk/roadmap-204-table-grid`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 203 期間看到的 Data 頁：Table 一段只有兩行說明文字，沒有範例。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| SDK layout（`table`、`datagrid`） | 只有標頭格有欄寬；資料列的儲存格沒有寬度，全部疊在列的左緣。painter 和 hit test 另外用欄寬推算位置才補回來 | 資料列的每個儲存格也用所屬欄位的寬度（兩條 layout 路徑都改了），layout 本身就是格狀 |
| SDK painter | 只畫資料列，不畫標頭格，所以標頭裡的 canvas 或按鈕看不到 | 標頭格也畫 |
| Gallery painter | 把攤平的儲存格清單直接對到「標頭列、資料列」的 layout，所以文字直向疊成「Ada / Engineer / Lin」，標頭和部分儲存格不見 | 新增 `paint_grid`：標頭和每一列的儲存格各自畫在對應的 layout 上 |
| Data 頁 | Table 一段只有說明文字 | 一張 3 欄（Name、Role、Status）、3 列的表格，標頭用 muted 文字 |

Gallery 的 retained 測試原本假設每個 widget 的 `children()` 和 layout 子節點一一對應。Table 和 DataGrid 是刻意的例外：它們的標頭、資料列和儲存格都是合成的 layout 節點，儲存格只以 view 綁定。測試改成確認這些節點都是合成的，並把儲存格算進綁定數量。

樹狀結構沒變，只有資料格 layout 的 `width` 從 Auto 變成欄寬，不需要 MIGRATION。

Tree 也有類似的問題：它的 layout 每一列都是空的 24px 方塊，painter 也不畫它，所以完全看不到。這個問題範圍比較大，留到下一批（ROADMAP 205）。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • SDK `grid_headers_paint_and_row_cells_sit_on_their_columns`：在 table 和 datagrid 裡，標頭的 canvas 會畫出來，資料格的 canvas 落在第二欄（table x 100、grid x 80，寬 60），layout 的欄寬也正確<br>• Gallery `the_table_example_lays_its_text_on_three_columns`：在淺色和深色下，Role、Status 兩欄各有 4 段文字（標頭加 3 列），每列一段，Name 欄從左緣開始 |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• 資料格不給欄寬<br>• SDK 不畫標頭<br>• Gallery 不畫標頭<br>• Gallery 不走 `paint_grid` |
| 畫面 | 看過 Data 頁 Table 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,737 個<br>• acmeui-ui full 1,179 個<br>• Gallery 302 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、acmeui-widgets 無預設 feature 檢查 | PASS |
