# ROADMAP 103 — Assistive `SetValue` edits Gallery text fields

2026-12-14。基底是 `sdk/roadmap-102-edit-hosts`（疊在 ROADMAP 102 上）。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

acme-accessibility 會讓可編輯的 `TextInput` 宣告 `Action::SetValue`，所以 UIA 的 ValuePattern 顯示為可寫入。但 showcase Gallery 對每個 `SetValue` 都回傳 `false`。結果螢幕報讀器和語音控制以為可以填寫欄位，實際上什麼都沒改變。

## 變更（`apps/acme-gallery`）

- `EditHost` 畫出 input 時，記下它的 layout 節點（`input_node`）。這個節點就是匯出的 accessibility 節點：有 retained binding 時兩者用同一組 retained ID，沒有時都用 layout ID。
- `EditHost::set_value(value)` 透過編輯引擎取代整段文字：
  - 先取消組字，再全選。
  - 值不是空的就用 `handle_text` 取代，是空的就用 Backspace 清空。
  - 整個取代算一次可復原的編輯。
  - 文字相同或欄位唯讀時回傳 `false`，不重畫。
- `accessibility_request` 的 `SetValue(node, value)` 依 `input_node` 找到對應的 host（search、name、url 三者之一）；找不到就回傳 `false`。

## 驗證

| Gate | 狀態 |
|---|---|
| `assistive_set_value_replaces_the_text_of_the_exported_field` | host 的 `input_node` 就是匯出的 `TextInput` 節點，而且宣告了 `SetValue`。打「Ada」後 SetValue 成「Grace 霍」，只改到這個欄位，widget 的值也跟著變。同樣的值再設一次回傳 `false`。Ctrl+Z 一次就回到「Ada」。空值會清空欄位。 |
| `set_value_cancels_composition_and_ignores_other_nodes` | 組字中 SetValue 成「林」：組字被取消，文字變成「林」。組字中 SetValue 空值也會清空，因為 Backspace 在組字中屬於 IME，所以要先取消組字。按鈕節點不接受值。 |
| `set_value_reaches_the_mobile_search_and_not_fields_of_other_pages` | Mobile 頁的 search 接受 SetValue，但不會因此送出。Inputs 頁的欄位沒畫出來，所以沒有節點。 |
| Mutation：不比對節點、不全選（變成附加）、不取消組字、忽略空值、相同值也重畫、沒記下節點 | 6 個全部被測試抓到。「不取消組字」第一次存活，因為 `handle_text` 本身會結束組字；補上「組字中清空」的情況後就抓到了。 |
| 真實視窗（PowerShell .NET UIAutomation client） | Inputs 頁的 Name Edit 提供 ValuePattern，`IsReadOnly=False`。`SetValue("Grace 霍")` 之後，值從 '' 變成 'Grace 霍'，url Edit 仍是 ''。沒有 panic。 |
| `cargo test --workspace` | 疊在 100–102 之上後 2,487 passed，0 failed（rebase 前 2,480） |
| workspace Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- Narrator、NVDA 的實際朗讀，以及語音輸入，都屬於 E1，`NOT_RUN`。
- 欄位畫在頁面以外時（例如換頁之後），它的節點不在 tree 裡，所以 SetValue 找不到對應的 host，回傳 `false`。
