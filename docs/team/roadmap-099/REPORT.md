# ROADMAP 099 — Popover panels reachable by assistive technology

2026-12-14。基底 `master` @ `8f703d4`，分支 `sdk/roadmap-099-popover-a11y`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

把 Overlay 頁的 tree 印出來後發現：

- Context menu 本身沒有問題，項目有 bounds，ID 也和 hit node 一致。
- 子選單項目「Copy path · 複製路徑」在 tree 裡用的是頁面的 retained ID（`0xa3`），但沒有 bounds。它的 hit node 則是 popup layout 的 `2^56+1`，所以 AT 按下 `0xa3` 時找不到 hit region。Dropdown 的選項也一樣。

原因：Popover 只把 anchor 放進頁面的 layout。面板是用 `overlay_layout` 另外排版的，這套 layout ID 每次都從 2^56 開始，而且和 retained ID 無關。

## 變更（`apps/acme-gallery`）

- `accessibility.rs`：
  - 新增 `panel_ids`：同步走過面板的 widget 和 detached layout，用 `RetainedBinding::id_for`（以 widget 位址查詢）把每個 layout ID 對到 retained ID。Popover 和 Tooltip 的 layout 就是它們第一個子節點的 layout，所以先展開再對應。如果 layout 和 widget 的子節點數量不一致，就不往下對應，不用猜的。
  - 新增 `panel_bounds`。`accessibility_tree_update` 把這些矩形補到對應的匯出節點上。面板矩形和頁面內容用同一套座標，所以跟著頁面的 scroll translation 走。
- `overlay_preview.rs`：
  - `paint_menu_popups` 收集面板的 hit region 之後，把這個面板的 hit node 改成 retained ID，並記下矩形。
  - `sync_overlay_preview` 每幀先清掉 `panel_bounds`。
- `frame.rs`：AT 已要求 tree、而且這一幀用了 retained binding 時，建立 binding 並傳給 overlay preview。

## 驗證

| Gate | 狀態 |
|---|---|
| `submenu_and_dropdown_panels_export_their_controls_at_the_painted_place` | 「Copy path」的 hit node 是 retained ID，匯出的 bounds 等於 hit rect；Dropdown 的 3 個選項都有 retained ID 和 bounds |
| `an_accessibility_click_on_a_dropdown_item_selects_it` | AT Click「Export Scene」後，`dropdown_status` 變成 "Export Scene" |
| `panel_bounds_go_away_with_the_panel` | 關閉 dropdown 後，矩形被清空 |
| `panel_ids_pair_each_detached_layout_node_with_its_retained_widget` | 用一個含巢狀 Popover 和 Tooltip 的面板，以 retained layout 和 detached layout 的平行走訪當基準，結果完全一致 |
| Mutation：hit node 沒改成 retained ID、沒補 bounds、矩形沒清空、Popover 沒展開、Tooltip 沒展開 | 全部被測試抓到 |
| Mutation：拿掉子節點數量的檢查 | 存活。目前沒有結構對不上的面板，這個檢查是防禦性的 |
| 真實視窗（autogui UIA） | UIA Invoke「Actions ▾」打開 dropdown 後，「Export Scene」有自己的 bounds，位在觸發按鈕下方。UIA Invoke 它之後，狀態變成「Dropdown: Export Scene (closed)」，沒有 panic |
| `cargo test --workspace` | 2,470 passed, 0 failed |
| workspace Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- 某一幀如果沒用 retained binding（reconcile fallback），面板在那一幀仍無法觸發。
