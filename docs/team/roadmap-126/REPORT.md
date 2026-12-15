# ROADMAP 126 — 無障礙狀態欄位；元件改用狀態，名稱不帶符號

2026-12-15。基底 `master` @ `8324e59`，分支 `sdk/roadmap-126-access-state`。執行模式：Claude Opus 5.5 單一寫入者。依據：[owner 決定](../../status/owner-decisions-2026-12-15.md)的「無障礙狀態」和「角色」兩項。

## 變更

- **acmeui-style**：
  - 新增 `AccessState`，欄位有：
    - `role`：角色提示，可以是 `AccessRole::RadioButton` 或 `RadioGroup`
    - `name`
    - `checked`
    - `selected`
    - `current`：`AccessCurrent`，可以是 Page、Step、Location、Date、True
    - `value`
  - `Style.access` 是 `Option<Box<AccessState>>`，沒有用到時只多一個指標。
  - `Styled` 新增 `access_role`、`access_name`、`access_checked`、`access_selected`、`access_current`、`access_value`。
- **acmeui-widgets**：新增 `WidgetNode::access_state()`，Row、Column、Stack、Card、Label、Button、ScrollView、TextInput 都支援。
- **acmeui-accessibility**：套完元件本身的狀態之後，再套 `AccessState`，所以兩者都有設定時以 `AccessState` 為準：
  - 角色覆寫：RadioButton、RadioGroup
  - 名稱
  - checked 轉成 `toggled`
  - `selected`
  - current 轉成 `aria_current`
  - `value`：Label 的 value 就是它的文字，所以 Label 不套用。
- **各元件**：

  | 元件 | 原本 | 現在 |
  |---|---|---|
  | `radio` | 讀成「●」加文字 | 一個帶名稱、回報 checked 的 RadioButton；圓點和文字改成 decorative；`on_click` 原本只存起來沒有送出，現在會送出（disabled 時不送） |
  | `radio_group` | 一般的 Group | RadioGroup |
  | `rating` | 一顆一顆讀「★」「☆」 | 讀成「Rating」，value 是「3 of 5」；星星改成 decorative |
  | `carousel` 的頁碼點 | 讀成「●」「○」 | 讀成「Slides」，value 是「1 of 2」 |
  | `stepper` | 讀成「▶ Pay」 | 目前步驟回報 current=Step；▶ 改成 decorative |
  | `toggle_group` | 只是 label，讀成「▢ Left」，`on_select` 從來沒有送出 | 帶 pressed 狀態的 toggle 按鈕，會送出 `on_select`，也會套用 disabled |
  | `date_range_picker` | 讀成「📅 2026-12-01」 | 📅 改成 decorative，只讀日期 |
  | `button_group` | 讀成 Tab | RadioGroup 加 RadioButton |
  | `taskbar` 的視窗項目 | 讀成 Tab | 帶 pressed 狀態的按鈕 |

- **Gallery**：toggle_group 選取 Center，radio 選取 Monthly，用來展示狀態。

## 驗證

| Gate | 狀態 |
|---|---|
| bridge 單元測試 | `access_state_reports_role_name_and_state` 和 `access_role_turns_buttons_into_a_radio_group` 檢查：<br>• 角色、名稱、toggled、selected、aria_current、value<br>• decorative 符號不會出現在樹裡<br>• radio 按鈕仍然可以 Click |
| 元件測試 | radio、radio_group、rating、carousel、stepper、toggle_group、date_range_picker、button_group、taskbar 都有新測試，或改成檢查狀態 |
| Mutation | 以下 6 種改動都會讓測試失敗：<br>• 忽略角色覆寫<br>• 不套用狀態<br>• radio 的圓點不再是 decorative<br>• button_group 不回報 checked<br>• toggle_group 不回報 pressed<br>• stepper 不回報 current |
| Benchmark 的記憶體配置預算 | 第一版直接把 `AccessState` 放在 `Style` 裡，`widget_tree/build_50_rows` 超出預算：185,972 B，預算 184,611 B。改用 Box 之後是 170,420 B，PASS |
| 真實視窗（PowerShell .NET UIAutomation） | • Day、Week、Month 是 RadioButton，Day 的 IsSelected 為 True<br>• Monthly 已選取，Yearly 未選取<br>• toggle_group 的 Center 是 Toggle On，Left、Right 是 Off<br>• taskbar 的 Notes 是 Toggle On，Mail 是 Off<br>• Rating 的 value 是「4 of 5」，Slides 的 value 是「1 of 2」<br>• 日期讀成「2026-12-01」<br>• 名稱以 ▢、▣、📅、▶、●、○、★、☆ 開頭的元件，只剩下面列出的 bottom navigation 一處<br>• 沒有 panic |
| `cargo test --workspace --no-fail-fast` | 2,565 passed，golden 截圖也通過；acmeui-ui `--features full` 1,041；`inputs` 481、`layout` 606；其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acmeui-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制與發現

- **`aria-current` 在 UIA 看不到**：AccessKit 0.21 的 Windows adapter 沒有轉出 `aria_current`。狀態確實在 AccessKit 樹裡，單元測試有涵蓋。
- **`radio_group().selected(..)` 存了值卻從來沒用到**：已選取的選項要在個別 radio 上用 `.selected(true)` 設定。要修好，`child` 的型別得改，這是 API 決定。
- **bottom navigation 的 Saved 項目讀成「★ ▢ Saved」**：圖示和文字放在同一個 label 裡。這會在 Lucide 圖示那一批處理。
- **破壞性變更**：`Style` 多了 `access` 欄位，用 struct literal 建立 `Style` 的程式碼要補上這個欄位；也可以改用 `..Default::default()`。
