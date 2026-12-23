# ROADMAP 235 — 端到端幀成本：方案

2026-12-23。基底 `master` @ `fc38dfa`。

## 第一性原理

一幀該付的成本應該和「改變了多少」成正比，不是和「畫面有多大」成正比。所以先量：什麼都沒變時再畫一次，要多少錢？

量測方式：`cargo test --release --locked -p acme-ui-gallery frame_profile -- --ignored --nocapture`。真實 Gallery 8 頁、1100×700、內建 Noto Sans、CPU renderer，41 個樣本取中位數。原始輸出見 `evidence/profile-before.txt`。

| 頁面（內容不變的重複幀） | 節點 | `frame()` µs | raster µs | 合計 µs |
|---|---|---|---|---|
| Design System | 293 | 2,978 | 4,410 | 6,965 |
| Foundations | 638 | 8,777 | 4,994 | 13,653 |
| Inputs | 432 | 5,063 | 3,653 | 8,690 |
| Layout | 416 | 5,095 | 4,455 | 9,530 |
| Overlay | 235 | 2,940 | 40,437 | 43,517 |
| Data | 137 | 1,491 | 4,301 | 5,822 |
| Charts | 191 | 2,132 | 4,330 | 6,424 |
| Mobile | 426 | 4,661 | 11,793 | 16,632 |

hover 和 scroll 的數字與重複幀幾乎相同。結論：目前的成本和改變量無關，這就是最大的浪費。

## 不該存在的工作

| # | 工作 | 依據 | 做法 | 預期 | 最小驗證 |
|---|---|---|---|---|---|
| W1 | 內容沒變也整張重畫 | raster 占重複幀 37–93% | 以每個 draw command 的指紋比對前一幀，只重畫受損矩形 | 重複、hover、spinner 幀的 raster 降 10 倍以上 | 隨機場景序列與「全新 renderer 整張重畫」逐像素相同 |
| W2 | 半透明純色逐像素做浮點除法 | Overlay 的 quads 32.8 ms／110 萬半透明像素，約 29 ns／像素 | 不透明底加固定來源色時，每通道只有 256 種結果，用查表 | Overlay 整張重畫 40 ms → 5 ms 以下 | 查表結果與 `blend` 逐值相同 |
| W3 | 每幀重新量測全部文字葉節點 | Foundations 每幀 1,429 次量測、0 次 miss；含文字 3,190 µs、不含文字 299 µs | `FontSystem` 提供量測環境的識別值，沒變就不標 dirty | 重複幀 layout 計算降約 10 倍 | 既有「保留 engine ＝ 新 engine」隨機測試，加上換字型實例與換 family |
| W4 | 空白字元每幀重新光柵化 | `prepare` 對沒有 bitmap 的 glyph 不留紀錄，每次都呼叫 `get_image_uncached` | 記住「沒有 bitmap」 | paint 下降 | 第二次 `prepare` 的光柵化次數為 0 |
| W5 | 畫面外的內容照樣 shape、prepare、送進 Scene | Foundations 2,723 個 glyph 中 2,315 個在畫面外（85%） | 繪製時略過視窗外的節點 | paint 與 GPU 上傳量下降 | 裁切前後的畫面逐像素相同；hit index 不變 |
| W6 | hover／scroll 也重建 widget tree 與 layout | build＋layout 占 `frame()` 約 75% | 只有 hover／scroll 改變時，沿用上一幀的 `FrameLayout` | hover／scroll 的 `frame()` 只剩 paint | 沿用的幀與完整重建的 Scene 相同 |
| W7 | 穩態 reconcile 仍建 3 組雜湊表並複製字串 | 1,011 節點 780 µs、1,359 次配置 | 子節點順序與 key 沒變時走直線比對 | 降 3 倍以上 | 隨機樹序列與舊演算法的 ID、dirty、report 相同 |
| W8 | QR code 每幀重新編碼 | Foundations 建樹 1,462 µs，其他頁 106–386 µs | 有上限的編碼快取 | Foundations 建樹降至和其他頁相當 | 快取結果與直接編碼相同 |

## 考慮後不做

- **多執行緒 raster**：W1、W2 已消掉主因，不值得多背執行緒與 layer 合成的複雜度。
- **新依賴（tiny-skia、rayon、SIMD crate）**：不需要。
- **改寫 GPU 後端**：這次的 headless 量測沒有涵蓋 GPU 時間，沒有依據就不動。W3–W8 在兩個後端都有效。
- **Gallery 以外的 `FramePipeline` 公開 API**：每個 host 目前都自己串接幀流程，值得做，但會擴張公開 API，留給主人決定。

## 分工

四個 Sonnet 代理，各自 worktree，寫入檔案不重疊：

| 工作 | 檔案 |
|---|---|
| A：W1、W2 | `crates/acme-render-cpu/` |
| B：W3、W4 | `crates/acme-text/`、`crates/acme-layout/` |
| C：W7、W8 | `crates/acme-core/src/tree.rs`、`crates/acme-widgets/src/{view_bridge,retained_binding}.rs`、`crates/acme-ui/src/foundations/qr_*` |
| D：W5、W6 | `apps/acme-gallery/src/` |

整合、量測、文件與 PR 由 Lead 負責。
