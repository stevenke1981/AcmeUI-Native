# ROADMAP 140 — 狀態圖示改成有名稱的向量圖示

2026-12-15。基底 `master` @ `ebc959b`，分支 `sdk/roadmap-140-status-icons`。執行模式：Claude Opus 5.5 單一寫入者。來源：todos 的「result 和狀態圖示」。

## 變更

- **四個元件**：`result`、`notification`、`toast`、`mobile_banner` 原本用「✓ / ✔ / ✕ / ✗ / ⚠ / ℹ / i / !」文字表示狀態，現在改畫 Lucide 狀態圖示：
  - success：circle-check
  - warning：三角形
  - error：circle-x
  - info：circle-i
  - primary toast：check
- **圖示有名稱**：每個圖示都是有無障礙名稱的 canvas，不是裝飾性。狀態（成功、錯誤……）不在旁邊的文字裡，所以要讓輔助技術讀得到。
  - 名稱是「Success」「Error」「Warning」「Info」。
  - neutral toast 叫「Notice」，primary toast 叫「Done」。
  - 共用的 helper 是 `status_icon`，放在 `foundations/icon.rs`，屬於 `pub(crate)`。圖示在窄的 row 裡不會被壓縮。
- **顏色**：
  - `result`、`notification`、`toast` 用狀態色。
  - `mobile_banner` 用文字色，因為實測有幾個主題的狀態色在淡色背景上不到 3:1，例如 ubuntu 的 warning 是 2.94、one-dark 的 success 是 2.70、dracula Light 的 danger 是 2.76。
- **公開 API**：`NotificationType::icon_char` 和 `MobileBannerTone::icon_char` 保留不變，只是元件不再用它們繪製。
- **測試 helper**：`draws_icon` 只比對畫出來的形狀。`is_icon` 還會另外要求圖示是裝飾性。圓形圖示的第一個 Quad 是透明填色加 border，所以墨色改從 border 取。

## 驗證

| Gate | 狀態 |
|---|---|
| 元件 | result 的四種狀態、notification 的四種類型、toast 的六種 tone、banner 的四種 tone，都畫出對應的圖示和名稱 |
| 對比度 | `status_icon_inks_keep_three_to_one_on_cards_in_every_theme`：12 個主題 × 亮暗模式。success、warning、danger、info、primary、foreground 在 surface 和 background 上都至少 3:1，banner 文字色在四種淡色背景上也至少 3:1 |
| Gallery | • banner 和 snackbar 的測試：文字筆數從 4 改成 3，因為圖示不再是文字；訊息的顏色仍是前景色<br>• 另外暫時把畫面捲到 Result 和 Mobile banner（深色），看過實際畫出來的圖示正確，之後已還原 golden 測試檔<br>• golden 截圖沒有變化，這四個元件不在 golden 的畫面範圍內 |
| Mutation | 以下 6 種改動都會讓測試失敗：<br>• 圖示改成裝飾性<br>• result、toast、banner 換錯圖示（3 種）<br>• notification 名稱錯誤<br>• `draws_icon` 不處理圓圈 |
| 測試數量 | • workspace 2,636 個<br>• acmeui-ui full 1,087 個<br>• Gallery 294 個<br>• SDK consumer 31 個 |
| 各 feature 單獨檢查 | foundations、overlay、mobile、inputs、layout、desktop 都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 限制與後續

- **顏色沒有被測試鎖住**：測試只檢查圖示形狀和名稱。把顏色改成別的 token 的 mutation 不會被抓到，只有對比度測試保證可用的 token 都夠清楚。
- **還是文字的部分**：
  - `text_field` 和 `form_field` 的「⚠ 」錯誤前綴。
  - 關閉按鈕的「✕」：名稱已經是「Close」或「Dismiss」。
- **螢幕閱讀器**：讀出圖示名稱的實際效果需要人工確認。
