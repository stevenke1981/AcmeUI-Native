# ROADMAP 089 — DatePicker full-date payload (checklist C4)

2026-12-14。基底 `master` @ `95fc1ba`，分支 `sdk/roadmap-089-date-picker-payload`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

checklist C4 寫的是「per-cell `on_change` 未接線」：點任何一天都送出同一個訊息，無法得知點的是哪一天。

這次查證時發現，`on_select_day(fn(u32) -> M)` 已經讓每個日期 cell 變成各自帶 key 的 Button。但它只帶日期數字，沒有年和月，所以：

- 應用程式必須自己記住目前顯示的是哪個月，才能組回完整日期。
- Gallery 只存了日期數字。切到其他月份時，同一個數字會在每個月都被標成已選取。例如選了 11 月 3 日，切到 12 月也會標 3 日。

驗收條件：每個 cell 帶自己的 payload（例如 `{ year, month, day }`）、鍵盤選取和滑鼠行為一致，並且有 real-layout 點擊測試。

## 變更

- `crates/acme-ui/src/inputs/date_picker.rs`：
  - 新增 `CalendarDate { year, month, day }`，可複製、比較、排序，`Display` 輸出 `YYYY-MM-DD`。關閉狀態的顯示文字也改用它產生。
  - 新增 `DatePickerBuilder::on_select_date(fn(CalendarDate) -> M)`。每個日期 cell 是 key 為 `{key}-d{day}` 的 Button，點擊和鍵盤啟動都送出同一個訊息，內容是目前顯示月份的那一天。
  - 同時設定兩者時 `on_select_date` 優先。`on_select_day` 保留，不破壞既有呼叫端。
- `apps/acme-gallery`：
  - 狀態從 `date_selected_day: Option<u32>` 改成 `date_selected: Option<CalendarDate>`，訊息改為 `DatePickerSelectDate(CalendarDate)`。
  - 只有顯示的月份等於選取的月份時才標出選取日。狀態文字顯示「Selected: 2026-11-03 (showing 2026-12)」。

相容性：`DatePickerBuilder` 的欄位都是 public，新增欄位 `on_select_date` 會讓用 struct literal 建立 builder 的程式碼無法編譯。repo 內沒有這種用法，CHANGELOG 已註明。

## 驗證

| Gate | 狀態 |
|---|---|
| `clicking_each_day_cell_in_real_layout_sends_its_date` | 2026 年 11 月：以 `compute_with_text` 做真實 layout、建立 hit layer，點每個 cell 的中心。30 個日期 cell 依序送出 2026-11-01 到 2026-11-30，而且和該 Button 的 `activate()`（鍵盤路徑）相同；filler cell 不送訊息 |
| `on_select_date_carries_the_full_date_and_wins_over_on_select_day` | 2024 年 2 月（閏年）29 個 cell 的 key 和啟動訊息都正確，`on_select_date` 優先；`Display` 為 `2024-02-09` |
| Gallery `date_picker_keeps_the_picked_date_across_months` | 透過 Gallery 的 hit region 點選 3 日 → 下個月沒有選取日 → 回上個月又標出 3 日 |
| Mutation：payload 月份寫死成 1 | 2 個 DatePicker 測試失敗；已還原 |
| Mutation：Gallery 不過濾月份 | Gallery 測試失敗；已還原 |
| `cargo test --locked --workspace` | 2,423 passed, 0 failed（rebase 前）；rebase 到 `95fc1ba` 後 `acme-ui-gallery` 219 passed |
| workspace 與 `acme-ui` all-features Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |
