# ROADMAP 186 — 方形 FAB 帶 8 px 圓角

2026-12-15。基底 `master` @ `6a8eb09`，#210 合併後 rebase 到 `fd55627`。分支 `sdk/roadmap-186-fab-square`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 185 截圖時看到的 Mobile 頁 FAB。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| `FloatButtonShape::Square` | 圓角 0，看起來像一塊沒對齊的色塊 | 圓角 8，和 Ant Design 的方形 FloatButton 一樣；圓形不變 |

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 既有的形狀測試和 Gallery 的 `fab_tests` 都改成預期 8 |
| Mutation | 以下 2 種改動都會讓測試失敗：<br>• 方形的圓角改回 0<br>• 外層 card 的圓角固定 0 |
| 畫面 | 看過 Mobile 頁 FAB 的淺色和深色畫面。重新產生了 golden 截圖 `mobile_start_light.png`：差異只在 x 223–281、y 681–689，是畫面底部方形 FAB 的兩個上角；其他 golden 沒有變 |
| 測試數量（rebase 後） | • workspace 2,721 個<br>• acmeui-ui full 1,168 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、mobile 單一 feature 檢查 | PASS |
