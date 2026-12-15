# ROADMAP 124 — 焦點在通知裡時暫停倒數

2026-12-15。基底 `master` @ `3a24569`，分支 `sdk/roadmap-124-notification-focus`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 110 讓滑鼠停在桌面通知上時暫停倒數，但 todos 還留著一項：「鍵盤焦點在通知裡時不會暫停」。

使用螢幕報讀器或鍵盤的人，可能正要按 Undo，通知卻自己消失了。這違反 WCAG 2.2.1：時間限制要能暫停。

## 變更

- **Gallery（`notification.rs`、`main.rs`）**：
  - 新增 `notification_hold`：滑鼠在通知上，或輔助技術的焦點在通知裡的任何節點上（Undo 或 Close），就暫停倒數。兩者都不成立時，用剩下的時間恢復倒數。
  - 以下三個時機都會檢查一次：
    - 每次輔助技術的動作之後
    - 每個平台事件之後：按鍵或滑鼠按下會釋放焦點，倒數就會恢復
    - 每次檢查是否到期之前
  - 滑鼠是否在通知上，改存成 `notification_pointer_over`，和焦點一起判斷。
- **acme-ui `notification`**：Undo 和 Close 按鈕原本的 key 寫死成 `notif_action`、`notif_close`，現在改成帶上通知的 id，例如 `toast_action`。

## 驗證

| Gate | 狀態 |
|---|---|
| `focus_inside_pauses_the_countdown_and_leaving_resumes_it` | 以下三步都依預期運作：<br>• 焦點設到 Undo：倒數暫停；60 秒後仍不會到期<br>• 焦點移到側邊欄：用剩下的時間恢復倒數<br>• 焦點再回到 Undo 後按 Escape：焦點被釋放，倒數恢復 |
| `button_keys_carry_the_id` | 兩個按鈕的 key 依序是 `toast_action`、`toast_close` |
| `hovering_pauses_the_countdown_and_leaving_resumes_it`（ROADMAP 110） | 仍然通過 |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• 不檢查焦點<br>• 輔助技術動作之後不檢查<br>• 一般事件之後不檢查<br>• 按鈕 key 改回寫死 |
| 真實視窗（PowerShell .NET UIAutomation） | 先關掉通知再按 Show，開始新的倒數，然後依序：<br>• 對 Undo 呼叫 `SetFocus`：狀態變成「Countdown paused」<br>• 9 秒後（超過倒數時間）：Undo 仍在<br>• 焦點移到側邊欄：「paused」消失<br>• 再過 8 秒：通知自動消失，「Expired: 1」<br>• 沒有 panic |
| `cargo test --workspace` | 2,554 passed，golden 截圖也通過；acme-ui `--features full` 1,034；`overlay` 374 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- **一般的鍵盤 Tab 焦點**：Gallery 沒有在按鈕之間移動的 Tab 焦點，所以這裡的「焦點」是輔助技術設定的焦點。之後如果加了 Tab 焦點，也要納入判斷。
- **重複的「Close」名稱**：Overlay 頁有 5 個按鈕都叫「Close」，通知的關閉鈕在無障礙樹上無法和其他 Close 區分。要讓名稱帶上通知標題，需要決定命名方式。
- **滑鼠暫停**：用實體滑鼠驗證 ROADMAP 110 的暫停，仍然要人工做。
