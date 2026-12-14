# ROADMAP 119 — 選取類輸入元件；button_group 回報目前選取項

2026-12-15。基底 `master` @ `0f396e7`，分支 `sdk/roadmap-119-inputs-catalog-2`。執行模式：Claude Opus 5.5 單一寫入者。

## 變更

- **Inputs 頁新增「Catalog — selection and transfer inputs」區塊**（`inputs_catalog_more.rs`），放了 7 個元件：
  - `autocomplete` + `autocomplete_option`
  - `multi_select` + `multi_select_option`
  - `cascader` + `cascader_option`
  - `tree_select` + `tree_select_node`
  - `mentions`
  - `transfer` + `transfer_item`
  - `button_group`：可以互動。它的選取項存在 Gallery 的狀態裡，透過新的 `GalleryMessage::ButtonGroupSelect` 更新，下方標籤會顯示目前選了哪一項。
- **`button_group` 的問題，展示時發現，已修正**：
  - 原本目前選取的項目只是換一張不同樣式的卡片，螢幕報讀器讀不到選了哪一項。
  - 現在每個項目的按鈕都會用 `selected` 回報自己是否被選取。
- **盤點**：inputs 的建構函式全部都有 Gallery 證據了。尚未展示的實際元件從 42 項減為 30 項。

## 驗證

| Gate | 狀態 |
|---|---|
| `every_second_inputs_catalog_entry_is_laid_out_and_painted` | 亮色、暗色模式下，7 個元件都有版面位置，也都畫出了東西 |
| `the_button_group_selects_and_reports_its_item` | 送出 `ButtonGroupSelect(2)` 後，狀態變成 2，標籤顯示「Button group selected: 2」 |
| `the_selected_item_is_exposed_as_selected` | `selected(1)` 時，三個按鈕依序回報未選取、選取、未選取 |
| Mutation | 以下 2 種改動都會讓測試失敗：<br>• Gallery 收到訊息卻沒有更新狀態<br>• 拿掉 `selected` |
| 真實視窗（PowerShell .NET UIAutomation） | • 修正前：三個項目都是 Button，沒有選取狀態；Invoke「Month · 月」後標籤變成 2<br>• 修正後：三個項目都是 TabItem，一開始 Day 為已選取；用 SelectionItem.Select 選 Month 後，Month 變成已選取、Day 變成未選取，標籤顯示 2<br>• 其他元件的提示文字或已選的值都找得到，例如「Taiwan / Taipei」「Bug」「Taipei」<br>• 沒有 panic |
| `cargo test --workspace` | 2,542 passed，golden 截圖也通過；acme-ui `--features full` 1,027；`inputs` 473、`layout` 597；其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- **選取項的角色**：button_group 和 taskbar 的項目在 UIA 是 TabItem。一組裡只能選一項，用 TabItem 說得通；如果你想改成 RadioButton 之類的角色，要你決定。
- **靜態預覽**：除了 button_group，其他 6 個元件都是收合的靜態預覽，沒有接上狀態。
- **剩下的缺口**：還有 30 項沒有 Gallery 證據：browser 16 項，加上 `command_bar`、`status_tray`、`backdrop`、`watermark` 等。
