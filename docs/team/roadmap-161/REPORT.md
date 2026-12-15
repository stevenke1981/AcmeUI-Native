# ROADMAP 161 — select 的展開狀態和選取標示

- **日期**：2026-12-15。
- **基底**：`master` @ `20b037c`，#185 合併後快轉到 `6f7eada`。
- **分支**：`sdk/roadmap-161-select`。
- **執行模式**：Claude Opus 5.5 單一寫入者。
- **來源**：ROADMAP 160 的欄位掃描。

## 掃描結果的確認

| 欄位 | 結果 |
|---|---|
| `selected_index` | 誤判：讀取跨了兩行，regex 沒抓到 |
| `open`、`disabled` | 真的沒有作用 |
| `on_select` | 是同一個訊息給所有選項，分不出使用者選了哪一個。要修就得新增公開 API，所以留給 API 決定 |

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 選項清單 | 不管 `open` 是什麼都一直顯示 | 只有 `open` 而且沒有 disabled 時才顯示 |
| 觸發欄位 | 沒有外框，只有文字和箭頭 | Outlined card，key 是 `{id}_trigger`。無障礙資訊：名稱就是它顯示的文字，expanded 表示清單有沒有顯示。箭頭在右側，關閉時 ChevronDown，展開時 ChevronUp |
| 文字顏色 | 都一樣 | placeholder 和 disabled 時用 MutedForeground |
| 選項 | 沒有標示選了哪一個 | 每列回報名稱和 selected 狀態；選中的那列有勾，其他列保留同寬的空位 |
| Gallery 範例 | 沒有設定 | 改成展開、選了 Taipei，用來當畫面證據 |

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 測了關閉、展開、disabled 三種情況：<br>• 清單有沒有顯示<br>• 觸發欄位的名稱、expanded 和箭頭方向<br>• 文字是不是變淡<br>• 每個選項的 selected 和勾<br>• 沒選任何選項時，placeholder 顯示為淡色 |
| Mutation | 以下 8 種改動都會讓測試失敗：<br>• 忽略 `open`<br>• 忽略 disabled<br>• 箭頭方向對調<br>• 沒有選中狀態<br>• expanded 固定為 false<br>• disabled 不變淡<br>• placeholder 不變淡<br>• 觸發欄位改用 Plain |
| 畫面 | 看過 Inputs 頁 select 的淺色和深色畫面，包括右側的 ChevronUp（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量 | • workspace 2,680 個<br>• acmeui-ui full 1,128 個<br>• Gallery 297 個<br>• SDK consumer 31 個 |
| 其他檢查 | 以下都 PASS：<br>• Clippy `-D warnings`<br>• `cargo fmt --check`<br>• rustdoc `-D warnings`<br>• inputs 單一 feature 檢查 |
