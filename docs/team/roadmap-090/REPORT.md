# ROADMAP 090 — Text entry components use the real TextInput (checklist C1)

2026-12-14。基底 `master` @ `c5d3027`，分支 `sdk/roadmap-090-text-inputs`。執行模式：Claude Opus 5.5 單一寫入者。決策紀錄：[ADR 0007](../../adr/0007-text-entry-components.md)（實作前寫好）。

## 背景

三個元件看起來是輸入框，但都打不了字：

- `text_field` 把 placeholder 畫成 `[ … ]` 的 Label，`disabled` 和 `on_change` 只存不用。
- `input_group` 中間是 placeholder Label。
- `textarea` 是 Card 裡放一個 Label。

它們都沒有 focus、caret，也收不到 IME 文字。`mobile_search`（ROADMAP 022）已經用了真正的 `TextInput`，桌面端的元件和它不一致。

checklist C1 的驗收條件：要嘛接上 `acme-textinput`（含 focus／caret／IME／readonly），要嘛改名並在 rustdoc 標明；動手前先寫 ADR。

## 決策與變更

- **`text_field`**：在可見的 label 和 helper／error 之間放一個 `TextInput`，key 為 `{key}__input`。
  - 帶入 label（作為 accessible name）、placeholder、新的受控 `value`、`disabled`、新的 `readonly`，以及 `on_change`（輸入變更訊息）。
  - 有 error 時設定 `invalid` 和 validation message，輔助技術會把 message 讀成 description。可見的 label 和 error Label 標成 decorative，避免讀兩次；helper Label 保持可讀。
  - `TextFieldSize::Small` 的最小高度為 32 px。三種 variant 目前共用 outline 外框。
- **`input_group`**：prefix 和 suffix 之間放一個 `flex_1` 的 `TextInput`（`{key}__input`），新增 `value`、`disabled`、`readonly`、`on_input`。
  - 群組寬度改為撐滿父容器（和 `mobile_search` 相同）。原本 auto 寬度的 row 會把 flexible input 壓成 0 寬，是測試抓到的。
- **`textarea`**：保留為唯讀的多行顯示。
  - `acme-textinput` 只能編輯單行：沒有換行導覽，caret 也只有水平位置。硬接上去會變成能打字，但 Enter 和上下鍵行為錯誤。
  - module doc 改成以 `Placeholder:` 開頭，並加進 source guard 清單；`on_input` 註明不會送出。
  - 改名會破壞既有呼叫端，卻得不到任何新行為，所以不改。
- **編輯狀態**：和 `mobile_search` 相同，由 host 依 key 持有 `TextInputState`。元件本身不呼叫平台 API。

相容性：builder 函式和既有方法的簽章不變。新增的 public 欄位會讓用 struct literal 建立 builder 的程式碼無法編譯，repo 內沒有這種用法。產生的 `WidgetNode` 樹也變了：中間的子節點從 Label 變成可 focus 的 `TextInput`。

## 驗證

| Gate | 狀態 |
|---|---|
| `text_field_builds_a_real_text_input` | key、label 作為 name、placeholder、value、description、readonly、訊息都正確；可見 label 為 `Email *` 且是 decorative，helper 可讀 |
| `text_field_error_marks_the_input_invalid` | invalid、disabled、validation message 正確；error Label 是 decorative |
| `text_field_input_is_focusable_and_small_is_shorter` | view tree 中 input 是 `text_input` 且 focusable；實際 layout 下 Small 高 32 px，Medium 比它高 |
| `input_group_input_is_a_flexible_text_input_between_its_addons` | TextInput 位在 prefix 和 suffix 之間，欄位都正確；在 400 px 寬的實際 layout 中寬度超過 200 px，且不和 prefix、suffix 重疊 |
| `placeholder_components_declare_placeholder_in_module_doc` | 已加入 `inputs/textarea.rs`，PASS |
| 3 個 mutation | 拿掉變更訊息、拿掉 invalid、拿掉群組寬度，各自讓對應測試失敗；已還原 |
| `cargo test --locked --workspace` | 2,428 passed, 0 failed（rebase 前，基底 `316f96f`） |
| workspace 與 `acme-ui` all-features Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS；改動的檔案沒有 rustdoc 警告 |

TextInput 的 name、description、invalid、disabled、readonly 如何對應到 accessibility tree，已有 `acme-accessibility` 的既有測試涵蓋。

## 未完成

- 沒有 Gallery 編輯示範。Gallery 唯一的文字編輯 host `SearchDemo` 寫死了 Mobile search 的 key 和 Tab 順序，要先抽出共用 host。
- `textarea` 的多行編輯需要 `acme-textinput` 先支援換行導覽。
- 在 `text_field` 中使用注音輸入法的實機驗證：`NOT_RUN`。
