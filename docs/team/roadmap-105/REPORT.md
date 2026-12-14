# ROADMAP 105 — Gallery 的桌面通知時間到會自動關閉

2026-12-15。基底 `master` @ `00eb4c4`，分支 `sdk/roadmap-105-notification-deadline`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

todo 記著「Notification auto-dismiss timer integration」還沒做。`overlay::notification` 有 `duration_secs` 設定（預設 5 秒），但 Gallery 的桌面通知預覽要等使用者關閉才會消失。

元件本身不保存狀態，所以倒數計時要由使用它的程式負責。Gallery 早就這樣處理 mobile notification 和 snackbar，只有桌面通知還沒做。

## 變更（`apps/acme-gallery`）

- `desktop_notification()`：建立通知的程式集中到這個函式。畫面上的通知和倒數計時都從這裡取得，所以倒數時間就是元件自己的 `duration_secs`。
- 按「Show notification」：依 `duration_secs` 設定 `notification_deadline`。
- 按「Close」：清掉 deadline。
- 有 deadline 時，`background_poll_interval` 每 100 ms 輪詢一次。`background_tick` 呼叫 `expire_desktop_notification` 檢查是否到期。
- 到期時：通知隱藏，「Expired」次數加 1，hover 和 press 狀態重設，跟其他會到期的元件一樣。
- 狀態列改為「Actions · Closes · Expired」。
- 頁面一開始就顯示的那則通知不會倒數，要使用者自己關閉，和 mobile demo 的「shown until dismissed」一致。

## 驗證

| Gate | 狀態 |
|---|---|
| `a_shown_notification_dismisses_itself_after_its_duration` | deadline 落在 5 秒到 6 秒之間；有 deadline 時會輪詢；到期前 1 ms 不會關；到期時通知隱藏，狀態顯示「Expired: 1」；同一則只會到期一次；到期後停止輪詢 |
| `closing_cancels_the_deadline_and_the_first_notification_stays` | 一開始的通知過 60 秒仍在；Show 之後再 Close，deadline 就取消，之後不會被當成到期 |
| `the_background_tick_dismisses_an_overdue_notification` | deadline 已過時，`background_tick` 會關閉通知並要求重畫 |
| Mutation | 7 個被抓到：Show 不設 deadline、Close 不清 deadline、不輪詢、tick 不檢查、提早 1 ms 就到期、到期後不清 deadline、用固定 1 秒代替 `duration_secs`。<br>另有 1 個存活：「隱藏中就不到期」這個判斷是多餘的，因為 Close 一定會清掉 deadline，所以把它移除，改寫成註解。 |
| 真實視窗（PowerShell .NET UIAutomation client） | 在 Overlay 頁：<br>• 一開始狀態是「Actions: 0 · Closes: 0 · Expired: 0」<br>• Invoke「Close」後是「Closes: 1」<br>• Invoke「Show notification」後通知重新出現<br>• 約 6.8 秒後變成「Expired: 1」，「Show notification」按鈕回來<br>沒有 panic。 |
| `cargo test --workspace` | 2,497 passed, 0 failed |
| workspace Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- 元件本身仍然不會自己倒數。這是刻意的設計：由使用它的程式負責，和 mobile notification、snackbar 一致。
- 滑鼠移到通知上時不會暫停倒數，目前沒有 hover-pause 的行為。
