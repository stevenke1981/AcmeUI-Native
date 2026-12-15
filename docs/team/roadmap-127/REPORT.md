# ROADMAP 127 — carousel、zoom_view、action_sheet 的訊息；command_bar、accordion 的 id

2026-12-15。基底 `master` @ `e79fc12`，分支 `sdk/roadmap-127-api-messages`。執行模式：Claude Opus 5.5 單一寫入者。依據：[owner 決定](../../status/owner-decisions-2026-12-15.md)的 `command_bar`、`accordion`、`carousel`／`zoom_view`、`action_sheet` 四項。

## 變更

| 元件 | 原本 | 現在 |
|---|---|---|
| `carousel` | 只有 `on_change`，左右兩個箭頭送出同一個訊息，分不出是哪一個 | 改成 `on_prev`、`on_next`，各箭頭送自己的訊息；`on_change` 移除 |
| `zoom_view` | 只有 `on_zoom_change`，放大、縮小送同一個訊息 | 改成 `on_zoom_in`、`on_zoom_out`；`on_zoom_change` 移除 |
| `action_sheet` | Cancel 按鈕什麼都不送 | 新增 `on_cancel`；沒設定時維持不送 |
| `command_bar` | key 固定為 `command-bar`、`cmd-search`、`cmd-action-{n}`，同一頁放兩個會衝突 | 新增 `.id()`：bar 用 id 當 key，搜尋框是 `{id}_search`，動作按鈕是 `{id}_action_{n}`，n 和原本一樣是它在項目中的位置。不呼叫時 key 不變 |
| `accordion` | 標題 key 固定為 `accordion-title-{n}`，無障礙樹看不出展開狀態 | 新增 `.id()`：column 用 id 當 key，標題是 `{id}_title_{n}`；不呼叫時 key 不變。每個標題回報 expanded |

- **acmeui-style**：`AccessState` 新增 `expanded: Option<bool>`，`Styled` 新增 `access_expanded`；bridge 用 `set_expanded` 送出。
- **Gallery**：
  - 目錄頁的 carousel 會記住目前頁碼，箭頭可以切換，到頭會繞回；zoom_view 每次放大或縮小 25%，範圍 25% 到 400%。
  - action sheet 按 Cancel 會顯示「Sheet: cancelled」。
  - command_bar 用 `.id("catalog_command_bar")`，accordion 用 `.id("catalog_accordion")`。

## 驗證

| Gate | 狀態 |
|---|---|
| 元件測試 | 新增：<br>• `the_arrows_send_their_own_messages`<br>• `the_zoom_buttons_send_their_own_messages`<br>• `cancel_sends_on_cancel_and_nothing_without_it`<br>• `without_an_id_the_keys_stay_as_they_were`、`an_id_keys_the_bar_search_and_actions`<br>• `an_id_keys_the_accordion_and_its_titles`、`each_title_reports_whether_its_section_is_expanded` |
| bridge 測試 | `access_expanded_reports_a_disclosure` |
| Gallery 測試 | `action_sheet_cancel_reaches_the_gallery`、`the_catalog_carousel_and_zoom_view_buttons_change_their_state`（用真實版面的點擊座標）；Gallery 共 287 passed |
| Mutation | 以下 6 種改動都會讓測試失敗：<br>• 上一張箭頭改送 `on_next`<br>• 縮小按鈕改送 `on_zoom_in`<br>• Cancel 不送 `on_cancel`（第一次的改法編譯不過，換一種寫法重做）<br>• command_bar 有 id 時不改動作按鈕的 key<br>• accordion 標題不回報 expanded<br>• bridge 不套用 expanded |
| 真實視窗（PowerShell .NET UIAutomation） | • Slides 原本是「1 of 2」，按 Next slide 變「2 of 2」，按 Previous slide 回到「1 of 2」<br>• 縮放原本是 125%，按 Zoom in 變 150%，按兩次 Zoom out 變 100%<br>• action sheet 按 Share 顯示「Sheet: Share · 分享」，再按同一個 sheet 的 Cancel 顯示「Sheet: cancelled」<br>• 沒有 panic |
| `cargo test --workspace --no-fail-fast` | 2,575 passed，含 benchmark 的記憶體配置預算和 golden 截圖；acmeui-ui `--features full` 1,048；`foundations` 240、`desktop` 317、`mobile` 400、`browser` 35；其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acmeui-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制與發現

- **expanded 在 UIA 看不到**：鎖定的 `accesskit_windows` 0.29.2 沒有實作 ExpandCollapse provider。狀態確實在 AccessKit 樹裡，bridge 測試有涵蓋。這和 ROADMAP 126 的 `aria_current` 是同一類限制，要升級 AccessKit 才能解決。
- **accordion 標題按了不會展開或收合**：標題按鈕沒有 `on_click`，`open` 只能由呼叫端決定。要加 `on_toggle` 之類的 API 需要 owner 決定。
- **破壞性變更**：`CarouselBuilder::on_change`、`ZoomViewBuilder::on_zoom_change` 已移除，`AccessState` 多了 `expanded` 欄位。
