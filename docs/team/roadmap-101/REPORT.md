# ROADMAP 101 — Screen readers can scroll to text; the focus ring outlines any node

2026-12-14。基底 `master` @ `cc312ec`（實作時的基底是 `857e908`，之後 rebase 到 ROADMAP 100 之上），分支 `sdk/roadmap-101-focus-any-node`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

- ROADMAP 096 的 todo 寫著：AT focus ring 只畫在有 hit region 的控制項上。
- 檢查後發現，同一個限制也影響 `ScrollIntoView`：Gallery 只透過 hit region 找位置，文字節點找不到，所以不會捲動。
- 更根本的問題是 acme-accessibility 沒有任何節點宣告 `Action::ScrollIntoView`。在 Windows 上，AccessKit 只有在節點宣告了這個 action 時才提供 UIA ScrollItemPattern。所以螢幕報讀器讀到 viewport 外的文字時，根本送不出捲動請求。

## 變更

- **`acme-accessibility`：**
  - 有 bounds 的節點都宣告 `ScrollIntoView`，這和瀏覽器的做法一致。
  - 沒有 bounds 的節點不宣告。
  - 文字仍然不宣告 `Focus`，所以 Tab 順序和 focus 行為不變。
- **`apps/acme-gallery`：**
  - 新增 `node_rect(node)`，依序回傳以下三者中第一個有的位置，以及是否跟著頁面捲動：
    1. 控制項的 hit region。
    2. 開著的 popover 面板矩形（ROADMAP 099）。
    3. 頁面 layout 矩形。
  - snackbar（overlay）節點只走第一項。
  - 頁面 layout 矩形由 `collect_page_bounds` 收集：AT 啟用時，`update_frame_accessibility` 每幀重新走過 layout tree，記下每個節點的矩形；scroll view 底下的節點標為會捲動，scroll view 本身不算。
  - focus ring（`paint_accessibility_focus`）和 `scroll_into_view` 都改用 `node_rect`。

## 驗證

| Gate | 狀態 |
|---|---|
| `painted_nodes_can_be_scrolled_into_view_but_text_is_not_focusable`（acme-accessibility） | 有 layout 的文字和按鈕都宣告 `ScrollIntoView`，文字不宣告 `Focus`；沒有 layout 時都不宣告 |
| `page_bounds_agree_with_hit_regions` | 每個 hit region 的矩形和是否捲動，都和 `page_bounds` 一致（以既有的 hit region 當基準）；連續兩幀後每個節點只有一筆；scroll view 本身不算會捲動 |
| `a_focused_text_node_is_outlined_where_it_is_exported` | AT focus 可見的頁面文字後，只畫出一個 ring，位置是匯出 bounds 往外擴 2px |
| `scroll_into_view_brings_page_text_into_the_viewport` | viewport 外最下方的文字被捲到 viewport 內 |
| `a_focused_passive_node_in_an_open_panel_is_outlined_at_the_panel` | dropdown 面板裡沒有 hit region 的節點：先 ScrollIntoView 把它捲進畫面（面板維持開著），focus 後 ring 畫在面板矩形上，並跟著捲動 |
| Mutation：拿掉頁面矩形 fallback、捲動旗標永遠不成立、每幀不清空、scroll view 自己算會捲動、ring 忽略捲動旗標、拿掉面板 fallback、沒宣告 `ScrollIntoView` | 7 個全部被測試抓到 |
| 真實視窗（PowerShell .NET UIAutomation client） | Text「Slide 1 · Overview」原本在 top=9187（遠在 viewport 下方），現在提供 ScrollItemPattern。呼叫 `ScrollIntoView()` 後，它移到 976–1007，在視窗內（視窗底部是 1007）。沒有 panic。 |
| `cargo test --workspace` | rebase 前 2,475 passed；rebase 到 ROADMAP 100 之上後 2,477 passed，0 failed |
| workspace Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- 文字沒有宣告 `Focus`，所以 UIA 的 `SetFocus` 無法把 focus 放到文字上。文字的 focus ring 只會在 AT 自己送出 Focus 請求時出現。真正有用的是 ScrollIntoView：Narrator 和 NVDA 的瀏覽模式靠它把正在讀的文字捲進畫面。
- snackbar 的訊息文字沒有 hit region，也不在頁面 layout 裡，所以沒有 ring。
- Narrator、NVDA 實際朗讀時會不會捲動，屬於 E1，`NOT_RUN`。
