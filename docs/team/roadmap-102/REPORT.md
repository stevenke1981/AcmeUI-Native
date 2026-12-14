# ROADMAP 102 — Editable `text_field` and `input_group` on the Gallery Inputs page

2026-12-14。分支 `sdk/roadmap-102-edit-hosts`，疊在 ROADMAP 101 之上（實作時的基底是 `master` @ `857e908`）。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

todo 寫著：Gallery 唯一的編輯 host（`SearchDemo`）寫死了 Mobile search 的三個 key 和它的 Tab 順序，要先有共用的 host，才能做 `text_field`／`input_group` 的編輯示範。這兩個元件也沒有出現在 Gallery 的任何頁面上。

## 變更（`apps/acme-gallery`）

- `mobile_search.rs` 改名為 `edit_host.rs`，`SearchDemo` 改為 `EditHost`：
  - 用 input key、placeholder，以及依 Tab 順序排列的動作按鈕（key 加上 `EditAction::Submit` 或 `Clear`）來設定。
  - focus 從固定的 `Input/Submit/Clear` 改成 `Input/Action(index)`。
  - 新增 `tab(shift)`：從外面進入時，Tab 停在 input，Shift+Tab 停在最後一個動作；焦點離開 host 時回傳 `false`。
  - `EditHost::mobile_search()` 保留原本的 key、placeholder 和動作，Mobile search 的行為不變。
  - 其他新增：`is_focused`、`leave`。
- 新增 `edit_fields.rs`：
  - Inputs 頁新增「Text Field and Input Group — editing」區塊，包含：
    - `text_field`（label、placeholder、helper text）
    - `input_group`（前綴 `https://`，尾端有 Open 按鈕）
    - 各自的「Saved name」／「Opened」狀態
  - 共用的路由 `edit_hosts_event`：
    - Tab 依序走過該頁所有已畫出的 host，Shift+Tab 反向，並把新焦點捲進畫面。
    - 其他事件送給每一個 host，所以按下指標或視窗失焦時，沒被點到的 host 會被 blur。
- `main.rs`：
  - 新增 `name_field` 和 `url_field` 兩個 host、`EditFieldChanged` 和 `UrlFieldOpen` 兩個訊息。`ime_cursor_area` 改為取正在輸入的那個 host 的 caret。
  - Inputs 頁的鍵盤路由：
    - F6、F7、F8 和視窗失焦：先 blur 兩個欄位，再交給 card 和 segment host。
    - card 或 segment host 啟用時：鍵盤事件（包括 Tab 和 Escape）先交給它們。
    - 其他事件：先交給欄位。
  - 切換頁面時呼叫 `leave()`。
- `frame.rs`：三個 host 都會畫，找不到自己 key 的就 blur。

## 驗證

| Gate | 狀態 |
|---|---|
| 既有測試 | 原本 239 個全部通過，包含 `mobile_search_tests`，所以 Mobile search 的行為沒有改變 |
| `tab_walks_the_name_field_the_url_field_and_its_open_button_then_leaves` | Tab：name → url → Open → 離開；Shift+Tab 從最後開始，反向走回 |
| `tab_scrolls_the_focused_field_into_view` | Tab 到 name 時，它被捲進 viewport |
| `typing_edits_only_the_focused_field_and_enter_or_open_submits_it` | 「Ada 林」只進 name，Enter 存檔；widget 的 `TextInput.value` 顯示 host 的文字；url 的 Enter 和點 Open 都會送出 |
| `a_press_on_one_field_blurs_the_other` | 點擊在兩個欄位間切換焦點，IME caret 跟著移動 |
| `card_hosts_and_window_blur_take_the_keyboard_from_the_fields` | F6 交出鍵盤後，打字不會進欄位；segment 啟用時，Tab 用來離開 segment；視窗失焦會 blur 欄位 |
| `a_press_on_a_field_takes_the_keyboard_back_from_a_card_host` | radio cards 啟用時點擊欄位，欄位拿到焦點，card host 放手（F7、F8 也另外試過，結果相同） |
| `leaving_the_page_forgets_the_fields` | 換到 Mobile 頁後，兩個欄位失焦、rect 清空，Tab 只走 search |
| Mutation | **被抓到：** 不串接 host、Shift+Tab 不反向、F 鍵不釋放、card 的鍵不先處理、Tab 不捲動、視窗失焦不釋放。<br>**存活且等價：** `leave()` 保留 rect（下一幀畫的時候會被重設）；未聚焦的 host 也處理鍵盤（它的 input 沒有 focus，回傳 `Some(false)`，不會編輯）。<br>**存活，已移除：** 欄位聚焦時停用 card 這段多寫的程式，因為 card host 自己在別處被點擊時就會放手（F6、F7、F8 都確認過）。 |
| 真實視窗（autogui，真實鍵盤輸入） | UIA Invoke「Inputs」，按 Tab，打「Ada Lin」，按 Enter，出現「Saved name: Ada Lin」。接著 Tab，打「acme.dev」，再 Tab 到 Open，按 Enter，出現「Opened: acme.dev」。UIA Edit 的值分別是 Name「Ada Lin」、url「acme.dev」。沒有 panic。 |
| `cargo test --workspace` | 只有 102 時 2,477 passed；疊在 100、101 之上後 2,484 passed，0 failed |
| workspace Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- `input_group` 沒有 label API，所以它的 Edit 用 placeholder「example.com」當名稱。
- AT 的 `SetValue` 仍然沒有接到 host。
- 注音輸入法沒有實測（`NOT_RUN`）。
- `textarea` 多行編輯不在這次範圍內（ADR 0007）。
