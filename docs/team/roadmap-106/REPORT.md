# ROADMAP 106 — link、diff、search bar 與拖曳把手的文字顏色跟著主題走

2026-12-15。基底 `master` @ `560e459`，分支 `sdk/roadmap-106-color-tokens`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 104 發現 `search_bar` 和 `drag_region` 的文字顏色是直接從 `Theme::light()` 讀出來的。這違反 AGENTS 的規則：元件不可以寫死主題顏色。

這次往下查，acme-ui 的正式程式碼裡有 28 處用到 `Theme::light()`。原本以為要修就得新增 API，結果發現不用：

- `acme-style` 已經有 `ColorToken`，可以指定 Primary、MutedForeground、Success 這類顏色角色。
- label 已經能用 `Styled::text_color(ColorToken)` 設定。
- Gallery 的 painter（`content_painter.rs`、`apps/gallery`）畫 label 時，會先依目前的主題解析這個 token，沒有才用固定的 `label.color`。
- hero、section、image_gallery、action_sheet 早就這樣做。

所以只要把固定顏色換成 token 就好，不需要改 API。

## 變更（`crates/acme-ui`）

| 元件 | 原本 | 改成 |
|---|---|---|
| `link`（沒有 `on_click` 時） | `Theme::light()` 的 primary／disabled_foreground | `ColorToken::Primary`／`DisabledForeground` |
| `diff_viewer` | light 的 success／danger／muted_foreground | `Success`／`Danger`／`MutedForeground` |
| `search_bar` | light 的 muted_foreground／foreground，以及 light 的 `typography.body` | `MutedForeground`／`Foreground`；字級改用目前主題的預設值 |
| `drag_region` | light 的 muted_foreground | `MutedForeground` |

- `search_bar` 的 `radii.lg` 仍然讀 light theme。它是形狀數值不是顏色，不在這次範圍內。
- Gallery 的 Foundations 頁新增「Theme-token text — link and diff」區塊，放一般 link、停用 link 和 diff_viewer。

## 驗證

| Gate | 狀態 |
|---|---|
| Gallery `token_text_is_painted_in_the_active_theme` | 每個主題包都測亮色和暗色兩種模式。從畫好的 Scene 讀回文字顏色：link 是該主題的 primary，停用 link 是 disabled_foreground，diff 有 success 和 danger。把 link.rs 換回 master 版本時，暗色模式畫出的是 light 的 primary `#2563EB`，測試失敗；diff_viewer 換回去也一樣失敗。 |
| `crates/acme-ui/tests/theme_tokens.rs`，4 個測試 | 四個元件的 label 都沒有固定顏色，而且用的是預期的 token。另外確認這些 token 在亮色和暗色主題下解析出的顏色不同。 |
| `source_guards::token_coloured_components_do_not_read_the_light_theme` | 這四個檔案的正式程式碼不得讀 `Theme::light()`（search_bar 只能讀 radius），也不得用 `.color(` 設固定顏色 |
| Mutation | 四個元件檔案逐一換回 master 版本，行為測試和 source guard 都會失敗 |
| 真實視窗 | 用 UIA 確認 Foundations 頁有出現新區塊，「☀ Light」切成「🌙 Dark」，並用 ScrollItemPattern 把區塊捲進畫面。截取視窗時，因為有別的視窗擋住而被拒絕；依隱私規則不改用整個螢幕的截圖，顏色改由上面的 Scene 測試驗證。沒有 panic。 |
| `cargo test --workspace` | 2,503 passed, 0 failed；acme-ui `--features full` 1,011 passed |
| 最小 feature 組合 | `inputs` 461、`layout` 585 passed，其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- 還有 24 處 `Theme::light()` 沒改。
  - 有些已經有可傳入主題的 builder，只有預設路徑用 light：badge、alert、banner、watermark。
  - 有些是繪製 canvas 或 card 的底色：focus_ring、sparkline、qr_code、status_tray、page_header、sidebar、native、lib.rs。
  - card 的底色目前只有固定值（`background_color(ThemeColor)`），painter 是否會解析 `style.background` 的 token 還沒確認。這部分要另外處理。
- 只有 Gallery 的兩個 painter 會解析 label 的 `text_color` token。如果使用 SDK 的人自己寫 painter，也必須處理這個 token；這和 hero、section 等元件既有的要求相同。
