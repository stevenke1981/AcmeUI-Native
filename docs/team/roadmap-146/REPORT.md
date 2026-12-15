# ROADMAP 146 — 用 canvas 畫圓點和外圈

2026-12-15。基底 `master` @ `0c22350`，分支 `sdk/roadmap-146-drawn-dots`。執行模式：Claude Opus 5.5 單一寫入者。來源：137 留下的「剩餘文字字元：carousel 圓點、radio 的 ● 指示」。

## 變更

- **共用 helper**：新增 crate 內部的 `dot_mark(fill, size, token)`，在 canvas 上畫三種形狀，墨色在繪製時從主題 token 取得：
  - 空心外圈（`Ring`）
  - 外圈加圓點（`RingDot`）
  - 實心圓（`Solid`）
- **元件**：

  | 元件 | 之前 | 現在 |
  |---|---|---|
  | `radio` | ● / ○ 文字 | 選取：Primary 外圈加圓點；未選取：MutedForeground 外圈。尺寸 16 px，整列垂直置中 |
  | `carousel`（browser） | ● / ○ 文字 | 目前頁：Primary 實心圓；其他頁：MutedForeground 外圈。尺寸 8 px |
  | `timeline` | ● 文字 | Foreground 實心圓，尺寸 8 px |
  | `mobile_carousel` 頁碼按鈕 | ● / ○ 文字 | 顯示 1、2、3…。目前頁仍用 Primary 樣式，名稱是「Slide N, current」，而且包含顯示的數字，符合 WCAG 2.5.3 |

- **字型**：Gallery 的字型沒有「●」「○」，原本會畫成缺字方框。
- **為什麼不用 `IconName`**：新增 `IconName` 要改 Lucide 產生的檔案，`ALL` 陣列的長度和 consumer 範例也會跟著變，對這次的目的來說範圍太大。
- **相容性**：公開 API 沒有改變。圖形都是 decorative，名稱和狀態維持原樣。

## 驗證

| Gate | 狀態 |
|---|---|
| 讀回測試 | 測試 helper `dot_fill` 會在淺色主題下實際繪製，讀出形狀和墨色。radio、carousel、timeline 的測試都用它比對 |
| 對比 | MutedForeground、Primary、Foreground 在所有主題的淺色和深色下，對 surface 和 background 都至少 3:1（WCAG 1.4.11） |
| mobile_carousel | 三個按鈕依序是 `1` Ghost、`2` Primary「Slide 2, current」、`3` Ghost |
| `icon_button_names` | 頁碼按鈕不再只有符號，所以從這個測試的案例移除。名稱改由 mobile_carousel 自己的測試檢查 |
| Gallery | 這四個元件都不在 golden 截圖裡，所以截圖沒有變。我暫時把 4 個 golden 案例指到它們的位置，看過以下畫面，之後已還原 `main.rs` 和 golden 測試檔：<br>• Inputs 頁的 radio（淺色）<br>• Mobile 頁的頁碼按鈕（淺色）<br>• Overlay 頁的 carousel（深色）<br>• Foundations 頁的 timeline（淺色） |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• 拿掉中心圓點<br>• 實心改成外圈<br>• radio 外圈改用 Border<br>• carousel 永遠標第一頁<br>• timeline 改用 Primary<br>• 頁碼從 0 開始<br>• 拿掉 decorative |
| 測試數量 | • workspace 2,651 個<br>• acmeui-ui full 1,102 個<br>• Gallery 294 個<br>• SDK consumer 31 個 |
| 單一 feature 檢查 | foundations、inputs、browser、mobile、layout、overlay、desktop、charts 各自開啟時都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 限制與後續

- **其他缺字方框**：這次的截圖裡還有幾處同樣畫成方框，已記在 todos：
  - browser `carousel` 的左右箭頭；
  - `rating` 的星號；
  - `select` 的下拉符號；
  - `search_input` 和 `indicator` 的圖示。
- **timeline 圓點顏色**：所有種類都用 Foreground，沒有依 Success、Warning 等種類上色。如果要上色，得先確認在各種 card 背景上的對比。
