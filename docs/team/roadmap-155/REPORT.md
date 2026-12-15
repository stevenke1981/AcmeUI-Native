# ROADMAP 155 — input_otp、lightbox 和圓餅圖圖例

2026-12-15。基底 `master` @ `5ce703f`，分支 `sdk/roadmap-155-last-glyphs`。執行模式：Claude Opus 5.5 單一寫入者。來源：149 掃描剩下的最後三個缺字。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| `IconName` | 34 個圖示 | 新增 `Image`（Lucide `image`），變成 35 個 |
| 收合的 `lightbox` | 「📷」文字 | MutedForeground 的 Image 圖示 |
| `input_otp` 的格子 | 沒有外框的 stack，空格子放「□」文字（缺字，螢幕閱讀器也會念出來） | 40 × 48 的 Outlined card，數字置中；空格子只有外框 |
| 圓餅圖和甜甜圈圖的圖例 | 有顏色的「■」文字 | 用 slice 顏色畫的 10 px 色塊，整列垂直置中 |

## 過程中的修正

第一次截圖時，input_otp 的空格子完全看不見。原因是 row 的 border 樣式不會被繪製，只有 card 會畫框，所以格子改用 Outlined card。

## 驗證

| Gate | 狀態 |
|---|---|
| lightbox | 收合時的 canvas 是 decorative，在淺色和深色主題下畫出的內容和直接畫 MutedForeground 的 Image 圖示完全相同；只開 browser feature 時也測過 |
| input_otp | 每格都是 Outlined card、內容置中；有值的格子只有一個數字，空格子沒有任何文字 |
| 圖例 | chart 測試改成檢查畫出的色塊顏色，每個 slice 一個；Gallery 的 pie 顏色測試改成找 10 px 的色塊 quad，以前找的是「■」文字 |
| Mutation | 以下 5 種改動都會讓測試失敗：<br>• Image 改成 Folder<br>• lightbox 圖示改用 Foreground<br>• 格子改用 Plain card<br>• 拿掉置中<br>• 色塊改成透明 |
| 畫面 | 以下畫面已看過，暫時改動的 catalog 和 golden 測試檔都已還原：<br>• Inputs 頁的 input_otp（淺色、深色）<br>• Overlay 頁收合的 lightbox（暫時把 catalog 改成 `.open(false)`）<br>• Charts 頁的圖例<br>`charts_meshes_light` 的 golden 已重新 bless |
| 測試數量 | • workspace 2,671 個<br>• acmeui-ui full 1,122 個<br>• Gallery 294 個<br>• SDK consumer 31 個，已改成檢查 35 個圖示 |
| 單一 feature 檢查 | 8 個都沒有警告 |
| Clippy `-D warnings`、`cargo fmt --check` | PASS |
| rustdoc `-D warnings` | acmeui-ui 和 acmeui-widgets 都通過 |
| `gen_lucide_icons.py --check` | PASS |

## 重新掃描的結果

這一輪改完後重新跑 cmap 掃描，剩下的字元如下：

- **刻意保留的**：
  - `native.rs` 的 ⌘ 是快捷鍵文字。
  - indicator 的 `glyph()` 是給純文字情境用的。
  - sidebar 不帶 `on_select` 時的標籤有測試鎖定。
- **待確認的**：mobile_banner 和 notification 的 ✓ ⚠ ✗，下一輪確認它們是實際畫出來的，還是純文字替代字元。
