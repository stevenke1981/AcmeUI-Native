# ROADMAP 091 — No made-up press point for accessibility actions (checklist A3, part)

2026-12-14。基底 `master` @ `abf1a5e`，分支 `sdk/roadmap-091-a11y-missing-bounds`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

checklist A3 指出：`acme-accessibility` 在找不到 bounds 時靜默回傳 `(0,0)`。

`route_action` 處理 Click、Activate、Expand、Collapse 時，會從 layout snapshot 或 tree 算出目標的按壓點。目標沒有 bounds 時（snapshot 缺這個節點，或這個 id 根本不存在），按壓點會退回 `(0, 0)`，然後真的送出一次 `PointerButton` press。

視窗左上角通常就是 sidebar 的第一個按鈕。所以輔助技術「點」一個找不到的節點，可能會啟動另一個控制項，而且沒有任何訊號。

驗收條件：缺 bounds 時要有可觀測的診斷，不能用假座標。

## 變更

- `press_point` 改為回傳 `Option`。
- 指標類 action（Click、Activate、Expand、Collapse）找不到 bounds 時，只回傳 `FocusChanged`：focus 只需要 node id，不需要座標。
- 新增 `RoutedAction { events, missing_bounds }`、`route_action_checked` 和 `handle_request_checked`。`missing_bounds` 指出是哪個目標缺了 bounds，host 可以記錄下來，或改用 `activation_message`（ADR 0006）啟動。`route_action` 和 `handle_request` 仍回傳 `Vec<PlatformEvent>`，也就是 `.events`。
- 更新 rustdoc 的座標說明。repo 內沒有 crate 外部的呼叫端。

## 驗證

| Gate | 狀態 |
|---|---|
| `pointer_actions_without_bounds_focus_only_and_report_the_target` | 兩種情況：沒有 snapshot，以及 snapshot 只有別的節點。四種指標 action 都只回傳 `FocusChanged`，`missing_bounds` 指向目標，而且和 `route_action` 結果一致 |
| `resolved_and_non_pointer_actions_report_no_missing_bounds` | 有 bounds 的 Click 仍是 focus 加 press；Focus 和 ScrollIntoView 不回報缺 bounds |
| `handle_request_composes_mapping_and_routing` | 新增：checked 版本會回報缺 bounds 的 Click；不支援的 request 回傳 `RoutedAction::default()` |
| 舊測試 | 刪除兩個斷言「按在 `(0,0)`」的測試，由上面兩個新測試取代。另外四個斷言「Click/Activate 產生兩個事件」的測試，改成給目標節點真實的 bounds |
| Mutation：恢復 `(0,0)` fallback | 2 個測試失敗；已還原 |
| `cargo test --locked --workspace` | 2,427 passed, 0 failed（rebase 前，基底 `c5d3027`） |
| workspace 與 `acme-ui` all-features Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

平台 adapter 的接線（A3 的另一部分）在 ROADMAP 092。
