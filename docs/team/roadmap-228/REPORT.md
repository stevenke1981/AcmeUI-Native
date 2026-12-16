# ROADMAP 228 — mobile_banner 圖示和文字對齊動作按鈕

2026-12-16。基底 `master` @ `6f3b24f`，分支 `sdk/roadmap-228-banner-centre`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Mobile 頁時發現。

## 問題

- **banner 沒對齊：** `mobile_banner` 有動作按鈕時，44px 高的按鈕把整列撐高，但圖示和文字仍貼在上方，和垂直置中的「Retry」、關閉按鈕對不齊。
- **Gallery 的把手沒對齊：** 「Custom 48 × 4」範例那一列的把手和文字也沒有垂直對齊。

## 變更

- **`mobile_banner`：** row 改成 `items_center`。兩行的文字（例如 Warning 範例）也會置中，圖示對齊整段文字的中間。
- **Gallery：** 「Custom 48 × 4」那一列加上 `items_center`。這只是示範用的列，沒有加測試。

樹狀結構不變，所以不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `the_icon_and_text_share_the_actions_centre_line`：640px 寬、有兩個動作的 banner，四個子項的中心都在按鈕的中線上，圖示和文字沒有被拉高 |
| Mutation | 拿掉 `items_center`：被抓到 |
| Gallery | 淺色和深色畫面都看過：「Update available」和「Retry」、✕ 對齊；兩行的 Warning banner 正常；把手和「Custom 48 × 4」對齊 |
| 測試數量 | • workspace 2,770 個<br>• acmeui-ui full 1,205 個<br>• Gallery 307 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 已知、未處理

- **Mobile Avatars：** 頭像大小不同時是靠上對齊，小頭像的縮寫也不在中間。留給下一批處理。
- **Gallery 的按鈕旁說明：** 例如「Restore banner」旁邊的「Banner action: none」也沒有垂直置中。這是 Gallery 共通的排版寫法，沒有逐一修改。
