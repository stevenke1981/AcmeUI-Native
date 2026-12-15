# ROADMAP 185 — navigation_view 畫出分隔線，套用 Tab 樣式

2026-12-15。基底 `master` @ `6a8eb09`，#209 合併後 rebase 到 `1971fd4`。分支 `sdk/roadmap-185-navigation-view`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描（`NavigationViewBuilder.style`），以及 Layout 頁的截圖。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 分隔線 | 程式註解寫「細的垂直分隔線」，實際上是一個空的 column：SDK 的 painter 不畫 column 的背景，所以什麼都看不到 | 用 canvas 畫一條 Border 色、寬 1 的線，高度由 row 撐到跟整個 view 一樣高；標成 decorative |
| `style` | 沒有作用，Tab 也是左右排列 | Tab 時改成上下排列：導覽在上，接一條橫的 Border 線，下面放內容 |
| 間距 | 分隔線緊貼兩邊 | 間距 8 |

**行為改變**：設成 Tab 的 navigation_view 現在是 column 而不是 row；分隔線從 column 改成 canvas。記在 MIGRATION M44。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增一個測試，畫出兩種樣式的分隔線，檢查顏色、高度、decorative，以及 Tab 樣式的排列順序 |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• 分隔線改用 Muted<br>• 垂直線不撐高<br>• Tab 改回左右排列<br>• 不標 decorative |
| 畫面 | 看過 Layout 頁 desktop catalog 裡 navigation_view 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,721 個<br>• acmeui-ui full 1,168 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、desktop 單一 feature 檢查 | PASS |
