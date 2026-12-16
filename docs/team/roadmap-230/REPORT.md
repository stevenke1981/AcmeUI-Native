# ROADMAP 230 — 按鈕旁的文字和按鈕對齊；lightbox 關閉按鈕靠右

2026-12-16。基底 `master` @ `4374f97`，分支 `sdk/roadmap-230-gallery-rows`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Foundations 頁時發現。

## 問題

巡檢時一再看到同一種問題：按鈕旁邊的文字貼在 row 的上方，和按鈕對不齊。例如 CopyButton 範例、「Show for 5 seconds」、「Restore banner」。

這次不再逐頁用眼睛找，而是寫一個 Gallery 測試：走過每一頁的樹，找出直接子項同時有 Button 和 Label、但沒有垂直置中的 Row。第一次跑找到 12 列。

**SDK 元件自己產生的 4 個：**
- `input_group`：prefix、suffix 和輸入框沒對齊；
- `mobile_stepper`：數值和 − / + 按鈕沒對齊；
- `zoom_view`：「125%」和按鈕沒對齊；
- `lightbox`：頂列用一個空字串 label 當 spacer，註解寫著「close button right-aligned」，但 spacer 沒有 `flex_1`，所以關閉按鈕其實在左邊。

**Gallery 範例的 8 個：** CopyButton、LiveRegion、DatePicker、Dropdown、Drawer、Mobile drawer、Notification、Banner 這幾列。

## 變更

- **`input_group`、`mobile_stepper`、`zoom_view`：** row 改成 `items_center`。
- **`lightbox` 頂列：** 改成 `items_center`，spacer 加上 `flex_1`，關閉按鈕落在右邊。
- **Gallery 的 8 列：** 加上 `items_center`。
- **新增 Gallery 測試：** `rows_centre_a_button_beside_a_label` 會檢查每一頁，之後新增的範例如果又出現這種情況，測試就會失敗。

樹狀結構不變，所以不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • 新增 Gallery 測試 `rows_centre_a_button_beside_a_label`：8 頁全部檢查<br>• 新增 `the_close_button_sits_at_the_right`：在 400px 寬的 lightbox 裡，關閉按鈕貼齊右緣，頂列置中<br>• `input_group`、`mobile_stepper`、`zoom_view` 的既有測試加上置中檢查 |
| Mutation | 7 個全部被抓到：<br>• `input_group`、`mobile_stepper`、`zoom_view` 各拿掉置中<br>• `lightbox` 拿掉 spacer 的 `flex_1`<br>• `lightbox` 拿掉頂列置中<br>• Gallery Banner 那一列拿掉置中<br>其中 `input_group` 的 mutation 第一次寫錯、編譯不過，重做後才被抓到 |
| Golden | foundations_light 有 2,321 個像素改變。比對後確認只有 CopyButton 範例的文字往下移、和按鈕置中，屬於預期的改動，所以更新了 golden 截圖。另外兩張不變 |
| Gallery | 淺色和深色畫面都看過：CopyButton 一列對齊；lightbox 的 ✕ 在右上角；「125%」和 − / + 對齊 |
| 測試數量 | • workspace 2,774 個<br>• acmeui-ui full 1,206 個<br>• Gallery 309 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 已知、未處理

- **頭像那一列：** 只有頭像、沒有 Label，不在檢查範圍內，仍然靠上對齊。
- **Command Palette：** 範例下方有一大塊空白，這批沒有處理。
