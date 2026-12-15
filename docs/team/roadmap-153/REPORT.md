# ROADMAP 153 — 視窗控制和調整大小把手

2026-12-15。基底 `master` @ `d8411f6`，分支 `sdk/roadmap-153-window-glyphs`。執行模式：Claude Opus 5.5 單一寫入者。來源：149 掃描後記在 todos 的項目。

## 改動前

我先渲染改動前的畫面當作對照，看到三個問題：

- **window_controls**：最小化和最大化按鈕都是方框。
- **resizable**：把手只有 4 px 寬，放「⋮」只剩一個縮小的方框。
- **drag_region**：「⋯」也是方框。

## 變更

| 項目 | 現在 |
|---|---|
| `IconName` | 新增三個 Lucide 圖示，`ALL` 從 30 個變成 33 個：<br>• `Maximize`（`square`）<br>• `MoreHorizontal`（`ellipsis`）<br>• `MoreVertical`（`ellipsis-vertical`）<br>命名依用途，和既有的 Close、Delete 一樣 |
| `window_controls`、`title_bar` | 最小化和最大化改成只有圖示的 Minus / Maximize 按鈕，和關閉按鈕一致，名稱不變 |
| `resize_handle`、`resizable` | 新增 `grip_mark`：依軌道粗細畫三個點，顏色是 MutedForeground。點的直徑是 `(thickness - 1).clamp(1.5, 3)`，點和點之間隔一個直徑。resizable 的 grip 在把手內置中 |
| `drag_region` | 用 MutedForeground 的 MoreHorizontal 圖示 |

`token_icon` 原本只在 mobile 或 inputs 功能下才會編譯，現在 foundations 也會用到，所以拿掉這個限制。MIGRATION M29 記錄了陣列長度和標籤的變更。

## 驗證

| Gate | 狀態 |
|---|---|
| 控制按鈕 | window_controls 和 title_bar 都依序有 Minus、Maximize、Close 三個按鈕，文字是空的，名稱正確 |
| grip | 在 4、6、12 px 粗細下，三個點的圓心位置正確，點的直徑小於軌道粗細，方向正確；resize_handle 和 resizable 的兩種方向都測了 |
| 顏色 token | search_bar 和 drag_region 共用一個檢查：畫出圖示後，淺色和深色主題都只用 MutedForeground |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• Maximize 改成 Minus<br>• Minus 改成 Close<br>• grip 方向反過來<br>• 點的間距改掉<br>• drag_region 改用 Foreground<br>• 拿掉置中<br>• 點的大小公式改掉 |
| 畫面 | Layout 頁（淺色、深色）和 Foundations 頁，和改動前的畫面對照過，resizable 的 grip 有放大確認置中。golden 截圖沒有變 |
| 測試數量 | • workspace 2,668 個<br>• acmeui-ui full 1,119 個<br>• Gallery 294 個<br>• SDK consumer 31 個 |
| 單一 feature 檢查 | 8 個都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check` | PASS |
| rustdoc `-D warnings` | acmeui-ui 和 acmeui-widgets 都通過 |
| `gen_lucide_icons.py --check` | PASS |

## 後續

- **status_tray**：從 Layout 頁的畫面看到，它的 chip 前面還有 emoji 狀態符號，會畫成方框。
- **其他**：input_otp 的 □、lightbox 的 📷、radial 圖表的 ■、pull_to_refresh 的 ↻ ↓。
