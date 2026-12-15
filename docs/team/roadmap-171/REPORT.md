# ROADMAP 171 — 四個輸入元件的 `size`

2026-12-15。基底 `master` @ `d46ae41`，#195 合併後 rebase 到 `5ca2100`。分支 `sdk/roadmap-171-sizes`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 160 的欄位掃描，這四個元件的 `size` 存了但從來沒有用到。

## 變更

| 元件 | 之前 | 現在（預設 Md 不變） |
|---|---|---|
| switch | 固定 36×20 | Xs 24×14、Sm 28×16、Md 36×20、Lg 44×24、Xl 52×28 |
| number_input | 步進按鈕固定 Medium | 步進按鈕依 `size` 調整，跟 icon_button 用同一套對照（Xs→XS、Sm→Small、Md→Medium、Lg/Xl→Large） |
| password_input | 切換按鈕固定 Medium | 切換按鈕依 `size` 調整，對照同上 |
| form_message | 文字 12 px、圖示 14 px | Xs 11/12、Sm 和 Md 12/14、Lg 14/16、Xl 16/18 |

icon_button 的 `control_size_to_button_size` 改成 `pub(crate)`，讓上面的元件共用，公開 API 沒有改變。

## 沒有處理、需要決定的項目

- **checkbox_cards 的 `columns`**：預設值是 2，但從來沒有作用，所以目前一律排成一欄。一旦生效，所有沒有指定欄數的用法都會從一欄變成兩欄，「legacy tree」測試固定的樹狀結構也會改變。這是版面行為的改變，留給 owner 決定。
- **text_field 的 `variant`**：Filled 和 Standard 需要 text_input 的繪製端支援不同外觀，不是元件這層能單獨完成的。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 四個元件各自檢查尺寸對照：switch 的 5 種軌道大小、number_input 兩個按鈕的大小、password_input 切換按鈕的大小、form_message 的文字和圖示大小 |
| Mutation | 以下 6 種改動都會讓測試失敗：<br>• switch 的 Lg 尺寸用錯<br>• switch 的 Xs 高度用錯<br>• 加號按鈕不跟著 `size`<br>• 切換按鈕不跟著 `size`<br>• 圖示固定 14 px<br>• Xl 文字大小用錯 |
| 畫面 | Gallery 裡這四個元件都用預設的 Md，畫面不變；Gallery 297 個測試（含 golden 截圖比對）都通過 |
| 測試數量（rebase 後） | • workspace 2,697 個<br>• acmeui-ui full 1,144 個<br>• Gallery 298 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、inputs 單一 feature 檢查 | PASS |
