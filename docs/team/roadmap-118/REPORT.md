# ROADMAP 118 — 桌面元件的展示區塊；修正 taskbar 的 key 與作用中狀態

2026-12-15。基底 `master` @ `dc38592`，分支 `sdk/roadmap-118-desktop-catalog`。執行模式：Claude Opus 5.5 單一寫入者。

## 變更

- **Layout 頁新增「Catalog — desktop components (static previews)」區塊**（`desktop_catalog.rs`），放了 10 個元件：
  - 視窗外框：`title_bar`、`window_controls`、`menubar`、`taskbar`
  - 面板與版面：`dock` + `dock_panel`、`navigation_view`、`resize_handle`
  - 內容顯示：`property_grid`、`markdown_view`、`image_view`
  - Gallery 沒有 Desktop 頁；新增一個分類會改變啟動頁和 golden 截圖，所以放在 Layout 頁。
- **刻意不展示**：
  - `status_tray`：它的前景色還要等你決定。
  - `command_bar`：每個 action 都必須帶一個訊息。
- **`taskbar` 的兩個問題，展示時發現，已修正**：
  - **key 寫死**：按鈕的 key 原本是 `taskbar_start`、`taskbar_item_<i>`，同一頁放兩個 taskbar 時會共用 retained 身分。現在 key 會帶上 taskbar 的 id，例如 `tb_start`、`tb_item_0`。
  - **作用中的視窗只靠顏色表示**：現在用既有的 `Button::selected` 回報給螢幕報讀器，畫面上仍維持 primary 顏色。
- **`markdown_view` 的範例**：它只解析整行開頭的語法：標題、清單、引言、程式碼區塊，不支援行內粗體，`**today**` 會原封不動顯示。範例已改成只用它支援的語法。
- **盤點**：尚未展示的實際元件從 53 項減為 42 項。

## 驗證

| Gate | 狀態 |
|---|---|
| `every_desktop_catalog_entry_is_laid_out_and_painted` | 亮色、暗色模式下，10 個元件都有版面位置，也都畫出了東西 |
| `keys_carry_the_id_and_the_active_item_is_selected` | key 為 `tb_start`、`tb_item_0`、`tb_item_1`；作用中的項目回報為選取，其他項目回報為未選取 |
| Mutation | 以下 2 種改動都會讓測試失敗：<br>• key 改回寫死的字串<br>• 拿掉 `selected` |
| 真實視窗（PowerShell .NET UIAutomation） | • Layout 頁找到這 10 個元件的文字<br>• window_controls 的 Minimize、Maximize、Close 都是有名字的 Button<br>• taskbar 的 Notes 是 TabItem，IsSelected=True；Mail 是 TabItem，IsSelected=False<br>• 沒有 panic |
| `cargo test --workspace` | 2,539 passed，golden 截圖也通過；acme-ui `--features full` 1,026；`inputs` 472、`layout` 596；其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- **taskbar 的角色**：用 `selected` 之後，視窗項目在 UIA 是 TabItem，不是 Button。一組裡只有一個是目前視窗，TabItem 的語意說得通；但如果你偏好用 Button 加按下狀態，也可以改。
- **`markdown_view`**：不支援行內粗體、斜體和連結。
- **剩下的缺口**：還有 42 項沒有 Gallery 證據，大部分在 browser 和 inputs。
