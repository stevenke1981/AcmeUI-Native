# ROADMAP 189 — dropdown 觸發按鈕自己畫 chevron；Gallery 移除缺字的符號

2026-12-15。基底 `master` @ `f726cc2`，#213 合併後 rebase 到 `68807bf`。分支 `sdk/roadmap-189-gallery-glyphs`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 186 截圖時，Overlay 頁出現兩個缺字方框（「Close with □」和「Actions □」）。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| `dropdown_menu` 觸發按鈕 | 只有文字；呼叫端自己在文字裡寫「▾／▴」，字型沒有這兩個字就顯示方框 | 和 combobox 一樣，結尾畫一個向量 chevron（關閉時向下、展開時向上），並回報展開狀態（`expanded`） |
| Gallery dropdown | 文字是「Actions ▾」／「Actions ▴」 | 文字是「Actions」，chevron 由元件自己畫 |
| Gallery modal 說明 | 「Close with ✕ or click the enabled backdrop.」 | 「Close with the Close button or click the enabled backdrop.」 |

用 cmap 掃描 Gallery 原始碼，golden 字型（NotoSans）沒有的非中文字元有：

- 這次修掉的「▴ ▾ ✕」；
- 中文鍵盤提示裡的「← → ↑ ↓」（navigation_menu、segmented_control、sidebar、sidenav）。

方向箭頭這組所在的提示句是中文，golden 字型本來就沒有中文字；實際執行時由系統字型顯示。這次沒有改。

兩個比對完整樹狀結構的既有測試（`flat_dropdown_is_the_original_popover_tree`、`menu_keyboard_default_matches_legacy_widget_trees`）改成預期新的觸發按鈕。這兩個測試壞掉，表示比對完整樹的呼叫端也會受影響，所以記在 MIGRATION M46。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增一個測試：關閉時有向下的 chevron、展開時有向上的 chevron，`expanded` 狀態也正確 |
| Mutation | 以下 3 種改動都會讓測試失敗：<br>• 不回報展開狀態<br>• 展開時仍是向下的 chevron<br>• chevron 放在前面 |
| 畫面 | 看過 Overlay 頁 Modal 和 Dropdown 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,724 個<br>• acmeui-ui full 1,171 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、overlay 單一 feature 檢查 | PASS |
