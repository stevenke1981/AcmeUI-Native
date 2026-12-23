# ROADMAP 236 — 把 layout 沿用和可見性判斷放進 SDK

2026-12-23。基底 `master` @ `3bb98c1`，分支 `sdk/roadmap-236-frame-reuse`。執行模式：Claude Opus 5.6 單一寫入者，一個 Claude Sonnet 5.6 代理獨立審查（只讀程式碼）。來源：擁有者在 2026-12-23 的決定。設計理由見 [ADR 0009](../../adr/0009-frame-reuse.md)。

## 問題

ROADMAP 235 的 layout 沿用和略過畫面外文字只在 Gallery 裡，其他 host 用不到。

更正 235 報告：SDK 的 `Painter` 本來就會略過 clip 外的方塊、圓形和圖片，也有 `is_visible`。缺的是在 shape 文字之前的判斷，以及 layout 沿用。

## 變更

- **`acmeui_widgets::FrameReuse<K, L>`：** host 用 `paint_only` 或 `invalidate` 回報變更；沒有回報就重建。
- **`Painter::is_visible_within(rect, margin)`：** 墨跡可能超出方框時的可見性判斷。
- **`TextStyle::ink_margin(text)`：** 文字可能超出方框多少，包含堆疊的組合記號。
- **`GlyphDraw` 文件：** 座標是實體像素，原本寫成邏輯像素。
- **Gallery：** 改用 `FrameReuse` 和 `ink_margin`，拿掉自己的狀態機，也不再直接依賴 `unicode-segmentation`。
- **`examples/sdk-consumer`：** hover 幀沿用 layout；M58 的範例是可執行的測試。

沒有做「`Painter` 自動裁文字」：glyph 是實體像素，painter 不知道縮放倍率。

## 審查發現

全部已處理：

| 等級 | 問題 | 處理 |
|---|---|---|
| P0 | SDK consumer 沒有 import `FrameReuse`，不能編譯 | 補上 import |
| P1 | ADR 說漏報變更只會變慢；其實漏報後再 `paint_only` 會畫出舊 layout | 更正 ADR，在 rustdoc 和 M58 寫明要回報哪些變更 |
| P2 | 沒說明多視窗的用法 | 寫明每個視窗一個，或把 `WindowId` 放進 key |
| P2 | 文字超出傳入的 rect 時，`is_visible_within` 可能誤答看不見 | 寫明 rect 必須涵蓋整段文字 |
| P2 | 字級無效時 `ink_margin` 低估 | 改用和 `shape` 相同的預設值 |
| P2 | consumer 的一個斷言證明不了 hover 有畫出來 | 改成和第二個沒有 hover 的幀比較 |

## 驗證

| Gate | 狀態 |
|---|---|
| Gallery 既有的沿用與裁切對照測試 | PASS，測試沒有修改 |
| Mutation | consumer 的點擊不讓 layout 失效、hover 不改樣式，兩個都被測試抓到 |
| 完整測試、Clippy、rustdoc、fmt、套件檢查 | 見 PR 的 CI |
| 真實視窗 | NOT_RUN |

## 已知、未處理

- 原本的 Gallery（`apps/gallery`）和 Playground 還沒改用 `FrameReuse`。
- 沒有量 SDK consumer 的時間；它的畫面太小，看不出差別。Gallery 的數字見 ROADMAP 235。
