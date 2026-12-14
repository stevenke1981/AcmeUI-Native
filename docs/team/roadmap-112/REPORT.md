# ROADMAP 112 — 元件盤點測試，以及 Foundations 的展示區塊

2026-12-15。基底 `master` @ `3fe4747`，分支 `sdk/roadmap-112-gallery-inventory`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

AGENTS.md 規定每個功能都要有 Gallery 證據。我盤點後發現，Showcase Gallery（`apps/acme-gallery`）只展示精選的一部分，acme-ui 大約有 150 個公開的建構函式從來沒在 Gallery 出現過，也沒有任何地方追蹤這個缺口。

## 變更

- **盤點測試 `component_inventory_tests.rs`**：
  - 讀取 acme-ui 所有 `src/**.rs` 裡頂層的 `pub fn`，再比對 Gallery 正式程式碼（不含 `_tests.rs`）有沒有以 `name(` 或 `name::<` 呼叫它。
  - 沒被呼叫的項目必須和寫在測試裡的 `NOT_YET_IN_GALLERY` 完全一致。目前清單有 134 項，包括 native、template 這類 helper。
  - 新增元件卻沒有 Gallery 證據，或把已展示的元件從 Gallery 拿掉，測試都會失敗並列出差異。所以缺口只會在刻意更新清單時改變。
- **Foundations 頁新增「Catalog — display components」區塊**（`foundations_catalog.rs`）：
  - 展示 23 個元件：alert、banner、callout、notice、chip、kbd、kbd_combo、avatar、divider、labeled_divider、progress、skeleton、status_dot、statistic、metric_card、quote、code、empty_state、result、timeline、key_value、descriptions、indicator。
  - 每個元件都有 `catalog_<name>` 的 key，上方有一行 muted 色的說明文字。
  - `alert` 和 `banner` 用 `build(&theme)`，跟著目前的主題畫。
- **展示時發現兩個什麼都沒畫出來的元件，已修正**：
  - `divider`：原本只是高 1 px、沒有背景色的 row，在畫面上看不見。現在是撐滿寬度、底色為 `ColorToken::Border` 的線。
  - `labeled_divider`：原本只有 label、沒有線。現在是「線、muted 色的文字、線」。
  - `skeleton`：裡面沒有內容的 muted card 高度是 0，畫不出來。現在 card 用 `flex_1` 撐滿外層有尺寸的 column。

## 驗證

| Gate | 狀態 |
|---|---|
| `the_gallery_inventory_matches_the_known_gaps` | 134 項缺口和清單完全一致 |
| `every_catalog_entry_is_laid_out_and_painted` | 亮色、暗色模式下，23 個元件都有大於 0 的版面位置；捲到畫面中後，自己的範圍內至少有 2 個畫出來的 text 或 quad（說明文字之外還有元件本身） |
| `divider` 單元測試 | 是底色為 `Border` 的 row；labeled 版是「線（Border）、muted 色的 label、線」 |
| `the_muted_card_fills_the_skeleton` | card 的版面大小等於 160×12 |
| Mutation | 被抓到：從展示區塊拿掉 `kbd`（盤點測試失敗）、從清單刪掉一項（盤點測試失敗）、換回 master 的 divider（展示區塊測試失敗）、skeleton 拿掉 `flex_1`（layout 測試失敗） |
| 真實視窗（PowerShell .NET UIAutomation） | 在 Foundations 頁，區塊標題與 16 個元件的文字都找得到，包括「Backup finished · 備份完成」「or · 或」「NT$ 86,400」「Delivered · 已送達」「Syncing · 同步中」，以及說明文字「kbd_combo」。inline code 的名稱是「`cargo test -p acme-ui`」，連反引號也包含在內。沒有 panic。 |
| `cargo test --workspace` | 2,524 passed，golden 截圖也通過；acme-ui `--features full` 1,019；`inputs` 469、`layout` 593；其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- 盤點測試是文字比對：只要有呼叫就算展示過，不檢查是否真的畫出來。是否真的畫出來，由各展示區塊自己的測試驗證，例如本次的 catalog 測試。
- 還有 134 項沒有 Gallery 證據，分布在 browser、charts、desktop、inputs、layout、mobile、overlay 和其餘的 foundations。
- 有幾個本身就是 placeholder：`chip`、`status_dot`、`notice` 分別只是 label 或 card。
- inline `code` 會把反引號畫出來，螢幕報讀器也會讀到。
- `alert` 和 `banner` 只有 `build_default` 用的是亮色主題，這部分仍待你決定。
