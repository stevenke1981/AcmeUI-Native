# ROADMAP 226 — settings_page 控制項靠右，群組標題變淡

2026-12-16。基底 `master` @ `6a15a14`，分支 `sdk/roadmap-226-settings-rows`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Layout 頁時發現。

## 問題

- **控制項沒靠右：** 每一列的控制項直接接在標籤後面，例如「Share usage data」和「Off」擠在一起。設定頁慣例是標籤在左、控制項在右。
- **沒有垂直置中：** 控制項比標籤高的時候，兩者對不齊。
- **標題像一般列：** 群組標題的樣式和每列的標籤一樣，看不出是標題。

## 變更

- **每一列：** 改成 `items_center`，標籤加上 `flex_1` 佔滿剩下的空間，所以控制項落在右邊。
- **群組標題：** 改成 13px（`GROUP_TITLE_SIZE`）的 MutedForeground。

樹狀結構不變，所以不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `controls_sit_at_the_end_of_their_rows`：在 400px 寬的頁面裡，群組標題是 13px 淡色；按鈕的右緣貼齊 400px；標籤和按鈕的中心在同一條線上，標籤沒有被拉高 |
| Mutation | 4 個全部被抓到：拿掉 `flex_1`、拿掉置中、標題字級、標題顏色 |
| Gallery | 淺色和深色畫面都看過：「Privacy」變淡，「Off」在列尾 |
| 測試數量 | • workspace 2,769 個<br>• acmeui-ui full 1,204 個<br>• Gallery 307 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
