# ROADMAP 141 — 表單錯誤和訊息圖示

2026-12-15。基底 `master` @ `4f8e329`，分支 `sdk/roadmap-141-error-icons`。執行模式：Claude Opus 5.5 單一寫入者。來源：140 的後續項目，`text_field` 和 `form_field` 的「⚠ 」前綴。

## 變更

- **`text_field` 錯誤**：
  - 改成「裝飾性的 Warning 圖示＋純文字訊息」，圖示用 danger 色。
  - 錯誤訊息原本就是輸入框的 validation 說明，所以圖示和顯示的文字都是裝飾性，不會重複朗讀。
- **`form_field` 錯誤**：
  - 改成「名為 "Error" 的 Warning 圖示＋可朗讀的純文字訊息」。
  - 節點從 label 變成 row。
- **`form_message().with_icon(true)`**：改畫 tone 對應的有名稱向量圖示，取代「ℹ / ✓ / ⚠ / ✕」label。
  - 名稱依 tone 分別是 Notice、Info、Success、Warning、Error。
  - 顏色用 140 的對比度測試涵蓋的 token。
- **其他**：`token_icon` 的 `cfg` 放寬成 `any(mobile, inputs)`。沒有改動公開 API。

## 驗證

| Gate | 狀態 |
|---|---|
| text_field | 錯誤是 row，裡面是裝飾性 Warning 圖示和裝飾性純文字；輸入框仍是 invalid，validation 文字不變 |
| form_field | 錯誤是 row，裡面是名為「Error」的 Warning 圖示和可朗讀的「Required」 |
| form_message | 6 種 tone 都畫出對應的圖示和名稱 |
| Mutation | 以下 5 種改動都會讓測試失敗：<br>• form_field 名稱錯誤<br>• text_field 文字帶符號<br>• form_message danger 圖示錯誤<br>• text_field 圖示錯誤<br>• form_field 文字變成裝飾性 |
| 測試數量 | • workspace 2,637 個，golden 截圖沒有變化<br>• acmeui-ui full 1,088 個<br>• Gallery 294 個<br>• SDK consumer 31 個 |
| 各 feature 單獨檢查 | foundations、inputs、layout、mobile、overlay 都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 限制與後續

- **關閉按鈕**：「✕」還是文字，不過按鈕名稱已經是「Close」或「Dismiss」。
- **人工確認**：螢幕閱讀器讀到的錯誤圖示名稱需要人工確認。
