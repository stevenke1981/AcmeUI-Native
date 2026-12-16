# ROADMAP 205 — Tree 會排版、繪製並接收點擊；Data 頁有實際的 tree 範例

2026-12-16。基底 `master` @ `12d9c5e`，#229 合併後 rebase 到 `619f406`。分支 `sdk/roadmap-205-tree-render`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 204 期間發現 Data 頁的 Tree 一段只有說明文字；把 tree 放上去後什麼都看不到。

## 問題

| 項目 | 之前 |
|---|---|
| Layout | 每個可見節點只是一個空的 24px 葉節點，節點內容沒有排版 |
| SDK painter、hit test | 兩者都直接略過 Tree，所以內容不會畫出來，裡面的按鈕也點不到 |
| Gallery painter | 同樣不畫 Tree |
| 虛擬化 | `viewport_height` 預設是 0，虛擬化只留下 overscan 的範圍，所以沒設高度的 tree 最多只排前 4 列 |

## 變更

| 項目 | 現在 |
|---|---|
| Layout（兩條路徑） | 每個可見節點是一個 row（合成 ID）：<br>• 至少 24px 高<br>• 內容垂直置中<br>• 左 padding 為「深度 × `indent`」<br>• 節點內容的 layout 放在這一列裡 |
| SDK painter | 依可見順序，把每個節點的內容畫在它那一列 |
| SDK hit test | 內容裡的按鈕可以點；收合節點的子節點不接收點擊 |
| Gallery painter | 同樣依可見順序畫出每個節點的內容 |
| `viewport_height` 為 0 | 不做虛擬化，全部可見節點都排版 |
| 新公開 API：`Tree::visible_tree_nodes()` | 回傳樹中原本節點的參考和深度，順序和 `visible_nodes()` 一樣。Accessibility 需要原本的節點才能對到 retained binding（binding 用位址比對，`visible_nodes()` 回傳的是複製品） |
| Accessibility | 依 layout 的順序一列一列取 ID：先取列的 ID，再取該列內容的 ID。內容根節點現在讀自己的 layout 矩形；純文字內容只用來命名，它的走訪結果會丟掉 |
| Data 頁 | 一棵 tree：<br>• 有子節點的用 muted chevron 表示展開或收合<br>• 葉節點前面留同寬的空白<br>• `src` 展開，`widgets`、`docs` 收合 |

Gallery 的 retained 測試改成：

- 確認 Tree 的列都是合成節點；
- 頂層節點的內容在列裡拿到 retained ID。

**行為改變**記在 MIGRATION M49：

- Tree 的 layout 結構改變；
- 沒設高度的 tree 會排出所有可見節點；
- accessibility 的內容根節點改讀自己的矩形。

**仍未處理：** Tree 本身不畫選取或 hover 狀態，點列本身也不會選取節點。這些需要訊息 API，留給 owner 決定。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • SDK `tree_rows_paint_their_content_indented_by_depth`：子節點的內容往右縮一層（16px），畫在父節點下面；7 個可見節點有 7 列<br>• SDK `tree_node_contents_register_clickable_regions`：父節點和子節點的按鈕都能點，收合節點的子節點不能點<br>• Gallery `the_tree_example_paints_an_indented_row_per_visible_node`：在淺色和深色下，5 列的縮排依序是 0、20、20、0、0<br>• Accessibility：既有的 tree 測試全部通過；內容根節點的測試改成讀自己的矩形 |
| Mutation | 以下 9 種改動都會讓測試失敗：<br>• 沒設高度時仍然虛擬化<br>• 不縮排（SDK 和 Gallery 各一次）<br>• SDK 不畫內容<br>• SDK 不收點擊<br>• Gallery 不畫內容<br>• accessibility 不取純文字內容的 ID<br>• accessibility 內容不走 layout 路徑<br>• accessibility 走複製品而不是原本的節點 |
| 畫面 | 看過 Data 頁 Tree 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,740 個<br>• acmeui-ui full 1,179 個<br>• Gallery 303 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、acmeui-widgets 無預設 feature 檢查 | PASS |
