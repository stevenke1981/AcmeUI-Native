# ROADMAP 107 — card 的背景 token 會跟著主題變

2026-12-15。基底 `master` @ `99c4e98`，分支 `sdk/roadmap-107-card-fill-tokens`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 106 留下一個問題：card 的底色能不能用主題 token。

`CardBuilder` 有實作 `Styled`，所以 `card(..).bg(ColorToken::Ring)` 可以編譯，但三個會畫 card 的 painter 都不讀 `card.style.background`：

- SDK 的 `acme-widgets::painter_bridge`
- Gallery 的 `content_painter.rs`
- Gallery 的測試用 renderer `render_content`

它們只畫固定的 `background_color`，或 variant 預設的底色，設了 token 也沒有效果。所以 focus_ring 只能從 `Theme::light()` 拿 ring 的顏色。

## 變更

- **三個 painter 的 card 底色**：先用 `style.background` 依目前主題解析出的 token，沒有就用固定的 `background_color`，再沒有才用 variant 的底色。這只是讓既有的 `Styled::bg` 真的生效，沒有新增 API。
- **`focus_ring`**：focused 時改用 `.bg(ColorToken::Ring)`，不再讀 `Theme::light()`。
- **`page_header`**：描述文字改用 `text_color(ColorToken::MutedForeground)`。字級仍取自 light theme 的 typography，那是大小，不是顏色。
- **source guard**：檢查範圍加入 focus_ring 和 page_header。規則改成：可以從 light theme 讀 radius 和 typography，但不能讀顏色，也不能設固定的 `.color(` 或 `.background_color(`。
- **Gallery**：Foundations 頁的 token 區塊加上 focused 的 focus_ring 和有描述的 page_header。

## 驗證

| Gate | 狀態 |
|---|---|
| `painter_bridge` `a_card_background_token_follows_the_theme_and_wins_over_a_fixed_colour` | 亮色、暗色主題都測：token 卡畫成該主題的 ring；同時設了 token 和固定色時，token 優先；只有固定色時畫固定色 |
| Gallery `token_text_is_painted_in_the_active_theme`（擴充） | 每個主題包都測亮色和暗色兩種模式：focus_ring 的底色是該主題的 ring，page_header 的描述是 muted_foreground；ROADMAP 106 原本的 link、diff 檢查照舊 |
| Mutation | 被抓到：painter_bridge 忽略 token、content_painter 忽略 token、focus_ring 或 page_header 換回 master 版本（Gallery 測試和 source guard 都失敗）。<br>存活：`render_content` 忽略 token。它是 `#[cfg(test)]` 的舊測試用 renderer，不是產品畫面的路徑；這裡改它只是為了和產品的 painter 保持一致。 |
| 既有測試 | acme-ui full 原有的 992 個、Gallery 原有的 257 個測試全部通過 |
| 真實視窗 | 用 UIA 確認，在暗色模式（「🌙 Dark」）下的 Foundations 頁，「Focused · 已聚焦」「Reports」「Monthly figures · 每月數據」「Docs · 文件」都有出現。沒有截圖，原因和 ROADMAP 106 相同，顏色由 Scene 測試驗證。沒有 panic。 |
| `cargo test --workspace` | 2,504 passed, 0 failed；acme-ui `--features full` 1,011 passed |
| 最小 feature 組合 | `inputs` 461、`layout` 585 passed，其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- 還有幾處正式程式碼會讀 `Theme::light()`：
  - **status_tray**：前景色是依底色算出的對比色，沒有對應的單一 token。要改得讓 builder 接收主題，也就是新增 API。
  - **badge、alert、banner、watermark**：已經有可以傳入主題的 builder，只有預設路徑用 light。改成 token 需要調整它們的 API 設計。
  - native.rs 和 lib.rs 本來就是在選擇要用哪個主題，不算違規。
  - sparkline、qr_code、sidebar 的使用都在測試模組裡，不在正式程式碼中。
- 使用 SDK 的人如果自己寫 painter，也要處理 card 的 `style.background` token。
