# ROADMAP 169 — icon_button 的選中狀態和 multi_select 的標籤

2026-12-15。基底 `master` @ `d597aea`，#193 合併後 rebase 到 `3aec6ec`。分支 `sdk/roadmap-169-icon-multi`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描（`icon_button.selected`、`multi_select.disabled`）。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| icon_button 的 `selected` | 沒有作用 | 選中時改用 Primary 外觀，並回報為已按下；沒選中時維持原本的樣式，不回報切換狀態 |
| multi_select 的已選項目 | 每個項目是一個不會畫背景的 row | 跟 tag_input 一樣，每個項目是一個 Muted chip（padding 4），裡面放文字和 12 px 的 Close 圖示 |
| multi_select 的 placeholder | 一般顏色 | MutedForeground |
| multi_select 的 `disabled` | 沒有作用 | 已選項目的文字變淡，下拉清單不開 |

`selected` 是 bool，分不出「普通按鈕」和「沒按下的切換按鈕」。如果沒選中也回報「未按下」，所有 icon button 都會被當成切換按鈕，所以只在選中時回報。要完整表達三種狀態，需要新增公開 API。樹狀結構的變動記在 MIGRATION M35。

## 截圖時看到的問題

Gallery 工具列的 ☀、🌙、🎨 字元在 golden 字型裡沒有，畫成缺字方框。這就是缺字掃描在 `frame.rs` 抓到的那幾處，已記到 todos。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • icon_button：選中和沒選中時的外觀、切換狀態和名稱<br>• multi_select：啟用和停用時的 chip 數量、文字顏色和下拉清單；placeholder 的顏色；既有的標籤測試改成檢查 Muted card |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• 選中時不回報按下<br>• 選中時不改外觀<br>• 沒選中也回報未按下<br>• 停用時仍開下拉清單<br>• 停用時文字不變淡<br>• placeholder 不變淡<br>• chip 改用 Outlined |
| 畫面 | 看過 Inputs 頁 multi_select 的淺色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,692 個<br>• acmeui-ui full 1,140 個<br>• Gallery 297 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、inputs 單一 feature 檢查 | PASS |
