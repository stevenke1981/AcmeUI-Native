# ROADMAP 096 — Assistive-technology focus ring

2026-12-14。基底 `master` @ `f430a64`，分支 `sdk/roadmap-096-at-focus-ring`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 094 之後，螢幕閱讀器可以把 focus 移到展示 Gallery 的控制項上，但畫面上看不出 focus 在哪裡（todos 094）。

## 變更（`apps/acme-gallery`）

- `accessibility.rs`：
  - 新增 `paint_accessibility_focus`。AT focus 落在有 hit region 的控制項上時，在外面 2 px 處畫一圈 2 px 外框：顏色是 `theme.colors.ring`，圓角是 `theme.radii.md + 2`。顏色和圓角都來自主題，沒有寫死。
  - 頁面內的控制項：外框跟著 scroll 位移，並裁切在 viewport 內。
  - 新增 `release_on_input`。使用者按下滑鼠或鍵盤，代表自己接手了輸入，AT focus 和外框都會清掉；有清掉外框時會回報需要重繪。
- `main.rs`：
  - 原本 `Application::event` 的內容搬到 `route_event`。`event` 先呼叫 `release_on_input`，再交給 `route_event`。
  - `frame` 在 overlay preview 之後畫 AT 外框。

## 驗證

| Gate | 狀態 |
|---|---|
| `assistive_focus_is_outlined_in_the_ring_colour` | Focus 後多一個 ring 色的外框，位置是 hit rect 往外 2 px |
| `a_page_control_ring_moves_with_the_scroll` | 捲動 30 px 後，外框的 y 也減少 30 |
| `pointer_and_key_input_release_the_assistive_focus` | 按下滑鼠和按下鍵盤都會清掉 focus，回報要重繪，外框也消失；沒有 AT focus 時不會要求重繪 |
| Mutation：不畫外框 | 外框測試失敗 |
| Mutation：外框不套 scroll | 捲動測試失敗 |
| Mutation：輸入時不放掉 focus | 輸入測試失敗 |
| 真實視窗（autogui UIA） | UIA Focus「Inputs」後，該 Button 變成 focused。視窗被其他視窗蓋住，autogui 拒絕截圖，也沒有改用全螢幕截圖 |
| CPU renderer 預覽（亮、暗主題） | 第三個側欄項目外有清楚的圓角 ring。這是暫時加的測試，用完已移除，檔案用 `cmp` 確認已還原 |
| `cargo test --workspace` | 2,454 passed, 0 failed |
| workspace Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- 只有具備 hit region 的控制項會畫外框；focus 在文字之類的節點上時不畫。
- 鍵盤 focus 仍由各個 demo 自己管理，沒有和 AT focus 合併。
