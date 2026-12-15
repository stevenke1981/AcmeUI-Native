# ROADMAP 138 — 圖表座標軸標籤和圖例

2026-12-15。基底 `master` @ `88a71de`，分支 `sdk/roadmap-138-chart-axes`。執行模式：Claude Opus 5.5 單一寫入者。來源：todos 的圖表項目「座標軸刻度、分類標籤和圖例」。

## 變更

- **新選項**：`bar_chart` 和 `line_chart` 新增 `.axis_labels(bool)` 和 `.legend(bool)`。
  - 兩個都預設關閉。
  - 也是同名的公開欄位。struct 本來就有私有的 `_phantom` 欄位，外部無法用 struct literal 建立，所以不需要 MIGRATION。
- **開啟任一個後的結構**：圖表會建立一個 column，key 是圖表 id，把 canvas 包在裡面。
  - canvas 保留 `{id}_chart` key 和無障礙摘要。
  - **數值範圍**：放在繪圖區左側一個 40 px 的欄位，最大值在上、最小值在下，靠右對齊。
  - **分類標籤**：放在繪圖區下方，每個標籤平分寬度並置中。
  - **圖例**：一列可換行的色塊加名稱。
    - 多個 series 時列出 series 名稱，沒有名稱的寫「Series N」。
    - 只有一個 series 的長條圖改列分類名稱，色塊和長條同色。
- **為什麼用 label widget**：canvas 不能排版文字，所以這些都是 canvas 旁邊的 label widget。
  - 全部標成 `Label::decorative`，因為 canvas 的無障礙摘要已經說明了資料。
  - 圖例色塊是裝飾性的 canvas。
- **對齊**：開啟座標軸標籤時，有兩項調整：
  - 繪圖區左右固定內縮 12 px，和分類列共用同一個值，所以不受主題間距影響。
  - 折線的點移到每個分類格的中心。
  - 兩項調整讓標籤正好落在長條組或點的下方。
- **不開時**：輸出不變，仍是單一 canvas，畫法和以前一樣。
- **Gallery**：Charts 頁的長條圖和折線圖都開啟了兩個選項。

## 驗證

| Gate | 狀態 |
|---|---|
| 對齊 | 用版面引擎實際算出版面，再把 canvas 畫在它的矩形裡比對。長條和折線點的中心，和分類標籤的中心相差都在 0.75 px 以內 |
| 數值軸 | 最大值標籤貼齊繪圖區頂端，最小值標籤貼齊底端，整欄都在繪圖區左側 |
| 樹結構 | • 沒開選項時是單一 canvas<br>• 開了以後是以圖表 id 為 key 的 column<br>• 文字順序是 `100, -10, Q1, Q2, North, South`，全部是裝飾性<br>• canvas 保留 key 和摘要，色塊是裝飾性 |
| 圖例 | 單一 series 的長條圖列分類名稱；沒有名稱的折線 series 寫「Series 1」 |
| 數值格式 | 最多兩位小數，去掉尾端的 0；`-0` 顯示成「0」 |
| Gallery | `charts_gallery_bar_chart_draws_two_series_by_quarter` 檢查外層的文字是 `100, 0, Q1–Q4, North, South`。`charts_light` 和 `charts_meshes_light` 兩張 golden 截圖已看過後重新 bless：標籤位置正確，meshes 頁只是整頁下移 |
| Mutation | 以下 8 種改動都會讓測試失敗：<br>• 內縮值不一致<br>• 折線點不放在格子中心<br>• 分類列的左內縮少了 12 px<br>• 文字不是裝飾性<br>• 只看 legend 旗標<br>• 數值欄不上下分開<br>• 單一 series 的圖例改列 series 名稱<br>• `-0` 沒有改寫<br><br>重構後重跑了 M1、M5、M7，仍被抓到 |
| 測試數量 | • workspace 2,630 個<br>• acmeui-ui full 1,082 個<br>• Gallery 294 個<br>• SDK consumer 31 個 |
| 各 feature 單獨檢查 | charts、foundations、inputs 都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 限制與後續

- **刻度**：只有最大值和最小值，沒有中間刻度，也沒有對應刻度的格線。
- **其他圖表**：area_chart 和 scatter_chart 還沒有座標軸標籤。
- **人工確認**：長分類名稱會被格寬截斷，深色主題的外觀請人工看一下 Charts 頁。
