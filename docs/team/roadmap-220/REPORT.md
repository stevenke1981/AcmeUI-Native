# ROADMAP 220 — color_picker 畫出顏色

2026-12-16。基底 `master` @ `627af72`，分支 `sdk/roadmap-220-color-swatches`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Inputs 頁時發現。

## 問題

`color_picker` 從頭到尾都沒有畫出任何顏色：
- **關閉時：** 選了顏色就顯示原始 hex 字串，例如「#2563EB」；沒選就顯示「None」，這是把 Rust 的 `Option` 直接當成文字。
- **打開時：** 每個色票只是一張寫著名稱的卡片。

## 變更

- **色塊：** 新增 16px 的圓角色塊，填入 hex 的顏色，支援 `#RGB` 和 `#RRGGBB`。沒有顏色或 hex 無法解析時，改畫一個空的外框方塊。
- **每個位置都是「色塊＋名稱」的 Row：** 關閉時的卡片、打開時的預覽，和每一個色票都一樣。
- **名稱：**
  - hex 對得上某個色票時，顯示色票名稱（不分大小寫），例如「Ocean」；
  - 對不上時顯示 hex 本身；
  - 沒有選擇時，顯示 MutedForeground 的「No color」。
- **選取比對：** 判斷哪個色票被選中時也不分大小寫，所以 `#3b82f6` 會選到 Blue。
- **顏色來源：** 色票的 hex 是使用者提供的資料（預設的 16 色本來就有），不是主題色，所以把它畫出來不違反「不寫死主題色」的規則。
- **Gallery：** Inputs 目錄裡的 color_picker 改成打開狀態、選了 Ocean，所以畫面上看得到色票。
- **相容性：** 卡片的子節點從 Label 變成 Row[色塊 Card, Label]，寫進 MIGRATION M54。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • 新增 `the_closed_picker_shows_the_colour_and_its_name`：色票名稱、3 位數 hex、無法解析的值、沒有選擇<br>• 新增 `swatches_show_their_colour`：16 個色票的顏色、名稱，以及選取時不分大小寫<br>• 新增 `hex_parsing_accepts_three_and_six_digits`：包含會讓字串切割 panic 的多位元組輸入<br>• `color_picker_selected_shows_in_preview` 改成檢查紅色色塊和「Red」 |
| Mutation | 9 個全部被抓到：不填顏色、3 位數換算、不找名稱、名稱比對分大小寫、選取比對分大小寫、「No color」不是淡色、色塊尺寸、拿掉 ASCII 檢查、色票不畫色塊 |
| Gallery | 淺色和深色畫面都看過：每個色票都有顏色，Ocean 有選取外框，預覽顯示藍色色塊和「Ocean」。Inputs 頁不在 golden 截圖裡 |
| 測試數量 | • workspace 2,762 個<br>• acmeui-ui full 1,197 個<br>• Gallery 307 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 已知、未處理

色票卡片本身沒有點擊訊息，`on_change` 只有一個固定的訊息、沒有帶出選了哪個顏色。要改的話會動到公開 API，需要擁有者決定。
