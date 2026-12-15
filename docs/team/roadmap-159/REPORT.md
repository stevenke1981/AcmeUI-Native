# ROADMAP 159 — property_grid 的列

- **日期**：2026-12-15。
- **基底**：`master` @ `96eb52d`。開工時 #183 還在跑 CI；#183 合併後，分支快轉到 `baecc72`。
- **分支**：`sdk/roadmap-159-property-grid`。
- **執行模式**：Claude Opus 5.5 單一寫入者。
- **來源**：ROADMAP 158 截圖時發現，property_grid 的名稱和值黏在一起，例如「Width1280」。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 一列的內容 | 兩個 label 直接相連 | 兩欄相隔 12 px：<br>• 名稱：MutedForeground，佔 40% 寬，會換行<br>• 值：佔剩下的寬度 |
| `alternating_rows`（預設 `true`） | 只存起來，從來沒套用 | 每隔一列是 Muted card。只有 card 會畫背景，row 和 column 的背景不會畫 |
| `alternating_rows(false)` | — | 每列都是加了 padding 的 column |

公開 API 沒有改變。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • 兩欄間距 12<br>• 名稱用 MutedForeground、寬度 40%<br>• 值沒有覆寫文字顏色，而且會撐滿剩下的寬度<br>• 三列的種類依序是一般、Muted card、一般；關掉條紋時全部是 column<br>• 名稱和值的文字都正確 |
| Mutation | 以下 6 種改動都會讓測試失敗：<br>• 間距改成 0<br>• 名稱沒有顏色<br>• 條紋改在偶數列<br>• 忽略 `alternating_rows` 設定<br>• 名稱沒有固定寬度<br>• 值不撐滿剩下的寬度 |
| 畫面 | 看過 Layout 頁的 property_grid 淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量 | • workspace 2,678 個<br>• acmeui-ui full 1,126 個<br>• Gallery 297 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、desktop 單一 feature 檢查 | PASS |

## 附註

`editable` 和 `on_change` 這一輪沒有動到。
