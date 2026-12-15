# ROADMAP 166 — rating 的上限、大小和唯讀

2026-12-15。基底 `master` @ `6e3dad5`，#190 合併後 rebase 到 `938ef84`。分支 `sdk/roadmap-166-rating`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 值超過 `max` | 值原樣保留：無障礙值會變成「9 of 3」，文字標籤變成「9/3」 | 夾到 `max`，星星、無障礙值和文字標籤都用夾過的值 |
| `size` | 沒有作用，星星固定 16 px | Xs 12、Sm 14、Md 16、Lg 20、Xl 24 px |
| `readonly`、`on_change` | 沒有作用 | 有 `on_change` 且不是 readonly 時，點這一列會送出訊息；readonly 時不送 |

`on_change` 仍然只是單一訊息，帶不出點的是第幾顆星，留給帶值訊息的 API 決定。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • 值超過上限時，星星、無障礙值和標籤都被夾住<br>• 5 種尺寸的星星大小<br>• readonly 時不送訊息 |
| Mutation | 以下 6 種改動都會讓測試失敗：<br>• 不夾值<br>• 忽略 readonly<br>• Lg 尺寸用錯<br>• 尺寸固定 16<br>• 標籤用沒夾過的值<br>• 無障礙值用沒夾過的值 |
| 畫面 | Gallery 的 rating 範例是 Md、readonly，畫面不變；Gallery 297 個測試（含 golden 截圖比對）都通過 |
| 測試數量（rebase 後） | • workspace 2,686 個<br>• acmeui-ui full 1,134 個<br>• Gallery 297 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、inputs 單一 feature 檢查 | PASS |
