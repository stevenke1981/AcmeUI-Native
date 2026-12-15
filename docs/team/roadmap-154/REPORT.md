# ROADMAP 154 — status_tray 和 pull_to_refresh 的圖示

2026-12-15。基底 `master` @ `8bc7a83`，分支 `sdk/roadmap-154-status-tray`。執行模式：Claude Opus 5.5 單一寫入者。來源：153 的 Layout 頁截圖裡，status_tray 的狀態 chip 是方框。

## 原因

status_tray 的「●」「↻」「✕」是 Gallery 範例自己傳進去的文字。`StatusIndicator` 只接受文字當圖示，所以呼叫端沒辦法改用向量圖示。

## 變更

- **`IconName::Refresh`**：新增 Lucide 的 `refresh-cw`，`ALL` 從 33 個變成 34 個。
- **`StatusIndicator::vector_icon(IconName)`**：新增這個方法和同名的公開欄位。
  - 設定後，chip 在標籤前面畫這個圖示，顏色和 chip 文字用同一個 token。
  - 螢幕閱讀器只念標籤，不再念出前面的符號。
- **空白圖示字串**：沒設定 `vector_icon` 而 `icon` 是空字串時，標籤前面不再多一個空白。
- **Gallery 範例**：改用 Success、Refresh、Error 三個圖示。
- **`pull_to_refresh`**：更新中顯示 Refresh 圖示，平常顯示 ArrowDown 圖示，顏色都是 MutedForeground。

公開 struct 多了一個欄位，用 struct literal 建立 `StatusIndicator` 的程式要補上 `vector_icon: None`，已寫進 MIGRATION M30。repo 裡沒有程式這樣建立它。

## 驗證

| Gate | 狀態 |
|---|---|
| status_tray | 圖示是 decorative 的 canvas，畫的是 Success；淺色和深色主題下顏色都等於 chip 的 ink token；標籤是「Online」；空字串圖示的 chip 標籤是「Idle」，前面沒有空白 |
| pull_to_refresh | 更新中的圖示是 Refresh；平常和更新中的顏色都是 MutedForeground |
| Mutation | 以下 5 種改動都會讓測試失敗：<br>• 設了 vector_icon 仍保留文字前綴<br>• 圖示改用 Foreground<br>• Refresh 和 ArrowDown 對調<br>• pull 圖示改用 Foreground<br>• 空字串時保留前導空白<br>其中「圖示改用 Foreground」第一次沒有被抓到：Success 的 ink 在淺色主題下剛好和 Foreground 同色。測試改成淺色和深色都檢查，並確認 ink 在其中一個主題和 Foreground 不同之後，就抓到了 |
| 畫面 | Layout 頁的 status_tray（淺色、深色）、Mobile 頁的 pull_to_refresh，都裁切放大確認過。golden 截圖沒有變 |
| 測試數量 | • workspace 2,669 個<br>• acmeui-ui full 1,120 個<br>• Gallery 294 個<br>• SDK consumer 31 個，已改成檢查 34 個圖示 |
| 單一 feature 檢查 | 8 個都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check` | PASS |
| rustdoc `-D warnings` | acmeui-ui 和 acmeui-widgets 都通過 |
| `gen_lucide_icons.py --check` | PASS |

## 後續

還剩 input_otp 的 □、lightbox 的 📷、radial 圖表的 ■。
