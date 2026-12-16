# ROADMAP 231 — Gallery 色票改用真正的色塊和 label

2026-12-16。基底 `master` @ `519e9e0`，分支 `sdk/roadmap-231-gallery-swatches`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Design System 頁時發現。

## 問題

Design System 頁的「Utility Colors」那一列，「Muted Fg」後面空了一大段，其他色票的間距也不一致。

原因：
- **原本的寫法：** Gallery 的 `swatch()` 只產生一個 label，文字寫成 `"\x01muted_foreground|Muted Fg"` 這種暗號。兩個 Gallery painter 看到 `\x01` 開頭時，會拆出 token 名稱，自己畫一個小色塊，只顯示「Muted Fg」。
- **間距不一致：** layout 是用整串原始文字量寬度的，所以 token 名稱愈長，後面空出來的距離就愈大。
- **無障礙名稱錯誤：** 無障礙樹拿到的名稱就是這串原始文字。

## 變更

- **`swatch()`：** 改成接收 `ColorToken`，產生一個置中的 row，裡面有兩個子項：
  - 12px（`SWATCH_SIZE`）的 Plain card，用 `.bg(token)` 填色；
  - 只有名稱的 label。
- **呼叫點：** Design System 頁和 Overlay 頁的 10 個呼叫點，都改成傳 `ColorToken`。
- **刪掉不再需要的程式碼：**
  - 兩個 painter 裡解析 `\x01` 的程式碼；
  - `resolve_swatch_color()`。

這次只改了 Gallery，SDK 沒有任何變動。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `a_swatch_is_a_token_chip_beside_its_name`，在淺色和深色主題下都檢查：<br>• row 置中<br>• 子項是色塊和 label<br>• label 只有「Muted Fg」<br>• 只畫出一個 12×12 的方塊，顏色是 muted_foreground |
| Mutation | 3 個全部被抓到：拿掉置中、拿掉 `.bg(token)`、改變尺寸 |
| Gallery | 淺色和深色畫面都看過：Status Colors 和 Utility Colors 的間距一致，色塊和名稱對齊。三張 golden 截圖不變 |
| 測試數量 | • workspace 2,775 個<br>• acmeui-ui full 1,206 個<br>• Gallery 310 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 已知、未處理

字型範例「版本 QBoss 0.1.0」旁邊的空輸入框是刻意放的：`label_width_matches_the_configured_painted_font` 測試要求整個範例只畫一段文字，所以輸入框不能有內容。這部分沒有改。
