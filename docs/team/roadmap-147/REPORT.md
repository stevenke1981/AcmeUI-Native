# ROADMAP 147 — 修掉剩下的缺字方框

2026-12-15。基底 `master` @ `0cb13f8`，分支 `sdk/roadmap-147-missing-glyphs`。執行模式：Claude Opus 5.5 單一寫入者。來源：146 截圖裡看到的缺字方框。

## 變更

| 元件 | 之前 | 現在 |
|---|---|---|
| `rating` | ★ / ☆ 文字 | 畫出來的五角星：實心是 Warning，空心外框是 MutedForeground，16 px。整列垂直置中 |
| `carousel`（browser）箭頭 | ◀ / ▶ 文字 | ChevronLeft 和 ChevronRight 圖示。名稱「Previous slide」「Next slide」不變 |
| `select` | ▾ 文字 | ChevronDown 圖示 |
| `search_input` | ⌕ 文字 | Search 圖示 |
| `indicator` | 彩色 emoji，加上 ping 時的「◌」 | 依狀態上色的圓點：<br>• Online：Success 實心<br>• Busy：Danger 實心<br>• Away：Warning 實心<br>• Offline：MutedForeground 外圈<br>• ping：外圈加圓點 |

- **五角星的畫法**：放在 146 的 `dot_mark` 模組裡，只在 `inputs` feature 下編譯。外圈頂點落在正方形的內切圓上，內圈半徑是外圈的 0.45 倍。實心從中心扇形三角化填滿，空心畫成封閉外框。
- **indicator 的無障礙**：整列的名稱改成「標籤, 狀態」，例如「Syncing, Online」，標籤本身改為 decorative。原本螢幕閱讀器會把 emoji 念成「green circle」。
- **保留的 API**：`IndicatorStatus::glyph()` 留給純文字的情境使用。
- **相容性**：公開 API 沒有改變。

## 驗證

| Gate | 狀態 |
|---|---|
| 五角星 | 10 個頂點的半徑依序在 8 和 3.6 之間交替，第一個頂點朝正上方，全部落在正方形內。`star_fill` 用同一個 `paint_star` 重畫來比對，讀出實心或空心和墨色 |
| rating | `max(4).value(2)` 依序是兩顆實心 Warning 星、兩顆空心 MutedForeground 星，所有星星都是 decorative |
| indicator | 4 種狀態與 ping 組合下，圓點的形狀、墨色和名稱都正確，例如「Syncing, Online」「Busy」。標籤是 decorative |
| carousel | 不論有沒有接 `on_prev`、`on_next`，兩種建構路徑都畫 Chevron，名稱也不變。這是補測試後才涵蓋的，最初只測了沒有接訊息的路徑 |
| select、search_input | 都畫對應的圖示，文字裡已經沒有「▾」「⌕」 |
| 對比 | Warning、Success、Danger 也加進 146 的 3:1 測試，所有主題都通過 |
| Gallery catalog 測試 | 星星是 mesh，所以 catalog 的「有畫東西」檢查也把頂點都落在元件範圍內的 mesh 算進去 |
| Gallery 畫面 | 這些元件都不在 golden 截圖裡，所以截圖沒有變。我暫時把 golden 案例指到它們的位置，看過以下畫面，之後已還原測試檔：<br>• Inputs 頁（淺色和深色）<br>• Overlay 頁的 carousel（深色）<br>• Foundations 頁的 indicator |
| Mutation | 以下 8 種改動都會讓測試失敗：<br>• 內圈半徑改變<br>• 評分多算一顆星<br>• ping 改成實心<br>• Busy 改用 Warning<br>• 名稱少了狀態<br>• 有接訊息時 Next 改畫 ChevronLeft<br>• 搜尋圖示換成 Filter<br>• 下拉符號換成 ChevronRight |
| 測試數量 | • workspace 2,655 個<br>• acmeui-ui full 1,106 個<br>• Gallery 294 個<br>• SDK consumer 31 個 |
| 單一 feature 檢查 | foundations、inputs、browser、mobile、layout、overlay、desktop、charts 各自開啟時都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 限制與後續

- **只畫一次的狀態**：indicator 的 ping 是靜態外圈，沒有動畫。
- **Gallery 字型**：中文字和左側選單的圖示仍然是方框，因為 Gallery 的字型沒有 CJK 字。這屬於字型設定問題，不是元件的問題，需要另外處理。
