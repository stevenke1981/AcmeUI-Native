# ROADMAP 170 — Gallery 工具列的缺字

2026-12-15。基底 `master` @ `3aec6ec`，#194 合併後 rebase 到 `d46ae41`。分支 `sdk/roadmap-170-toolbar-glyphs`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 164 的缺字掃描（`frame.rs`），以及 ROADMAP 169 截圖時看到的問題。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 主題按鈕 | 「☀ Light」/「🌙 Dark」 | 「Light」/「Dark」 |
| 主題包按鈕 | 「🎨 {pack} ✓AA」/「🎨 {pack} ⚠AA」 | 「{pack} · AA」/「{pack} · AA fail」 |
| 資訊按鈕 | 「ℹ Info」 | 「Info」 |
| 標籤來源 | 排版（`main.rs`）和繪製（`frame.rs`）各寫一次 | 兩邊共用同一個 `toolbar_labels()` |

☀、🌙、🎨、✓、⚠ 這幾個字元在 Gallery 字型裡沒有，畫成缺字方框；ℹ 也已經是同類的純文字替代，一併拿掉。

5 張 golden 截圖重新產生。跟舊截圖比，差異只出現在工具列的文字列（y 15–29、x 247–518）。

## 驗證

| Gate | 狀態 |
|---|---|
| 測試 | • 新增測試：淺色和深色模式下，工具列標籤只用 ASCII 和「·」<br>• ROADMAP 062 的 AA 標記測試改成檢查「 · AA」<br>• Info 對齊測試改用新的標籤文字 |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• 主題按鈕放回字元<br>• AA 標記放回 ✓<br>• Info 放回 ℹ<br>• 繪製端不用共用的標籤 |
| 畫面 | 看過淺色和深色的工具列，並比對 5 張 golden 截圖的差異範圍 |
| 測試數量（rebase 後） | • workspace 2,693 個<br>• acmeui-ui full 1,140 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
