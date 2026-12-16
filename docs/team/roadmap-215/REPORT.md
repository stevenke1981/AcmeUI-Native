# ROADMAP 215 — tag、accordion、drawer 的互動訊息

2026-12-16。基底 `master` @ `cbd797d`，分支 `sdk/roadmap-215-interaction-messages`。執行模式：Claude Opus 5.5 單一寫入者。來源：擁有者 2026-12-16 的決定（併入 0.3.0）。

## 變更

這三個元件原本都畫得出可點的控制項，但點了什麼都不會發生。現在各加一個可選的 builder 方法；沒設定的話行為和以前一樣。

| 元件 | 新方法 | 行為 |
|---|---|---|
| `tag` | `on_remove(msg)` | tag 會變成可移除，關閉按鈕送出 `msg`。只呼叫 `removable()` 的話，關閉按鈕仍然不送訊息 |
| `accordion` | `on_toggle(fn(usize) -> M)` | 每個標題送出 `toggle(index)`，由 host 切換該區段的 `open` |
| `drawer` | `on_open(msg)` | 關閉狀態的提示變成 32px 的方形 Secondary 按鈕，畫 Menu 圖示，送出 `msg`；無障礙名稱是「Open {title}」，沒有標題時是「Open drawer」。抽屜打開時會忽略這個設定 |

**相容性（MIGRATION M51）**：`AccordionBuilder` 和 `DrawerBuilder` 的欄位都是公開的，所以新增的 `on_toggle`、`on_open` 欄位會讓外部的 struct literal 編譯失敗。`TagBuilder` 有私有欄位，外部本來就不能用 struct literal 建立，不受影響。repo 內的 examples 和 SDK consumer 都沒有用到這些 struct literal。

## Gallery

- **Foundations 新區塊「Accordion and Tag — typed messages」**：兩個區段的 accordion，加上三個可移除的 tag、一個「Restore tags」按鈕和剩餘數量。開合狀態和移除狀態都由 Gallery 保存。
- **Overlay 頁的 drawer**：加上 `.on_open(GalleryMessage::DrawerToggle)`，點關閉狀態的提示就會打開抽屜。
- **新 message**：`AccordionToggle(usize)`、`TagRemove(usize)`、`TagsRestore`。超出範圍的索引，或是已經移除的 tag 再送一次訊息，都會被忽略。
- 新區塊在 Foundations 頁下方，三張 golden 截圖都沒變。我看過淺色和深色的畫面。

## 驗證

| Gate | 狀態 |
|---|---|
| SDK 單元測試 | • `on_remove_makes_the_close_control_send_its_message`<br>• `on_toggle_titles_send_their_section_index`<br>• `on_open_makes_the_closed_indicator_a_button` |
| Gallery 測試（真實指標點擊） | • `accordion_titles_toggle_their_own_section`<br>• `tag_close_controls_remove_their_tag_and_restore_brings_them_back`<br>• `the_closed_drawer_indicator_opens_the_drawer` |
| Mutation | 12 個全部被抓到：<br>• SDK 8 個：關閉按鈕不送訊息、`on_remove` 不設定可移除、標題送錯索引、標題不送訊息、不理會 `on_open`、無障礙名稱、按鈕樣式、高度<br>• Gallery 4 個：drawer 沒接 `on_open`、開合改成只能打開、可以重複移除、沒有東西可還原時仍回報有變更 |
| 測試數量 | • workspace 2,757 個<br>• acmeui-ui full 1,192 個<br>• Gallery 307 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
