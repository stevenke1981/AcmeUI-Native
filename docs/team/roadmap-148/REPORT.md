# ROADMAP 148 — todos 稽核

2026-12-15。基底 `master` @ `55ea1e6`，分支 `docs/roadmap-148-todo-audit`。執行模式：Claude Opus 5.5 單一寫入者。依據 AGENTS.md 工作流程第 8 步：todos 必須如實更新。

## 為什麼要做

我在挑下一個任務時發現，`docs/status/todos.md` 有不少未勾選的項目其實早就由後來的 ROADMAP 完成了，主要是 owner 在 2026-12-15 做決定之後實作的那批。這些過時的項目會讓下一輪挑錯工作，也會讓報告看起來還有很多待決定的事。

## 已勾選的 17 項

每一項都先在程式碼或 CHANGELOG 找到證據，才勾選，並寫上完成它的 ROADMAP。

| 項目 | 證據 | 完成於 |
|---|---|---|
| 剩餘的選取標記字元 | speed_dial 沒有字元；input_group 和 app_bar 的字元只出現在測試裡，是呼叫端傳入的內容 | 137、139、147 |
| `text()` 的刪除線、底線和標記 | `TextDecoration`、mark chip | 130 |
| Button 的 `leading_icon` 和 `trailing_icon` | 型別是 `IconName`，由 host 畫出 | 131 |
| `command_bar` 的 key 是固定的 | `command_bar().id(..)` | 127 |
| carousel 和 zoom_view 共用同一個訊息 | `on_prev`/`on_next`、`on_zoom_in`/`on_zoom_out` | 127 |
| button_group 和 taskbar 的角色（2 項） | RadioGroup/RadioButton、pressed toggle | 126 |
| backdrop 沒有 scrim | `scrim` token | 128、145 |
| accordion 沒有 id，也沒有展開狀態 | `accordion().id(..)`、`access_expanded` | 127 |
| 12 個佔位圖表需要資料 API | 已決定標為 experimental；line 和 bar 的資料 API 先做 | 133、138 |
| toggle_group 和 date_range_picker 的字元前綴 | 名稱已經沒有字元前綴 | 126 |
| stepper 的「▶ Pay」 | 改成回報狀態 | 126 |
| QR 的編碼模式和錯誤修正等級 | `error_correction(L/M/Q/H)`，模式自動選擇 | 132 |
| status_tray 的前景色 | status foreground tokens，以及跟著主題的預設 builder | 128、129 |
| 被動的 radio 和 checkbox 卡片 | 勾選圖示放在純文字標籤旁 | 137 |
| radio、carousel、rating 只靠字元表達狀態 | 角色和狀態在 126 完成；圖形在 146 和 147 改用 canvas 畫出 | 126、146、147 |
| action_sheet 沒有取消訊息 | `on_cancel` | 127 |

另外修正了一處過時的 rustdoc：`checkbox_cards` 的選項說明還寫著勾選時是「☑」、未勾選時是「☐」。137 之後實際畫的是勾選圖示，或同尺寸的空白方塊。

## 驗證

- `cargo fmt --check` 通過。
- rustdoc `-D warnings` 通過（`acmeui-ui --all-features`）。
- 程式碼沒有改動，所以沒有跑測試。

## 仍然未完成

todos 還有 152 個未勾選項目，大多是人工確認（真實視窗、螢幕閱讀器、注音輸入法、手機掃描 QR）、外部限制（AccessKit Windows 不支援 ExpandCollapse 和 `aria_current`），或真正還沒做的功能。下面這些看起來仍然成立：

- **API 待決定**：
  - accordion 的 `on_toggle`；
  - `radio_group().selected(..)`；
  - Overlay 有 5 個按鈕都叫「Close」，需要決定命名。
- **未實作**：
  - `markdown_view` 的行內格式；
  - Dialog 標題；
  - 浮動的 hover_card。
- **缺字**：`date_range_picker` 還有裝飾用的「📅」，會畫成缺字方框，是下一輪的候選。
