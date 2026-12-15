# ROADMAP 150 — 展開三角形換成圖示

2026-12-15。基底 `master` @ `9d8794a`，分支 `sdk/roadmap-150-disclosure-icons`。執行模式：Claude Opus 5.5 單一寫入者。來源：149 的 cmap 掃描 todo。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| `IconName` | 29 個圖示，沒有向上的箭頭 | 新增 `ChevronUp`，`ALL` 變成 30 個 |
| `combobox` 切換鈕 | ▾ / ▴ 文字 | 只有圖示的按鈕：關閉時 ChevronDown，展開時 ChevronUp |
| `navigation_menu` 父項 | 「Products ▾」 | 標籤和名稱都是「Products」，後面帶 ChevronDown 圖示 |
| `navigation_menu` 目前的子項 | 「▸ Sub C」 | 標籤是「Sub C」，保留 Primary 配色，並用 `with_navigation_item` 回報選取 |
| `stepper` 目前步驟 | 裝飾用的「▶」文字 | ChevronRight 圖示；整列改成垂直置中，因為第一次截圖時箭頭比文字高 |

`ChevronUp` 的 SVG 是 Lucide 的 `chevron-up`，path 為 `m18 15-6-6-6 6`，外框沿用 `chevron-down.svg`。`lucide.rs` 由 `scripts/gen_lucide_icons.py` 重新產生，`--check` 通過。

## 相容性

以下變動已寫進 MIGRATION M27：

- `IconName::ALL` 的型別從 `[IconName; 29]` 變成 `[IconName; 30]`。`IconName` 原本就是 `#[non_exhaustive]`，`match` 不需要改。
- `StepperBuilder::build()` 多了 `M: 'static` 限制，和 `From` 實作原本的限制一樣。
- 讀 `label` 的程式要改：`navigation_menu` 和 `combobox` 的標籤裡已經沒有三角形。

## 驗證

| Gate | 狀態 |
|---|---|
| combobox | 展開時切換鈕的文字是空的，圖示是 `ChevronUp` |
| navigation_menu | 有子項的父項帶 ChevronDown，其他父項沒有圖示；目前的子項回報 `Some(true)`，其他回報 `Some(false)`，標籤裡沒有「▸」 |
| Gallery | 停用的「支援」父項原本靠「支援 ▾」字串判斷，現在改成檢查按鈕帶 `trailing_icon` |
| stepper | 第 2 個子元件是 ChevronRight 圖示，整列設為置中 |
| Mutation | 以下 5 種改動都會讓測試失敗：<br>• 展開時也用 ChevronDown<br>• 箭頭改成 ChevronLeft<br>• 父項的圖示條件反過來<br>• 子項的選取固定為 false<br>• 拿掉置中 |
| 畫面 | 以下畫面已看過，之後已還原 golden 測試檔：<br>• Inputs 頁的 combobox（淺色）<br>• Layout 頁的 NavigationMenu（深色）：可以看到兩個父項的 chevron，停用的父項也有<br>• Layout 頁的 stepper（淺色）：置中前後各看一次<br>這些元件都不在 golden 截圖裡，所以截圖沒有變 |
| 測試數量 | • workspace 2,660 個<br>• acmeui-ui full 1,111 個<br>• Gallery 294 個<br>• SDK consumer 31 個，已改成檢查 30 個圖示 |
| 單一 feature 檢查 | 8 個都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check` | PASS |
| rustdoc `-D warnings` | acmeui-ui 和 acmeui-widgets 都通過 |

## 後續

- **time_picker 的 ▲ ▼**：現在可以換成 ChevronUp / ChevronDown 了。
- **選取標記**：sidenav、sidebar（沒有圖示的項目）和 anchor 都用「▸ 」當選取標記，未選取的項目用空白補齊寬度。這要改成用配色和選取狀態表示，下一輪處理。
