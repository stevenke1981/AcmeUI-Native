# ROADMAP 120 — browser 佔位元件據實標示；修正 lightbox 與寫死的 key

2026-12-15。基底 `master` @ `01957c6`，分支 `sdk/roadmap-120-browser-placeholders`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

盤點剩下的 browser 元件時發現，16 個 browser 建構函式裡有 12 個只是一張卡片加一個 label，模組說明卻完全沒有提到這一點：

- `audio_player`、`video_player`：不會播放任何東西。
- `pdf_viewer`、`document_viewer`、`web_frame`、`web_preview`：不會載入或渲染任何內容。
- `map_view`：不畫地圖。
- `code_viewer`、`rich_text`：只把文字原樣顯示，沒有任何格式。
- `embed`、`media_grid`、`url_preview`：同樣只有卡片和一個 label。

12 個佔位圖表的模組說明都以 `Placeholder:` 開頭，這 12 個 browser 元件卻沒有，等於冒充成真的元件。

## 變更

- **12 個 browser 佔位元件**：
  - 模組說明一律改成以 `Placeholder:` 開頭，寫明實際只畫了什麼、缺了什麼。
  - 加進 `crates/acme-ui/tests/source_guards.rs` 的佔位清單。
  - 盤點時歸入 `PLACEHOLDERS_NOT_SHOWN`。
- **Overlay 頁新增「Catalog — media and browser components (static previews)」區塊**（`browser_catalog.rs`）：放了 3 個真的有實作的元件：`carousel` + `carousel_slide`、`lightbox`（展開狀態）、`zoom_view`。
- **展示時發現的問題，已修正**：
  - **`lightbox` 打開時高度為 0**：內容包在一個 stack 裡，所以高度是 0，後面的內容會畫在它上面，和 ROADMAP 116 的 `hover_card` 是同一個問題。現在改成用 lightbox 的 id 當 key 的 column。原本名叫 `lightbox_has_non_zero_layout_rect` 的測試其實只檢查子節點數量，現在改成真的量版面高度。
  - **寫死的 key**：`carousel` 的 `carousel-prev`/`carousel-next`、`lightbox` 的 `lightbox-close`、`zoom_view` 的 `zoom-out`/`zoom-in` 都是寫死的。現在 key 都帶上元件的 id，例如 `c_prev`、`lb_close`、`z_zoom_in`。
- **盤點**：尚未展示的實際元件從 30 項減為 14 項，佔位元件另外列出 24 項：12 個圖表、12 個 browser 元件。

## 驗證

| Gate | 狀態 |
|---|---|
| `every_browser_catalog_entry_is_laid_out_and_painted` | 亮色、暗色模式下，3 個元件都有版面位置，也都畫出了東西 |
| `lightbox_has_non_zero_layout_rect`（重寫） | 打開時有 3 個子節點，整體高度至少等於三者相加，且大於 60 |
| `the_close_key_carries_the_id`、`arrow_keys_carry_the_id`、`zoom_keys_carry_the_id` | key 分別為 `lb_close`、`c_prev`/`c_next`、`z_zoom_out`/`z_zoom_in` |
| `source_guards` 與 `placeholders_are_listed_or_captioned_as_placeholders` | 24 個佔位元件的說明都以 `Placeholder:` 開頭，也都列在佔位清單裡 |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• lightbox 改回 stack：2 個單元測試和 Gallery 測試都失敗<br>• carousel 的 key 改回寫死<br>• zoom_view 的 key 改回寫死<br>• 拿掉 audio_player 說明開頭的 `Placeholder:`：source_guards 和 Gallery 佔位測試都失敗 |
| 真實視窗（PowerShell .NET UIAutomation） | • carousel 的「Previous slide」「Next slide」都是有名字的 Button<br>• lightbox 的 Close（y=5645）、媒體卡（5747）、說明文字（5826）依序往下排，之後才是 zoom_view（5882），沒有重疊<br>• zoom_view 有「Zoom out」「125%」「Zoom in」<br>• 沒有 panic |
| `cargo test --workspace` | 2,546 passed，golden 截圖也通過；acme-ui `--features full` 1,030；`inputs` 473、`layout` 597；其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- **同一個訊息**：`carousel` 的上一張和下一張、`zoom_view` 的放大和縮小，兩個按鈕都送出同一個訊息，app 分不出使用者按的是哪一個。要改公開 API，需要你決定。
- **carousel 的頁碼點**：會被讀成「●」「○」，和 radio、rating 是同一類用符號表示狀態的問題。
- **24 個佔位元件**：要做成真的元件，需要各自的資料 API 和渲染能力。
- **剩下的缺口**：還有 14 項沒有 Gallery 證據。
