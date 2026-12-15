# ROADMAP 152 — 拿掉導覽清單的「▸ 」選取標記

2026-12-15。基底 `master` @ `7a5715f`，分支 `sdk/roadmap-152-selection-markers`。執行模式：Claude Opus 5.5 單一寫入者。來源：149 掃描後記在 todos 的項目。

## 問題

sidebar、sidenav 和 anchor 用文字前綴「▸ 」標出目前的項目，這帶來三個問題：

- **缺字**：golden 用的 Noto Sans 沒有「▸」，會畫成方框。
- **對齊**：未選取的項目要靠四個空白補齊，才能和「▸ 」對齊，但空白和「▸」的寬度比例取決於字型。所以 Gallery 的對齊測試只在 Windows 預設字型下檢查 2 px，其他平台只記錄偏移量。ROADMAP 063 留下的後續待辦也寫著「改用 gutter 畫標記」。
- **名稱**：sidenav 的按鈕會被念成「▸ Privacy」。

## 變更

### sidebar 和 sidenav（有 `on_select`）

- 標籤就是項目名稱，沒有前綴，也沒有空白補齊。
- 目前的項目維持 Primary 配色。sidebar 有圖示的項目在 ROADMAP 131 已經這樣做，這次統一。
- sidenav 改用 `with_navigation_item`，名稱是純文字，並回報「已選取」，和 sidebar 一致。
- sidebar 收合時，沒有圖示的項目只顯示第一個字元，目前的項目不再加「▸ 」。

### anchor

- **按鈕模式**：目前的連結用 Primary 配色並回報「已選取」，其他連結維持預設樣式。
- **純文字模式**：目前的連結用 Primary 文字顏色，並回報 `AccessCurrent::Location`。
- 巢狀的子連結也可以是目前的連結，以前子連結不會標示。子連結的縮排從「    · 」改成「  · 」。

### 沒有改的

sidebar 不帶 `on_select` 時的 legacy 標籤樹，有測試鎖定和 057 以前的輸出一致，所以保留「▸ 」文字。

公開 API 沒有新增。標籤文字是行為變更，已寫進 MIGRATION M28。

## 驗證

| Gate | 狀態 |
|---|---|
| sidebar / sidenav | 標籤都沒有前綴空白和「▸」，選取狀態和 Primary 配色一致，sidenav 的名稱是純文字 |
| anchor | 頂層和巢狀的連結分別設為目前連結時，按鈕模式的選取狀態和配色、純文字模式的 Primary 顏色和 `current`，都只出現在對的那一項 |
| Gallery 對齊測試 | 選中和未選中時，第一個字都從同一個 x 開始，現在要求誤差小於 0.01 px，而且所有平台都檢查。以前只在 Windows 檢查 2 px |
| Mutation | 以下 5 種改動都會讓測試失敗：<br>• sidenav 的選取固定為 false<br>• sidebar 加回空白補齊<br>• anchor 的 Primary 條件反過來<br>• 純文字模式改用 Foreground 顏色<br>• 子連結改用父連結的 href |
| 畫面 | 以下畫面已看過，之後已還原 golden 測試檔：<br>• Layout 頁的 anchor（淺色）<br>• sidebar 和 sidenav（淺色、深色）：目前的項目是 Primary，文字都在同一欄<br>golden 截圖沒有變 |
| 測試數量 | • workspace 2,663 個<br>• acmeui-ui full 1,114 個<br>• Gallery 294 個<br>• SDK consumer 31 個 |
| 單一 feature 檢查 | 8 個都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 後續

- **視窗元件**：title_bar 和 window_controls 的 ─ □、resize_handle 的 ║ ═、drag_region 和 resizable 的 ⋯ ⋮。
- **其他**：input_otp、lightbox、radial 圖表、pull_to_refresh 的符號。
- **anchor 的子連結**：按鈕置中時，子連結的縮排看不太出來，可以考慮改成靠左對齊。
