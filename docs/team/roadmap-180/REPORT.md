# ROADMAP 180 — status_tray 的 `size` 有作用

2026-12-15。基底 `master` @ `3fb59de`，#204 合併後 rebase 到 `8cbc43f`。分支 `sdk/roadmap-180-tray-size`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描（`StatusTrayBuilder.size`）。

## 變更

`size` 原本沒有作用：每個指示燈都是 caption 字級（12）、padding 3。現在依 size 決定：

| Size | 字級 | Padding |
|---|---|---|
| Xs | caption − 2（10） | 2 |
| Sm | caption − 1（11） | 2 |
| Md | caption（12） | 3 |
| Lg | caption + 2（14） | 4 |
| Xl | caption + 4（16） | 5 |

向量圖示跟著字級一起變。預設的 Md 和之前一樣，所以 Gallery 畫面不變。樹狀結構沒變，不需要 MIGRATION。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增一個測試，檢查 5 種 size 的字級和 padding |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• size 固定 Md<br>• Lg 的 padding 改成 3<br>• 字級固定 caption<br>• padding 固定 3 |
| 畫面 | Md 的數值沒變，Gallery 298 個測試通過、golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,716 個<br>• acmeui-ui full 1,163 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、desktop 單一 feature 檢查 | PASS |
