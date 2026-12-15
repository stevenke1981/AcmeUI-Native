# ROADMAP 149 — 把缺字換成圖示

2026-12-15。基底 `master` @ `028a464`，分支 `sdk/roadmap-149-calendar-icon`。執行模式：Claude Opus 5.5 單一寫入者。來源：148 留下的 `date_range_picker`「📅」，以及這一輪對字型 cmap 的掃描。

## 掃描方法

Golden 截圖用 `FontSystem::with_fonts` 只載入 Noto Sans，所以這套字型沒有的字都會畫成方框。真實視窗用系統字型，能不能補上要看平台的 fallback。146 和 147 寫「大多數 UI 字型缺這些字」講得太滿，比較準確的說法是：

- **確定缺的**：golden 用的字型沒有這些字。
- **系統字型**：能不能顯示取決於平台的 fallback。

不過改用向量圖示能讓各平台外觀一致，顏色也跟著主題 token 走。

這一輪我寫了一個小腳本，直接讀 Noto Sans 的 cmap 表，再掃描 `crates/acme-ui/src` 裡所有非測試程式碼的字串常數，列出字型沒有的字元，不含 CJK。結果大約有 30 種。這一輪先處理已經有對應 `IconName` 的 6 個元件，其餘記進 todos。

## 變更

| 元件 | 之前 | 現在 |
|---|---|---|
| `date_picker` 月份箭頭 | ◀ / ▶ | 只有圖示的按鈕，ChevronLeft / ChevronRight。名稱「Previous month」「Next month」不變 |
| `transfer` 移動按鈕 | ▶ / ◀ | ChevronRight / ChevronLeft。名稱「Move to target」「Move to source」不變 |
| `pagination` 換頁箭頭 | ◂ / ▸ | ChevronLeft / ChevronRight。名稱「Previous page」「Next page」不變 |
| `date_range_picker` | 📅 和 → | Calendar 圖示和 ChevronRight 分隔，整列垂直置中 |
| `mobile::search_bar` | 🔍 | MutedForeground 的 Search 圖示（`token_icon`） |
| `copy_button` | 已複製時顯示「Copied ✓」 | 已複製時畫 Check 圖示。預設文字改成「Copied」 |

公開 API 沒有改變。`copy_button` 的預設已複製文字從「Copied ✓」改成「Copied」，有自訂 `copied_label` 的不受影響。

## 驗證

| Gate | 狀態 |
|---|---|
| 箭頭按鈕 | date_picker、transfer、pagination 的按鈕文字都是空的，`leading_icon` 和名稱都正確。pagination 有接和沒接 `on_page_change` 兩種情況都測了 |
| date_range_picker | 第 0、3 個子元件是 Calendar，第 2 個是 ChevronRight，已經沒有「📅」「→」文字 |
| search_bar | 第一個 canvas 是 decorative，在淺色和深色主題下畫出的顏色都是 `muted_foreground`。原本 integration 測試是用「🔍」文字找 token，現在改成實際繪製來檢查 |
| copy_button | 已複製狀態的文字是「Copied」，並且帶 Check 圖示 |
| Gallery | 這些元件都不在 golden 截圖裡，所以截圖沒有變。我暫時把 golden 案例指到它們的位置，看過以下畫面，之後已還原測試檔：<br>• Inputs 頁的 date_range_picker（深色）<br>• Inputs 頁的 transfer（淺色）<br>• Mobile 頁的 search_bar<br>date_picker 的箭頭要展開才會出現，pagination 的 key 在內層，這兩個靠單元測試 |
| Mutation | 以下 5 種改動都會讓測試失敗：<br>• transfer 的兩個箭頭都改成 ChevronRight<br>• 日期分隔改成 Calendar<br>• 搜尋圖示改用 Foreground<br>• Check 圖示的條件反過來<br>• 沒接 `on_page_change` 時，上一頁改成 ChevronRight |
| 測試數量 | • workspace 2,658 個<br>• acmeui-ui full 1,109 個<br>• Gallery 294 個<br>• SDK consumer 31 個 |
| 單一 feature 檢查 | 8 個都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 限制與後續

掃描找到、這一輪還沒處理的字元已記在 todos：

- **展開三角形**：▸、▾、▴（sidenav、anchor、navigation_menu、stepper、combobox）。
- **time_picker 的 ▲ ▼**：需要先新增 ChevronUp 圖示。
- **視窗元件**：title_bar 和 window_controls 的 ─ □、resize_handle 的 ║ ═、drag_region 和 resizable 的 ⋯ ⋮。
- **其他**：input_otp 的 □、lightbox 的 📷、radial 圖表的 ■、pull_to_refresh 的 ↻ ↓。

刻意保留的：

- `native.rs` 的 ⌘ 是快捷鍵文字。
- `icon_char()` 和 `IndicatorStatus::glyph()` 是給純文字情境用的替代字元。
