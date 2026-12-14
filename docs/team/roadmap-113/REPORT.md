# ROADMAP 113 — Layout 頁的展示區塊：15 個版面元件

2026-12-15。基底 `master` @ `c2c267c`，分支 `sdk/roadmap-113-layout-catalog`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 112 的盤點測試記下了 134 個還沒有 Gallery 證據的 acme-ui 建構函式。這次補上 Layout 類的元件。

## 變更

- **Layout 頁新增「Catalog — layout components」區塊**（`layout_catalog.rs`），放了 15 個元件：
  - app_bar、breadcrumb、form + form_field、grid、inset、masonry、pagination、scroll_area
  - split_panel、status_bar、stepper、tabs、settings_page、image_list、affix
- **breadcrumb 的「Gallery」連結**會送出 `SelectCategory(0)`，真的會回到 Gallery 第一頁。
- **共用的包裝函式**：加說明文字的部分抽成 `foundations_catalog::catalog`，Foundations 和 Layout 兩個區塊共用。
- **展示時發現 `image_list` 什麼都沒畫出來，已修正**：
  - 原本每個項目是 0 大小的 stack 包著 label，文字被裁掉；`cols` 也沒被用到，所有項目疊成一欄。
  - 現在每個項目是 muted 色的 placeholder 卡片，顯示替代文字，並依 `cols` 分列排列。
  - 還沒有真的載入圖片，這項 todo 仍保留。
- **盤點清單**：從 134 項減為 117 項。

## 驗證

| Gate | 狀態 |
|---|---|
| `every_layout_catalog_entry_is_laid_out_and_painted` | 亮色、暗色模式下，15 個元件都有大於 0 的版面位置，捲到畫面中時，自己的範圍內除了說明文字之外還有畫出來的東西 |
| `every_foundations_catalog_entry_is_laid_out_and_painted` | 改用共用的檢查函式後照樣通過 |
| `items_fill_rows_of_cols_visible_tiles` | `cols(2)` 加 3 個項目時，排成 2 個和 1 個兩列；每張卡片的版面大小都超過 20×10 |
| 盤點測試 | 117 項和清單一致 |
| Mutation | 換回 master 的 `image_list`，Gallery 的展示區塊測試會失敗 |
| 真實視窗（PowerShell .NET UIAutomation） | 在 Layout 頁找到區塊標題，以及「Inbox · 收件匣」「Layout · 版面」「Email · 電子郵件」「Ln 12, Col 4」「Night market」「Pinned · 置頂」等文字。breadcrumb 的「Gallery」是一個 Button；Invoke 後切到 Design System 頁，Layout 的展示區塊也不見了。沒有 panic。 |
| `cargo test --workspace` | 2,525 passed，golden 截圖也通過；acme-ui `--features full` 1,019；`inputs` 469、`layout` 593；其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- **stepper**：目前步驟的名稱是「▶ Pay」，螢幕報讀器會連「▶」一起讀出來。這是只用符號表示狀態的問題，要有 role/state API 才能處理，這要你決定。
- **inputs 的 `form_field`**：盤點是按名稱比對，所以 `inputs::form_field` 因為和 `layout::form_field` 同名，也被算成已展示。
- **pagination**：沒有設定 `on_page_change`，所以這裡只是靜態展示。
- **剩下的缺口**：還有 117 項沒有 Gallery 證據，分布在 browser、charts、desktop、inputs、mobile、overlay 和其餘的 foundations。
