# ROADMAP 121 — 各平台的原生按鈕與應用程式範本

2026-12-15。基底 `master` @ `8376a0c`，分支 `sdk/roadmap-121-native-catalog`。執行模式：Claude Opus 5.5 單一寫入者。

## 變更

- **Design System 頁新增「Catalog — native platform adaptation and templates」區塊**（`native_catalog.rs`），放了 4 項：
  - `native_button_for`：6 個平台的按鈕並排：Windows、macOS、Linux、Android、iOS、Web。
  - `native_button`：目前執行平台的按鈕。
  - `default_template`：預設的應用程式外框。
  - `native_template_for`：macOS 的應用程式外框。
- **沒有改到 acme-ui**：這批只動 Gallery。
- **盤點**：尚未展示的實際元件從 14 項減為 10 項，佔位元件另外列出 24 項。

## 驗證

| Gate | 狀態 |
|---|---|
| `every_native_catalog_entry_is_laid_out_and_painted` | 亮色、暗色模式下，4 項都有版面位置，也都畫出了東西 |
| `native_buttons_lay_out_at_their_platform_control_height` | 每個平台的按鈕高度都等於該平台設定的控制項高度，而且各平台的高度不全相同 |
| Mutation | 6 個按鈕都改用 Windows 的設定時，測試會失敗 |
| 真實視窗（PowerShell .NET UIAutomation） | • 6 個平台按鈕的高度各不相同：Windows 48、macOS 42、Linux 51、Android 72、iOS 66、Web 60<br>• 兩個範本的標題、副標題、內容都依序往下排<br>• 沒有 panic |
| `cargo test --workspace` | 2,548 passed，golden 截圖也通過 |
| workspace Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- **只展示按鈕**：這裡只看得到各平台按鈕的差異。`native_theme`、`native_layout_context` 回傳的是設定值，不是畫面元件，目前仍列在缺口裡。
- **剩下的缺口**：還有 10 項：
  - `command_bar`、`status_tray`、`watermark`、`backdrop`
  - `default_theme`、`resolve_tone`、`tone_color`、`native_theme`、`native_layout_context`
  - `native_template`
