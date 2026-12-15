# ROADMAP 158 — markdown_view 的行內語法

2026-12-15。基底 `master` @ `96eb52d`，分支 `sdk/roadmap-158-markdown-inline`。執行模式：Claude Opus 5.5 單一寫入者。來源：todos 裡 ROADMAP 118 底下的「`markdown_view` parses no inline bold, italics or links」。

## 範圍

label 只有一種字重和字型樣式。要畫出粗體或斜體，得先讓 label 支援字重，還要能在同一行裡混用不同樣式（rich text），範圍太大。這一輪先解決看得到的問題：以前 `**today**` 會連星號一起畫出來，螢幕閱讀器也會把星號念出來。

## 變更

### 行內語法

適用於標題、清單項目、引言和一般段落，但不包括程式碼區塊。

| 原文 | 顯示 |
|---|---|
| `**strong**`、`__strong__`、`*em*`、`_em_` | 只顯示文字 |
| `` `code` `` | 內容原樣顯示，裡面的星號不處理 |
| `[text](url)` | 只顯示 text；連結文字裡的語法也會處理 |
| `\*`、`\[` 這類反斜線跳脫 | 顯示成星號、中括號本身 |
| 沒有配對的標記、字中間的 `_`（`snake_case`）、前面是空白的結尾標記 | 原樣保留 |

實作逐字元處理（`Vec<char>`），不用 byte offset。

### 清單

- `* ` 和 `+ ` 開頭的行也會被當成清單項目。
- 項目符號和文字之間加了 6 px 間距。以前會黏在一起，例如「•One」。

### Gallery 範例

範例改成用到粗體、連結、行內程式碼和斜體。

## 驗證

| Gate | 狀態 |
|---|---|
| `inline_text` | 14 個案例，包括中文、`snake_case`、沒有配對的標記、以空白分隔的星號，以及反斜線跳脫 |
| 各種行 | 標題、段落、三種項目符號和引言都會拿掉語法，程式碼區塊原樣保留；三列清單的間距都是 6 |
| Gallery | catalog 的 markdown 文字是「Notes · 筆記」、「Ships today, see the guide.」、「One cmd」、「Two」、「Quoted · 引言」 |
| Mutation | 以下 8 種改動都會讓測試失敗：<br>• 字中間的 `_` 也當成開頭<br>• 結尾標記前面是空白也接受<br>• 段落不處理語法<br>• 連結文字不處理語法<br>• 行內程式碼的內容也處理語法<br>• 只認 `- ` 開頭的清單<br>• 清單間距改成 0<br>• 不處理反斜線跳脫<br>前兩種第一次跑時沒被抓到，補上 `snake_case and tail_` 和 `*a *b` 兩個案例後就會失敗 |
| 畫面 | 看過 Layout 頁的 markdown_view（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量 | • workspace 2,677 個<br>• acmeui-ui full 1,125 個<br>• Gallery 297 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、desktop 單一 feature 檢查 | PASS |

## 還沒做的

- 粗體和斜體沒有畫出來，連結也不能點。
- 截圖時發現 `property_grid` 的名稱和值黏在一起（「Width1280」），已記到 todos。
