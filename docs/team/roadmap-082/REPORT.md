# ROADMAP 082 — Split the acme-gallery content painter

2026-12-14。基底 `master` @ `9839075`，分支 `sdk/roadmap-082-content-painter`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 076 拆了 `apps/acme-gallery` 的 `frame()`，但頁面內容的繪製函式 `render_content_painter` 仍是 `main.rs` 裡一個 338 行、13 個參數的遞迴函式，所有 widget 種類都寫在同一個 `match` 裡。

## 變更

- 新增 `apps/acme-gallery/src/content_painter.rs`，`main.rs` 只剩 `mod content_painter;` 與 `use content_painter::render_content_painter;`。
- `render_content_painter` 的簽章不變，`frame.rs` 與 `button_alignment_tests.rs` 兩個呼叫端都不用改。它把 10 個每次走訪共用的參數放進私有的 `ContentPaint`，再交給 18 行的 `paint_content` 分派。
- 每種 widget 各有一個函式：`paint_row_background`（collapsible row 的 hit 索引與 Row／Stack 填色）、`paint_label`、`paint_button`、`paint_separator`、`paint_card_surface`、`paint_canvas`、`paint_text_input`，以及 `paint_children`。Tooltip 與 Popover 直接遞迴到子節點。
- 各函式本體是從原 `match` 分支逐段搬移，只把參數換成 `ContentPaint` 欄位；遞迴改走 `paint_content`，不再每層重新傳 13 個參數。

## 驗證

暫時加入一個 dump 測試（未提交），在原始程式與重構後各跑一次，比較每個狀態輸出的 SHA-256：

- 狀態：每個分類（Mobile 的 12 個子頁各算一頁）× default 與前三個主題包 × 淺色／深色；每頁有一般、10 個 hit 索引各自的 hover 與 press、scroll 400、scale 1.5，共 3,496 個狀態。
- 每個狀態輸出 Scene 的 `Debug` 文字、hit region 的 rect 與 scrolled 旗標、hover、press、scroll。

第一版 dump 的 hover／press 索引都小於 11，只落在側欄與工具列上。用「按鈕忽略 press」的改壞版本檢查時沒有任何差異，才發現頁面內容的 hit 索引是從 11 開始。改用 11 以上的索引後，在原始程式上重錄基準，再比對一次。

| Gate | 狀態 |
|---|---|
| 原始程式 dump 連跑兩次（第一版） | 完全相同，輸出可重現 |
| 重構前後（3,496 個狀態） | 0 個不同 |
| Mutation：`paint_button` 忽略 pressed | 1,232 個不同（press 1,024、scroll 104、scale 1.5 104），已還原 |
| `cargo test --locked -p acme-ui-gallery` | 218/0/0 |
| `cargo clippy --locked --workspace --all-targets -D warnings` | PASS |
| `cargo fmt --all -- --check` | PASS |
