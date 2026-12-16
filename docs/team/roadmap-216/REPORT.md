# ROADMAP 216 — accordion 標題靠左

2026-12-16。基底 `master` @ `7d44f00`，分支 `sdk/roadmap-216-accordion-title-align`。執行模式：Claude Opus 5.5 單一寫入者。來源：檢查 ROADMAP 215 的 Gallery 畫面時發現。

## 變更

accordion 的標題按鈕是整列寬，原本箭頭和標題文字都置中在中間，看起來不像可展開的區段標題。現在用 `TextAlign::Left` 讓箭頭和標題從左邊開始，和 collapsible 的標題列一樣。ROADMAP 210 也是用同樣方式把選項卡片的標題改成靠左。

只改按鈕的 `style.text_align`，樹狀結構、key 和訊息都不變，所以不需要寫 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | `on_toggle_titles_send_their_section_index` 新增檢查：每個標題的 `text_align` 是 `Left` |
| Mutation | 把 `Left` 改回 `Center` 會讓測試失敗 |
| Gallery | 淺色和深色畫面都看過，Foundations 的 accordion 標題靠左；三張 golden 截圖都沒變 |
| 測試數量 | • workspace 2,757 個<br>• acmeui-ui full 1,192 個<br>• Gallery 307 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
