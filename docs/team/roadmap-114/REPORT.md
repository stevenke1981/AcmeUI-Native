# ROADMAP 114 — Inputs 頁的展示區塊：22 個輸入元件

2026-12-15。基底 `master` @ `dc3016c`，分支 `sdk/roadmap-114-inputs-catalog`。執行模式：Claude Opus 5.5 單一寫入者。

## 變更

- **Inputs 頁新增「Catalog — input components (static previews)」區塊**（`inputs_catalog.rs`），放了 22 個元件：
  - checkbox、switch、radio_group + radio、slider、range_slider、rating、select、search_input
  - number_input、password_input、pin_input、input_otp、tag_input、textarea、time_picker
  - toggle_button、toggle_group、icon_button、color_picker + color_swatch、date_range_picker、file_upload、form_message
  - 這些元件沒有接上狀態，所以是固定狀態的靜態預覽，標題也寫明了這一點。
- **`password_input` 的眼睛按鈕，由 Gallery 既有的無障礙測試抓出**：
  - 原本按鈕的名稱只有「👁」，`on_toggle_visibility` 也從來沒接到按鈕上，按了不會送出訊息。
  - 現在名稱是「Show password」，用 toggled 狀態表示目前是否顯示密碼。
  - 按鈕會跟著 `disabled` 停用，點擊時送出 `on_toggle_visibility`。
- **盤點比對更嚴格**：
  - `.name(` 這種方法呼叫不再算成已展示 `name` 建構函式。
  - 因此多揪出 5 個原本是誤判的項目：`icon`、`tag`、`title`、`section`、`backdrop`。
  - 清單從 117 項減為 98 項：拿掉 24 個 inputs 項目，加回這 5 個。

## 驗證

| Gate | 狀態 |
|---|---|
| `every_inputs_catalog_entry_is_laid_out_and_painted` | 亮色、暗色模式下，22 個元件都有版面位置，自己的範圍內除了說明文字之外還有畫出來的東西 |
| `no_clickable_node_on_any_page_is_named_only_by_glyphs` | 修正前在 Inputs 頁失敗（`Button "👁"`），修正後通過 |
| `the_visibility_toggle_is_named_stateful_and_wired` | 顯示與隱藏兩種狀態下，按鈕名稱和 toggled 狀態都正確，點擊會送出訊息；沒有設定訊息時則不會送出 |
| Mutation | 以下 4 種改動都會讓測試失敗：拿掉名稱（單元測試和 Gallery 無障礙測試都失敗）、拿掉 toggled 狀態、不接訊息、讓方法呼叫也算數（盤點測試失敗） |
| 真實視窗（PowerShell .NET UIAutomation） | 在 Inputs 頁找到區塊標題，以及 checkbox、switch、radio、placeholder、file_upload、form_message 等元件的文字。「Show password」是一個 Button，TogglePattern 的狀態為 Off。沒有任何元素的名稱只有「👁」。沒有 panic。 |
| `cargo test --workspace` | 2,527 passed，golden 截圖也通過；acme-ui `--features full` 1,020；`inputs` 470、`layout` 594；其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- **符號前綴**：toggle_group 的項目名稱是「▢ Left」，date_range_picker 是「📅 2026-12-01」，stepper 是「▶ Pay」。都是用符號表示狀態或用途，和 radio、carousel、rating 是同一類問題，要等你決定 state API 怎麼設計。
- **靜態預覽**：這些元件都沒有接上狀態，點了不會改變。
- **未展示**：`button_group` 的每個按鈕都要帶一個訊息，這次沒有放進來。
- **剩下的缺口**：還有 98 項沒有 Gallery 證據。
