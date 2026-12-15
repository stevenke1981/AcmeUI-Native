# ROADMAP 193 — Gallery painter 畫 Muted／Plain card 和 inline dialog 的方式和 SDK 一致

2026-12-15。基底 `master` @ `f726cc2`，#217 合併後 rebase 到 `7f4952f`。分支 `sdk/roadmap-193-gallery-paint`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 190 截圖時，About 的 Muted 方塊畫成白底加邊框；追查後發現 Gallery 的 content painter 和 SDK 的 `painter_bridge` 畫法不同。

## 變更

| 項目 | SDK `painter_bridge` | Gallery（之前） | Gallery（現在） |
|---|---|---|---|
| Muted card 底色 | `muted` | `surface`（和 Plain 一樣） | `muted` |
| Plain、Muted card 邊框 | 無 | 1px `border` | 無 |
| 展開的 inline dialog（`modal: false`） | `surface_overlay` 面板，圓角 lg，1px 邊框 | 只畫內容，固定大小的 dialog 看起來像一塊空白 | 和 SDK 一樣畫面板 |

兩份 Gallery painter（畫面用的 `content_painter.rs`，以及測試用的 `main.rs` `render_content`）都已對齊；邊框寬度統一由 `card_default_border_width` 決定。Modal dialog 仍由 overlay 那一層處理，這次沒有動。

這次修正後，Gallery 裡所有 Muted card（callout、chip、avatar、dock 分頁、blockquote 等）都會照 SDK 的畫法顯示，截圖證據不再和 SDK 不一致。

還沒對齊的地方：

- card 預設圓角：SDK 是 `radii.md`，Gallery 是 `radii.sm`；
- Outlined card 底色：SDK 是 `surface`，Gallery 是 `background`。

這兩項會讓 golden 截圖大量變動，留到之後另外處理。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `card_paint_tests`：在淺色和深色下，從實際畫出的 Scene 讀回 Muted 的底色和邊框、Plain 的邊框，以及 inline dialog 面板的底色、邊框和大小 |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• Muted 不用 muted 底色<br>• Plain／Muted 仍有邊框<br>• 不畫 dialog 面板<br>• dialog 面板沒有邊框<br>（第一輪只有邊框那一項被 golden 抓到，補了測試後全部抓到） |
| Golden | `foundations_light.png` 重新 bless。差異範圍是 (224, 174)–(548, 283)，只有「Surface Finishes」兩個 Plain 方塊少了邊框 |
| 畫面 | 看過 Foundations 的 callout、chip、avatar，以及 Overlay 的 command_palette，淺色和深色都看過（暫時改的 golden 測試檔已還原） |
| 測試數量（rebase 後） | • workspace 2,727 個<br>• acmeui-ui full 1,173 個<br>• Gallery 299 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
