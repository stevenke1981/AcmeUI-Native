# ROADMAP 111 — 導覽換步驟時，會把目標捲進畫面

2026-12-15。基底 `master` @ `f2228d3`，分支 `sdk/roadmap-111-tour-reveal`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 108 會框出目前步驟的目標，但留下一項 todo「There is no scroll-to-target on a step change」。

導覽在 Overlay 頁的最底部，三張目標卡片在導覽上方。實際會遇到兩種情況，換步驟時目標在畫面外：

1. **視窗較矮**：捲到 Next 按鈕附近時，上方的目標已經捲出畫面。
2. **輔助技術**：螢幕報讀器可以在頁面任何位置 Invoke Next，這時目標可能遠在畫面下方。

## 變更（`apps/acme-gallery/src/tour.rs`）

- **`TourDemo.reveal`**：Previous、Next、Finish、Restart 生效時會設定這個旗標。結束後的導覽沒有目標，所以 Finish 不會捲動。
- **`update_tour_spotlight`**：算出目標的位置後，如果有旗標，就呼叫 `reveal_scroll` 調整捲動距離一次，並清除旗標。
- **`reveal_scroll`**：用最小的捲動量讓目標留在 viewport 內 16 px 處。目標在上方時，讓它的上緣對齊；在下方時，讓它的下緣對齊；本來就看得到時不捲動。結果會限制在 0 到 `max_scroll` 之間。
- 之後的每一幀都不會再改捲動距離，所以使用者自己捲動不會被拉回去。

## 驗證

| Gate | 狀態 |
|---|---|
| `reveal_scroll_moves_only_as_far_as_needed` | 涵蓋看得到、在上方、在下方，以及上下兩端被限制住的情況 |
| `a_step_change_scrolls_an_off_screen_target_into_view_once` | 視窗高 400 時，把 Next 捲到畫面上方，目標就跑到畫面外；用指標事件按下 Next 後，第 2 步的目標上緣剛好在 viewport 內 16 px 處；之後使用者再捲 200 px，不會被拉回去 |
| `an_off_screen_step_change_scrolls_down_and_finishing_does_not_scroll` | 在頁首直接套用 TourNext（等同 AT 的 Invoke）：目標下緣剛好在 viewport 底部往上 16 px 處。Finish 不會捲動；Restart 會再捲到第 1 步的目標 |
| Mutation | 被抓到 5 個：從不捲動、每一幀都捲動、沒有 margin、只對齊上緣、沒有限制範圍。<br>原本的「Finish 不設旗標」被證明等價（結束後沒有目標），所以改成一律設定，並加註解說明。 |
| 既有測試 | ROADMAP 108 的 7 個 tour 測試照樣通過 |
| 真實視窗（PowerShell .NET UIAutomation） | 在 Overlay 頁頂端，目標卡片「Filters · 篩選」位於 y=3363，在視窗外（視窗範圍 y 159–1209）。用 InvokePattern 按 Next 之後，卡片移到 y=1141–1172，在視窗內，畫面也出現第 2 步的文字。沒有 panic。 |
| `cargo test --workspace` | 2,521 passed, 0 failed |
| workspace Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- 捲動是直接跳過去，沒有動畫。
- 仍然沒有暗色遮罩。
