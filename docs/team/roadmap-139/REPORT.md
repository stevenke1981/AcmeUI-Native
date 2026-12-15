# ROADMAP 139 — checkbox 的無障礙狀態，以及被動 chip 和 bottom navigation 的圖示

2026-12-15。基底 `master` @ `cfedefd`，分支 `sdk/roadmap-139-glyph-marks`。執行模式：Claude Opus 5.5 單一寫入者。來源：137 的後續項目「還剩的文字符號」。

## 變更

- **`checkbox`**：
  - 找到的問題：和 ROADMAP 126 之前的 radio 一樣，`on_click` 存起來了但從來沒有送出，也沒有回報勾選狀態。螢幕閱讀器讀到的是「✓」加上標籤。
  - 現在整個 row 就是一個 check box：角色是新的 `AccessRole::CheckBox`，名稱用標籤，會回報勾選狀態，標籤文字是裝飾性。
  - 沒有停用時會送出 `on_click`。
  - 指示框裡改放 Check 圖示，沒勾時是同樣大小的空白。
- **`AccessRole::CheckBox`**：新增。無障礙橋接會把它回報成 AccessKit 的 `Role::CheckBox` 加上 toggled 狀態。`AccessRole` 是 `#[non_exhaustive]`，所以這是新增，不會造成破壞。
- **被動 `mobile_chip`**（沒有 `on_tap`）：選取時是「Check 圖示＋文字」，不再寫「✓ 」前綴。節點從 label 變成 row。
- **被動 `bottom_navigation`**（沒有 `on_select`）：
  - 每個項目原本是「ⓘ ▣ Label」這樣的文字，現在改成一個 row，名稱用標籤，裡面放向量圖示和裝飾性標籤。
  - 選取的項目回報 current page，標籤加底線，所以不是只靠顏色區分。
- `selection_mark` 的 `cfg` 放寬成 `any(inputs, mobile)`。

## 驗證

| Gate | 狀態 |
|---|---|
| checkbox | 角色是 CheckBox，名稱是標籤，checked 和狀態一致；卡片裡是 Check 圖示或空白；標籤是裝飾性。沒停用時送出 `on_click`，停用時不送 |
| 無障礙橋接 | `access_state_reports_a_check_box`：回報 `Role::CheckBox`，名稱是「Notify」，toggled 是 True 或 False，文字不會成為子節點 |
| 被動 bottom navigation | 項目名稱是標籤；只有選取的項目回報 current；有向量圖示；選取的標籤有底線；文字裡沒有 ▣ 或 ▢ |
| 被動 chip | 選取時是「Check 圖示＋原文字」，沒選時是純 label；也測了空字串和 emoji 文字 |
| Mutation | 以下 8 種改動都會讓測試失敗：<br>• 橋接沒有對應角色<br>• 不回報 checked<br>• 圖示忽略勾選狀態<br>• 停用時仍送出訊息<br>• 不回報 current<br>• 沒有底線<br>• chip 沒有圖示<br>• 標籤不是裝飾性 |
| 測試數量 | • workspace 2,634 個全部通過，golden 截圖沒有變化<br>• acmeui-ui full 1,085 個<br>• SDK consumer 31 個 |
| 各 feature 單獨檢查 | foundations、inputs、layout、mobile、overlay、desktop 都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 限制與後續

- **沒有做真實視窗的 UIA 檢查**：Gallery 沒有用到 `checkbox()`，也沒有被動 bottom navigation，所以這次靠橋接測試；螢幕閱讀器請人工確認。
- **還剩的文字符號**：
  - carousel 的 ●/○：已經是裝飾。
  - radio 的 ●：已經是裝飾。
  - result、notification、toast 的狀態字元。
  - input_group、app_bar、search_input、speed dial 的被動 label。
