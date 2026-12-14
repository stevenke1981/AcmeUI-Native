# ROADMAP 122 — 可互動的 command_bar；native_template

2026-12-15。基底 `master` @ `4a1d523`，分支 `sdk/roadmap-122-command-bar`。執行模式：Claude Opus 5.5 單一寫入者。

## 變更

- **Layout 頁的 desktop catalog 新增 `command_bar`**：
  - 內容是一個搜尋框、Find、Filter、分隔線、Save。
  - 每個動作都會送出新的 `GalleryMessage::CommandBarAction(index)`，下方標籤顯示最後按了哪一個動作。
- **Design System 頁的 native catalog 新增 `native_template`**：目前執行平台的應用程式外框。
- **盤點**：尚未展示的實際元件從 10 項減為 8 項。

## 展示時發現的問題（未修，待你決定）

- **按鈕圖示從來沒畫出來**：`Button::leading_icon` 和 `trailing_icon` 只是存起來，整個 workspace 沒有任何繪製或無障礙程式碼讀取它們。所以 `command_bar` 的 `action(icon, ...)` 傳進去的圖示不會出現在畫面上。
  - 圖示傳的是名稱（例如 `"search"`），不是圖形。要畫出來，需要先決定圖示集，以及名稱怎麼對應到圖形。
- **`command_bar` 的 key 是寫死的**：`command-bar`、`cmd-search`、`cmd-action-N`。它的建構函式不收 id，同一頁放兩個 command_bar 時 key 會撞在一起。
  - 要讓 key 帶上 id，就得改公開 API，加一個 id 參數。

## 驗證

| Gate | 狀態 |
|---|---|
| `every_desktop_catalog_entry_is_laid_out_and_painted` | 亮色、暗色模式下，11 個元件都有版面位置，也都畫出了東西 |
| `every_native_catalog_entry_is_laid_out_and_painted` | 亮色、暗色模式下，5 項都有版面位置，也都畫出了東西 |
| `the_command_bar_action_is_reported` | 送出 `CommandBarAction(1)` 後，狀態變成 1，標籤顯示「Command bar last action: Filter · 篩選」 |
| Mutation | Gallery 收到訊息卻沒有更新狀態時，測試會失敗 |
| 真實視窗（PowerShell .NET UIAutomation） | • 依序有 Edit「Search commands · 搜尋指令」、3 個有名字的 Button、Separator<br>• Invoke Filter 後，標籤從「none」變成「Filter · 篩選」<br>• `native_template` 顯示標題、副標題和內容<br>• 沒有 panic |
| `cargo test --workspace` | 2,549 passed，golden 截圖也通過 |
| workspace Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 剩下的缺口

還有 8 項：

- **等你決定才能展示**：`status_tray`（前景色）、`watermark`（預設 builder 用亮色主題）、`backdrop`（遮罩顏色 token）。
- **回傳設定值、不是畫面元件的函式**：`default_theme`、`resolve_tone`、`tone_color`、`native_theme`、`native_layout_context`。
