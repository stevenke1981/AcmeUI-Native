# ROADMAP 110 — 滑鼠停在通知上時，倒數會暫停

2026-12-15。基底 `master` @ `1e19faf`，分支 `sdk/roadmap-110-notification-hover-pause`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 105 讓 Gallery 的桌面通知在 `duration_secs` 到了之後自行關閉，但留下一項 todo「There is no hover-pause of the countdown」：使用者把滑鼠停在通知上看內容時，通知還是會消失。

元件本身不保存狀態，倒數是由 Gallery 負責，所以暫停也在 Gallery 端處理，不需要新增 API。

## 變更（`apps/acme-gallery`）

- **記錄位置**：每一幀記下通知卡片在頁面上的位置（`notification_rect`）。只在 Overlay 頁、而且通知正在顯示時才記錄。
- **判斷游標**：`route_event` 收到每一個 `PointerMoved` 時，都先檢查游標在不在卡片上，再交給各頁處理。所以即使 Overlay 頁的 preview 處理器先收走事件，也不會漏掉。
  - 游標必須在 viewport 內。
  - 判斷時會加上捲動距離，把視窗座標換回頁面座標。
- **暫停與繼續**：
  - 游標移進卡片時，保存剩下的時間（`notification_paused`），並取消 deadline，這段期間不會 poll。
  - 游標移出卡片，或收到 `PointerLeft` / `CursorLeft`（離開視窗）時，用剩下的時間重新設定 deadline。
  - 按 Close 或 Show 時會清除暫停狀態。
- **狀態列**：暫停時在結尾加上「 · Countdown paused」。

## 驗證

| Gate | 狀態 |
|---|---|
| `hovering_pauses_the_countdown_and_leaving_resumes_it` | 游標移到卡片上：deadline 變成 `None`，剩下的時間介於 4 到 5 秒，沒有 poll，狀態列顯示「Countdown paused」，一分鐘後仍不會關閉；在卡片內移動不會有變化。移開後：新的 deadline 等於「移開的時間點加上剩下的時間」，時間到前 1 ms 不會關閉，時間到才關閉。 |
| `leaving_the_window_resumes_and_closing_while_paused_cancels` | 收到 `PointerLeft` 會繼續倒數；暫停中按 Close，deadline 和暫停狀態都會清除，之後也不會自行關閉 |
| `the_pause_follows_the_scrolled_card_and_only_the_overlay_page` | 捲動 120 px 後，移到卡片實際的位置會暫停；換到其他頁面就沒有卡片位置，也不會暫停 |
| Mutation | 被抓到 8 個：不暫停、繼續時重設成完整時間、不繼續、忽略捲動、忽略 `PointerLeft`、Close 沒清除暫停狀態、狀態列沒有提示、hover 判斷沒有回報需要重繪。<br>存活 1 個：拿掉「只在 Overlay 頁」的判斷。其他頁面本來就沒有這個 key，結果等價。 |
| 既有測試 | ROADMAP 105 的 3 個通知測試照樣通過，狀態列的文字也沒變 |
| 真實視窗（PowerShell .NET UIAutomation） | Invoke Close、Show 之後，約 5.3 秒狀態變成「Expired: 1」，原本自行關閉的行為沒有被破壞。沒有 panic。 |
| 真實視窗中的滑鼠停留暫停 | **未驗證**。截取視窗時被其他視窗擋住而被拒絕，所以不能用 autogui 移動游標；我也沒有繞過 autogui 直接呼叫 Windows API 移動使用者的游標。這部分由事件層級的測試驗證。 |
| `cargo test --workspace` | 2,518 passed, 0 failed |
| workspace Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- 只有滑鼠停留會暫停。鍵盤焦點在通知的按鈕上時不會暫停。
- 真實視窗中的滑鼠停留還沒有驗證。
