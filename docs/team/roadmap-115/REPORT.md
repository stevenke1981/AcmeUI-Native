# ROADMAP 115 — 基礎元件的展示區塊，以及另外列出的佔位元件

2026-12-15。基底 `master` @ `e80ad29`，分支 `sdk/roadmap-115-foundations-primitives`。執行模式：Claude Opus 5.5 單一寫入者。

## 變更

- **Foundations 頁新增「Catalog — primitives, typography and lists」區塊**（`primitives_catalog.rs`），放了 22 個元件：
  - 文字類：title、paragraph、text、text_block、hero
  - 容器與排版類：accordion、list + list_item、h_flex、v_flex、flex、spacer、aspect_ratio
  - 標示類：tag、icon、spinner、button_hint
  - 其他：skeleton_shape、line_numbers、drag_region、drop_zone、media_card、thumbnail
- **展示時抓出 2 個 acme-ui bug，已修正**：
  - **`accordion`**：
    - 每個段落標題都用同一個 key `accordion-title`，所有段落共用一個 retained 身分，Gallery 的 retained 測試因此失敗。
    - 現在標題的 key 依段落編號命名，為 `accordion-title-<index>`。
  - **`skeleton_shape`**：
    - 設定的 `width` 和 `height` 沒有套用，卡片的版面大小是 0，什麼都沒畫出來。
    - 現在會套用設定的寬高；圓角依形狀決定：Circle 是半徑、Rounded 8、Text 4、Rect 0。
- **佔位元件另外列出**：
  - 盤點測試把 12 個佔位圖表放在 `PLACEHOLDERS_NOT_SHOWN` 清單。它們不收資料、不畫任何東西，所以不展示。
  - 新增測試 `placeholders_are_listed_or_captioned_as_placeholders`，檢查兩件事：
    - 模組說明開頭是 `Placeholder:` 的每個建構函式，不是列在這份清單裡，就是在 Gallery 中帶著標明「placeholder」的說明文字展示。
    - 清單裡的每一項都仍然是佔位實作。
  - 114 展示的 `textarea` 的說明文字改成「textarea · placeholder: read-only display, not an editor」。
- **盤點**：尚未展示的實際元件從 98 項減為 63 項，另有 12 項佔位圖表另外列出。

## 驗證

| Gate | 狀態 |
|---|---|
| `every_primitives_catalog_entry_is_laid_out_and_painted` | 亮色、暗色模式下，22 個元件都有版面位置，也都畫出了東西 |
| `section_titles_have_distinct_keys` | 3 個段落的 key 是 `accordion-title-0/1/2` |
| `the_card_lays_out_at_the_builder_size_and_radius` | Text 160×16，半徑 4；Circle 40×40，半徑 20；Rect 80×30，半徑 0 |
| Gallery retained 測試 | 修正前 3 個失敗（Foundations 頁有 29 處 binding 不一致），修正後通過 |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• accordion 改回共用 key：單元測試和 3 個 retained 測試失敗<br>• 拿掉 skeleton_shape 的寬高：單元測試和展示區塊測試失敗<br>• 拿掉 textarea 的 placeholder 標示：佔位測試失敗<br>• 移除 box_plot 說明開頭的 `Placeholder:`：佔位測試失敗 |
| 真實視窗（PowerShell .NET UIAutomation） | • Foundations 頁找到區塊標題和 15 段新元件的文字<br>• accordion 的兩個段落標題都是 Button<br>• Inputs 頁的 textarea 說明文字已標明 placeholder<br>• 沒有 panic |
| `cargo test --workspace` | 2,531 passed，golden 截圖也通過；acme-ui `--features full` 1,022；`inputs` 472、`layout` 596；其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- **`accordion`**：它本身不收 id，同一頁放兩個 accordion 時，標題的 key 仍會相同。要解決得改公開 API，需要你決定。另外，段落標題目前沒有回報展開或收合的狀態。
- **12 個佔位圖表**：要做成真的圖表，得先設計收資料的公開 API，需要你決定。
- **`watermark`**：它的預設 builder 會固定使用亮色主題，也需要你決定，所以這次沒有展示。
- **剩下的缺口**：還有 63 項沒有 Gallery 證據，分布在 browser 16、desktop 13、inputs 12、mobile 5、overlay 4、layout 2、foundations 1。
