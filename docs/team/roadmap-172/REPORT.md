# ROADMAP 172 — progress 畫出軌道

2026-12-15。基底 `master` @ `5ca2100`，#196 合併後 rebase 到 `d89c6a3`。分支 `sdk/roadmap-172-progress`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描（`progress.tone`），以及 Foundations 頁的截圖。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 軌道 | 由一張 card 和一個空的 column 組成，兩者都不畫東西，畫面上只看得到「64%」 | 用 canvas 畫，寬度是 `track_width`、高度依 `size`（Md 是 17 px）；軌道用 Border，填色長度依值 |
| `tone` | 沒有作用 | 填色用 tone 的顏色（與 badge 共用 `tone_tokens`），預設 Primary |
| 標籤 | 擠在固定寬度的 row 裡，會溢出 | 接在軌道後面，間距 8 |
| 無障礙標籤 | 沒有 | 「Progress 64%」 |

`animated` 仍然沒有作用：要做動畫，需要逐格重繪的支援。

樹狀結構從「Row 裡放 fill column 和 spacer」改成「Row 裡放軌道 canvas，以及選擇性的 label」，記在 MIGRATION M36。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 從實際畫出來的指令檢查：<br>• 軌道和填色的寬度、顏色<br>• 0% 時只畫軌道<br>• 100% 時填滿<br>• 3 種 tone 的顏色<br>• 自訂軌道寬度<br>• 標籤和無障礙標籤 |
| Mutation | 以下 5 種改動都會讓測試失敗：<br>• 固定用 Primary<br>• 填滿整條軌道<br>• 軌道改用 Muted<br>• 無障礙標籤不帶百分比<br>• 寬度固定 200<br><br>`if width > 0.0` 這個判斷的 mutation 沒被抓到：painter 本來就會丟掉寬度 0 的形狀，所以把這個多餘的判斷拿掉了 |
| 畫面 | 看過 Foundations 頁 progress 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,698 個<br>• acmeui-ui full 1,145 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、foundations 單一 feature 檢查 | PASS |
