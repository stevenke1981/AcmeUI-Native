# ROADMAP 218 — gauge 顯示數值，畫布高度貼齊圓弧

2026-12-16。基底 `master` @ `f70f25e`，分支 `sdk/roadmap-218-gauge-value`。執行模式：Claude Opus 5.5 單一寫入者。來源：擁有者選擇繼續視覺巡檢後，檢查 Charts 頁時發現。

## 問題

1. **看不到數值：** gauge 只有圓弧和指針，`label` 和百分比只放進無障礙名稱，畫面上沒有任何文字。Gallery 設了 `label("CPU Usage")`，但看不到。
2. **下方空白：** 畫布是 `size × size` 的正方形，但半圓的中心在 65% 高度，所以下方約三分之一是空白。

## 變更

- **結構：** gauge 改成一個 Column，key 是 `{id}_chart`，寬度等於 `size`，內容置中。依序放：
  - 圓弧畫布：key 仍是 `{id}_gauge`，無障礙名稱不變；
  - 18px 的百分比，例如「72%」；
  - 有設定 `label` 時，再放一行 MutedForeground 的說明。
- **畫布高度：** 由 `dial_height` 從圓弧的實際大小算出（半徑 + 半個線寬 + 中心圓點 + 2px），中心圓點貼在畫布底部。尺寸 120 時高度是 63px，原本是 120px。
- **相容性：** 頂層節點從 Canvas 變成 Column，寫進 MIGRATION M52。builder 的欄位沒變。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • 新增 `the_gauge_is_a_dial_over_its_value`：結構、key、寬度、置中、數值字級和說明顏色<br>• 新增 `the_dial_fits_its_canvas`：尺寸 64、120、200 時，圓弧都在畫布內，而且頂端離上緣不超過 3px<br>• 既有的 4 個 gauge 測試改成讀 Column 裡的畫布 |
| Mutation | 9 個全部被抓到：畫布改回正方形、高度多留空白、中心改回 65%、拿掉數值、數值字級、說明顏色、不顯示說明、拿掉寬度、拿掉置中<br>另有一個 mutation 存活：半徑上限在高度由 `dial_height` 算出後永遠不會生效，所以我直接刪掉這段多餘的程式碼 |
| Gallery | 淺色和深色畫面都看過：gauge 靠左，數值和說明都看得到；三張 golden 截圖都沒變 |
| 測試數量 | • workspace 2,759 個<br>• acmeui-ui full 1,194 個<br>• Gallery 307 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 已知、未處理

淺色主題下，圓弧的灰色軌道（`muted`）和背景幾乎一樣，很難看出來。這是原本就有的問題，這批沒有改。
