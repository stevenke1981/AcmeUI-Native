# ROADMAP 142 — 關閉按鈕改用 Close 圖示

2026-12-15。基底 `master` @ `87a57cf`，分支 `sdk/roadmap-142-close-icons`。執行模式：Claude Opus 5.5 單一寫入者。來源：141 的後續項目「關閉按鈕的 ✕ 還是文字」。

## 變更

- **關閉、移除按鈕**：14 個元件裡共 18 顆按鈕，改成空 label 加 `leading_icon(Close)`，和 `icon_button` 的做法一樣。
  - 涵蓋的元件：lightbox、title_bar、window_controls、alert、banner、tag、tag_input、mobile_banner、mobile_drawer、drawer、fullscreen、modal、notification、toast。
  - 名稱維持「Close」「Dismiss」「Remove …」不變。
  - 用 `acmeui_widgets::IconName`，所以只開 `browser` feature 時也能編譯。
- **裝飾性的關閉**：被動的 modal 和 fullscreen 關閉，以及 multi_select 標籤上的關閉，改成裝飾性的 Close 圖示 canvas。
- **Gallery 字型缺字也一併修好**：內建字型沒有「✕」這個字元，所以 Mobile banner 的關閉按鈕原本顯示一個方塊，140 的截圖就是這樣；現在會畫出向量圖示。

## 驗證

| Gate | 狀態 |
|---|---|
| 所有元件的關閉按鈕 | `close_buttons_draw_the_close_icon_and_are_named`：15 個案例，每顆按鈕 label 是空的、名稱正確、畫 Close 圖示 |
| modal、fullscreen | 有回呼時是 Close 圖示按鈕，名稱是「Close」；被動時是裝飾性的 Close 圖示 |
| 被動符號 | modal 沒有「✕」文字，裝飾性 canvas 只有一個 |
| Gallery | • snackbar：文字筆數變成 2，只剩訊息和 action<br>• banner：測試用的 renderer 會為空 label 留一段沒有字形的文字，有字形的只有 2 段<br>• 暫時把畫面捲到深色的 Mobile banner，看過關閉按鈕確實畫出置中的 ✕ 圖示，之後已還原測試檔<br>• golden 截圖沒有變化 |
| Mutation | 以下 6 種改動都會讓測試失敗：<br>• modal、fullscreen、mobile_banner、tag 沒有圖示（4 種）<br>• modal 被動時用回文字<br>• window_controls 用回「✕」<br><br>原本 mobile_banner 和 tag 的 mutation 沒被抓到，補了涵蓋所有元件的測試後才抓到。我也試過讓 Gallery 畫空文字，測試沒抓到，原因是 painter 本來就會丟掉空字串，所以那個 Gallery 改動不需要，已經還原 |
| 測試數量 | • workspace 2,638 個<br>• acmeui-ui full 1,089 個<br>• Gallery 294 個<br>• SDK consumer 31 個 |
| 各 feature 單獨檢查 | foundations、inputs、overlay、mobile、desktop、browser 都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 限制與後續

- **測試用的 renderer**：Gallery 只在測試裡用的 `render_content` 不畫按鈕圖示，畫面以 scene painter 為準。
- **還剩的文字符號**：carousel 的 ●/○ 和 radio 的 ●，兩者都已經是裝飾性。
