# ROADMAP 137 — 選取記號改成圖示和無障礙狀態

2026-12-15。基底 `master` @ `7ebb346`，分支 `sdk/roadmap-137-selection-marks`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 131 的後續項目「選取記號還是文字」。

## 變更

- **按鈕**：
  - `checkbox_cards`、`radio_cards`、`slider_marks` 的按鈕文字只留標題，選取時畫 Lucide 的 Check 圖示。
  - 無障礙名稱和按下狀態不變，這部分在 ROADMAP 104 和 126 已經做好。
  - `checkbox_cards` 拿掉表示焦點的「▸」，焦點仍然用 Interactive 卡片樣式表示。
- **`mobile_segmented`**：選取的分段不再寫「▣ … (selected)」，改成回報按下狀態，做法和 `segmented_control` 一樣，外觀上仍是 Primary variant。
- **被動模式**：沒有回呼的 `checkbox_cards`、`radio_cards`，以及展開的 `multi_select` 下拉選單，原本的「☑ / ☐」「◉ / ○」「✓ 」文字前綴都拿掉了，改成「裝飾圖示＋文字」：
  - 選取時是裝飾性的 Check 圖示。
  - 沒選時放同樣 16 px 的空白，讓文字保持對齊。
  - 這兩個 helper 是 `selection_mark` 和 `marked_label`，放在 `foundations/icon.rs`，屬於 `pub(crate)`。
  - 只有 `inputs` 用到它們，所以標了 `cfg(feature = "inputs")`，避免只開其他 feature 時出現 dead code 警告。
- **公開 API**：沒有改動。

## 驗證

| Gate | 狀態 |
|---|---|
| 元件 | • 卡片按鈕的文字只有標題；選取的項目有 Check 圖示，並回報按下狀態<br>• 焦點在卡片樣式上，不在文字裡<br>• slider 目前的刻度有圖示，並回報按下狀態<br>• segmented 依序回報 `[("A", 按下), ("B", 未按下)]`<br>• multi_select 選中的項目是「Check 圖示＋文字」，沒選的是「空白＋文字」 |
| 選取記號 | 選取時是裝飾性的 Check 圖示，沒選時是空的 stack，兩者版面尺寸相同；`marked_label` 是一個 row，裡面是記號和 label |
| 被動模式的樹 | 原本的 legacy tree 測試改成比對新的樹。canvas 的 painter 是用指標比對，所以改成比對 `Debug` 輸出 |
| 無障礙橋接 | `tests/state_glyph_names.rs`：顯示文字、名稱、狀態三者一致，都沒有符號 |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• slider、checkbox、radio 不畫圖示（3 種）<br>• `marked_label` 忽略選取狀態<br>• segmented 不回報按下狀態<br>• multi_select 不畫記號<br>• 空白記號的尺寸變成 0 |
| 測試數量 | • workspace 2,624 個全部通過，golden 截圖沒有變化<br>• acmeui-ui full 1,076 個 |
| 各 feature 單獨檢查 | foundations、inputs、layout、overlay、mobile、charts、browser、desktop 都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check` | PASS |

## 限制與後續

- **沒有做真實視窗的 UIA 檢查**：名稱和狀態由 `state_glyph_names` 的橋接測試涵蓋。視窗截圖還是被擋住，外觀要請人工確認 Inputs 頁。
- **還剩的文字符號**：
  - carousel 的 ●/○：已經是裝飾，數值會讀「1 of 2」。
  - 被動 bottom_navigation 的 ▣/▢。
  - radio 指示器的 ●。
  - checkbox 的 ✓。
  - result 和狀態圖示。
