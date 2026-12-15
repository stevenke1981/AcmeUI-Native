# ROADMAP 187 — SpeedDial 的切換按鈕改成圓形

2026-12-15。基底 `master` @ `319a0cf`，#211 合併後 rebase 到 `8318da8`。分支 `sdk/roadmap-187-speed-dial`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 186 截圖時看到的 Overlay 頁 SpeedDial。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 切換按鈕（＋／×） | 一般大小的 primary 按鈕；方向是上、下時放在 column 裡，被拉成整列寬的藍色長條 | 56 × 56、圓角 28 的圓形按鈕，和一般 float button 一樣；四個方向都一樣 |

展開後的動作按鈕不變（直向時仍然整列寬）。按鈕的 key 仍是 `speed_dial_fab`：身分是在 SpeedDial 底下計算的，兩個 SpeedDial 不會互相衝突（既有的 `toggle_identity_survives…` 測試證明了這點）。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增一個測試，檢查四個方向的切換按鈕寬、高和圓角 |
| Mutation | 以下 3 種改動都會讓測試失敗：不設寬度、不設高度、不設圓角 |
| 畫面 | 看過 Overlay 頁 SpeedDial 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,722 個<br>• acmeui-ui full 1,169 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、overlay 單一 feature 檢查 | PASS |
