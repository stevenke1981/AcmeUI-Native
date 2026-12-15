# ROADMAP 145 — drawer 遮罩改用 scrim token

2026-12-15。基底 `master` @ `fb9796e`，分支 `sdk/roadmap-145-drawer-scrims`。執行模式：Claude Opus 5.5 單一寫入者。來源：todos 的「`mobile_drawer` 仍用不透明的 `surface_overlay` 遮罩」，以及 owner 決定的 scrim token。

## 變更

- **遮罩顏色**：`drawer` 和 `mobile_drawer` 展開時的遮罩改用半透明的 `scrim` token，和 `backdrop` 一致。原本用不透明的 `surface_overlay`，會把後面的頁面完全蓋住。
- **收合指示**：兩個元件收合時改畫 Menu 向量圖示，原本是「☰」文字。Gallery 的字型沒有這個字，所以原本會畫成缺字方框。
- **`mobile_drawer` 收合時的高度**：stack 的子元件是絕對定位，收合後的 stack 原本高度為 0，把手會溢出、壓到下一列。現在 stack 保留把手的高度（16 px 圖示加 4 px 內距）。master 上也有這個重疊，這次一併修正。
- **相容性**：公開 API 沒有改變。

## 驗證

| Gate | 狀態 |
|---|---|
| 遮罩 | 兩個元件分別在 windows11 淺色、深色和 high-contrast 深色下畫遮罩。每次都只有一個 quad，顏色就是該主題的 `scrim`，透明度介於 0 和 1 之間，淺色和深色的值也不同 |
| 收合指示 | 卡片裡只有一個子元件，而且是 Menu 圖示 |
| 版面 | 收合的 `mobile_drawer` 放在 column 裡，把手沒有超出 stack，下一列也從把手下方開始 |
| Gallery | Mobile 頁的抽屜預設是收合的，所以 golden 截圖沒有變。我暫時改成預設展開並捲到抽屜位置，看過淺色和深色的畫面：遮罩半透明，面板浮在上面。也看過收合時的 Menu 把手，修正前後各一張，對照確認重疊已經解決。看完後已還原 `main.rs` 和 golden 測試檔 |
| Mutation | 以下 5 種改動都會讓測試失敗：<br>• 兩個元件改回 `surface_overlay`（各 1 種）<br>• drawer 改回「☰」<br>• mobile_drawer 改畫 Close 圖示<br>• 拿掉把手的高度 |
| 測試數量 | • workspace 2,648 個<br>• acmeui-ui full 1,099 個<br>• Gallery 294 個<br>• SDK consumer 31 個 |
| 只開 overlay 或 mobile feature 的檢查 | 沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 限制與後續

- **收合把手**：只用來顯示狀態，沒有 accessible name，也不能點擊。開關由呼叫端的按鈕控制，和原本相同。
- **人工確認**：還需要在真實視窗看過淺色、深色和高對比主題下的遮罩。
