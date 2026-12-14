# ROADMAP 116 — Overlay、Mobile、Layout 頁的展示區塊

2026-12-15。基底 `master` @ `03f26ca`，分支 `sdk/roadmap-116-overlay-mobile-catalog`。執行模式：Claude Opus 5.5 單一寫入者。

## 變更

- **新增展示**（`overlay_mobile_catalog.rs`）：
  - Overlay 頁的「Catalog — overlay components (inline previews)」：`hover_card`（展開狀態）。
  - Mobile 頁的「Catalog — mobile components (static previews)」：`bottom_nav` + `bottom_nav_item`、`bottom_sheet`、`pull_to_refresh`、`search_bar`。
  - Layout 頁的既有展示區塊：補上 `section` 和 `resizable`。
- **`hover_card` 的 bug，展示時抓出，已修正**：
  - 原本展開時，觸發元素和卡片放在同一個 stack。stack 不會依子元件撐出高度，所以整個 hover_card 高度是 0。卡片直接蓋在觸發元素上，後面的內容也會畫在它們上面。
  - 現在卡片排在觸發元素正下方，用 column 排列，間距 4。
- **這次刻意不展示**：
  - **`backdrop`**：它說自己是 modal 後面的遮罩，實際上卻是一個沒有背景的 stack，什麼都不畫。主題裡也沒有遮罩用的 ColorToken；dialog 的遮罩是從陰影色算出來的。新增 token 屬於公開 API 擴充，需要你決定。
  - **`command_palette`、`confirm_dialog`**：兩者都是 modal dialog。如果一直開著，會在整個 Overlay 頁蓋上遮罩並擋住點擊。另外，`Dialog` 的標題目前既沒有畫出來，也不在無障礙樹裡：UIA 找不到「Command Palette」和「Delete draft?」。這是 acme-widgets 的 bug，留到下一批處理。
- **盤點**：尚未展示的實際元件從 63 項減為 55 項。

## 驗證

| Gate | 狀態 |
|---|---|
| `every_overlay_mobile_and_extra_layout_entry_is_laid_out_and_painted` | 亮色、暗色模式下，Overlay、Mobile、Layout 三頁的新元件都有版面位置，也都畫出了東西 |
| `an_open_card_sits_under_its_trigger` | 卡片位於觸發元素下方，整體高度至少等於兩者相加 |
| 既有的 hover_card 測試 | 4 個原本寫死 Stack 結構的測試改成 Column |
| Mutation | 換回 master 的 stack：Gallery 展示區塊測試和新的單元測試都會失敗 |
| 真實視窗（PowerShell .NET UIAutomation，最終版本） | • Overlay 頁的觸發元素「@meilin」在 y=4509，高 31；卡片文字在 y=4559，位於觸發元素下方<br>• 兩個 dialog 沒有出現<br>• 前一個版本的檢查也在 Mobile 頁找到 7 段文字、在 Layout 頁找到 section 和兩個 panel<br>• 沒有 panic |
| `cargo test --workspace` | 2,533 passed，golden 截圖也通過；acme-ui `--features full` 1,023；`inputs` 472、`layout` 596；其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- **`hover_card` 不是浮動的**：現在卡片排在觸發元素下方，會把後面的內容往下推。要真正浮在畫面上，需要 overlay 圖層。
- **`backdrop`**：需要一個遮罩用的 token，要你決定。
- **`Dialog` 標題**：既沒有畫出來，也沒有放進無障礙樹，是下一批的工作。
- **剩下的缺口**：還有 55 項沒有 Gallery 證據。
