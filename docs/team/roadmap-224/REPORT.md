# ROADMAP 224 — app_bar 置中，標題撐滿，動作靠右

2026-12-16。基底 `master` @ `6b47022`，分支 `sdk/roadmap-224-app-bar`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Layout 頁時發現。

## 問題

`app_bar` 是 64px 高的 row，但：
- 沒有垂直置中，標題貼在上方，下面空了一截；
- 標題是一般內文字級，看不出是標題；
- 動作直接接在標題後面，沒有放到列尾。

## 變更

- row 改成 `items_center`；
- 標題改成 18px（`TITLE_SIZE`），並加上 `flex_1` 佔滿剩下的空間，所以動作會落在右邊。

樹狀結構和子節點數量都不變，所以不需要 MIGRATION。Row 不會畫背景，所以 app_bar 仍然沒有底色；要加底色就得把 Row 改成 Card，屬於樹狀結構變更，這批沒有做。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `the_title_fills_the_bar_and_the_actions_sit_at_the_end`：在 600px 寬的 app_bar 裡，四個項目的中心都在中線上，而且沒有被拉高；標題 18px 且寬度超過 300px；最後一個動作貼齊右邊的 padding |
| Mutation | 3 個都被抓到：拿掉置中、拿掉 `flex_1`、字級<br>拿掉置中和字級的 mutation 一開始存活：row 預設會把 label 拉高到內高，中心點剛好在中間；字級測試直接比對常數。補上「沒有被拉高」的檢查、改成寫死 18 後才抓到 |
| Gallery | 淺色和深色畫面都看過：標題置中、字級較大，「3 new」在右邊 |
| 測試數量 | • workspace 2,766 個<br>• acmeui-ui full 1,201 個<br>• Gallery 307 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
