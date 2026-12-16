# ROADMAP 212 — result、empty_state、key_value 有文字層次

2026-12-16。基底 `master` @ `115d81e`，分支 `sdk/roadmap-212-status-displays`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 211 合併後看到的 Foundations 頁 catalog。

## 變更

| 元件 | 之前 | 現在 |
|---|---|---|
| `result` | 模組說明寫「centered Column with a large status icon」，實際上：<br>• 圖示放在 Interactive card 裡，被拉成整列寬，有類似焦點的藍框<br>• 整體靠左<br>• 標題和副標題都是一般內文 | • 圖示放在 56px 的圓形徽章裡：Plain card，底色是狀態對應的 soft token（SuccessSoft／DangerSoft／InfoSoft／WarningSoft），圓角 28<br>• column 置中<br>• 標題 18px<br>• 副標題 MutedForeground |
| `empty_state` | 模組說明寫「centered Column」，實際上靠左；說明和標題同樣顏色 | column 置中；說明 MutedForeground |
| `key_value` | key 和值同樣顏色 | key MutedForeground |

樹狀結構不變（只改了 card 的 variant、底色、圓角，column 的對齊，以及 label 的顏色和字級），不需要 MIGRATION。

`descriptions` 的 key 原本也列為待處理，但它已經放在 Muted 底色的方塊裡和值區分；文字再改淡色會降低對比，所以不改。

`timeline` 的標記問題比較大（標記顏色和種類無關，Success、Danger 都畫成藍框），會改到樹狀結構，留到 ROADMAP 213。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 4 個測試：<br>• `result` 四種狀態的徽章 variant、soft 底色、圓角，標題字級，副標題顏色，column 置中<br>• `result` 的徽章是 56 × 56，水平置中<br>• `empty_state` 置中，標題一般、說明 muted<br>• `key_value` 的 key muted、值一般 |
| Mutation | 以下 10 種改動都會讓測試失敗：<br>• 徽章改回 Interactive<br>• 徽章底色改成 Surface<br>• 徽章圓角 4<br>• result 不置中<br>• 標題改回 14px<br>• 副標題改回 Foreground<br>• Info 用 SuccessSoft<br>• empty_state 不置中<br>• empty_state 說明改回 Foreground<br>• key 改回 Foreground |
| 畫面 | 看過 Foundations 頁 catalog 的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量 | • workspace 2,750 個<br>• acmeui-ui full 1,188 個<br>• Gallery 304 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、foundations 單一 feature 檢查 | PASS |
