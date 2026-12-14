# ROADMAP 109 — `qr_code` 畫出可以掃描的 QR code

2026-12-15。分支 `sdk/roadmap-109-qr-encoder`，接在 ROADMAP 108 之後，等 #133 合併後才開 PR，所以 PR 的 diff 只有 109。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

`qr_code` 原本只畫一個 21×21 的裝飾圖樣：三個角有 finder，其他格子用 value 的雜湊值隨機填，不包含任何資料，所以無法掃描。文件註解寫著 `Placeholder:`，todo 裡也有一項「Real QR code rendering（currently placeholder）」還沒做。

## 變更

- **新的內部模組 `foundations/qr_encode.rs`**：依 ISO/IEC 18004 實作 QR Code Model 2 編碼器。
  - 支援 byte 模式、錯誤更正等級 M、version 1–40，最多 2,331 bytes。
  - 包含 Reed-Solomon（GF(256)，多項式 0x11D）、分組交錯、finder、timing、alignment、format 與 version 資訊、資料擺放、8 種 mask，以及 penalty 計分。
  - 不新增 runtime 相依套件，不改公開 API。
- **`qr_code`**：
  - 把 value 以 UTF-8 bytes 編碼，自動選能容納的最小 version。
  - 畫的時候保留標準要求的 4 個 module 寬的 quiet zone。
  - module 的邊長和 origin 都取整到整數邏輯像素，所以每個 module 寬度都一樣；多出來的空間併入 quiet zone。
  - 同一列相連的暗 module 合併成一個矩形，減少 quad 的數量。
  - module 用 `foreground` 和 `surface_elevated` 兩個 token 裡較暗的那個，底色用較亮的那個。所以不管哪個主題都是深色碼配淺色底，也就是掃描器預期的極性，而且沒有寫死任何顏色。
  - 值超過 2,331 bytes 時，只畫一個空框，accessible label 寫明「QR code unavailable: the value is longer than 2,331 bytes」。
  - 一般情況的 label 是「QR code: {value}」。
  - 文件註解拿掉 `Placeholder:`，source guard 的 placeholder 清單也移除 qr_code。
- **測試用相依套件**：acme-ui 和 Gallery 都加入 `rqrr = { version = "0.10", default-features = false }`，只在測試中用。
  - 它是另一個團隊寫的 QR 解碼器，拿來證明畫出來的碼真的能掃。
  - 授權是 (MIT OR Apache-2.0) AND ISC，都在 deny.toml 的允許清單內；最低 Rust 版本 1.64，低於專案的 1.88。
  - Cargo.lock 多了 rqrr、g2p、g2gen、g2poly、lru 0.16.4；hashbrown 沿用 lock 裡已有的版本。
- **Gallery**：Foundations 頁的 QR 從 96 改成 132（每個 module 4 px）；區塊標題改成「ProgressRing, QR code & LiveRegion」。

## 驗證

| Gate | 狀態 |
|---|---|
| `every_version_decodes_at_its_full_capacity` | version 1–40 各自用剛好塞滿的長度編碼，rqrr 解出原文，而且 rqrr 讀到的 version 和錯誤更正等級 M 都符合 |
| `one_byte_more_than_a_version_holds_moves_to_the_next` | 每個 version 多 1 byte 就會升一級；2,332 bytes 時回傳 `None` |
| `utf8_urls_and_empty_values_decode` | 空字串、URL、繁體中文、mailto 都能解回原文 |
| `every_mask_decodes` | 8 種 mask 分別強制套用，都能解回原文 |
| `reed_solomon_matches_the_standard_example` | 和 ISO/IEC 18004 Annex I 的「01234567」1-M 範例相比，10 個 ECC codeword 完全一致 |
| `the_painted_code_scans_dark_on_light_in_every_theme` | 13 個主題包 × 亮、暗兩種模式 × 兩組（值、尺寸），把 widget 畫出的 Scene 轉成灰階影像，rqrr 都能解碼 |
| `a_long_value_still_scans_at_a_larger_size` | 376 bytes 的值在 480 px 下能解碼 |
| Gallery `the_foundations_qr_code_scans_in_every_theme` | 用 CPU 光柵化器畫出整個 Foundations 頁，裁出 QR 那塊，在每個主題包的亮、暗模式下 rqrr 都解出 `https://acme-ui.native` |
| 和 `qrcode` 0.14.1 比對（scratch，不 commit） | 124 種長度（1 到 2,331 bytes，涵蓋 version 1–40）中，87 組完全相同，37 組只有選中的 mask 不同。把 mask 換成 qrcode 選的之後，37 組也逐個 module 完全一致。原因：qrcode crate 在註解中寫明它的 penalty 和標準有出入（balance 沒有按 5% 取整，rule 3 只要求單側淺色）。 |
| Mutation | 被抓到 9 個：GF 多項式、format 的 XOR 遮罩、拿掉 version 資訊、ECC 表某一格、character count 的位元數、深淺顏色選擇、quiet zone 改成 0、不取整、分組交錯。Gallery 測試另外抓到：master 版的 qr_code、深淺顏色選擇。<br>存活 1 個：penalty 改成常數。8 種 mask 都能解碼（mask 是從 format 資訊讀出的），所以等價。 |
| 開發中發現的問題 | module 寬 3.88 px 這種非整數時，rqrr 找不到 QR code，因為每個 module 被畫成 3 或 4 px 不等。整數尺寸時所有主題包都能解碼。取整就是為了這個。 |
| 真實視窗 | UIA 在 Foundations 頁找到一個 Image，名稱是「QR code: https://acme-ui.native」，大小 198×198 physical px（132 logical px × 1.5）。舊的「Decorative pattern」名稱已不存在。截取視窗被其他視窗擋住而被拒絕；依隱私規則不改用整個螢幕的截圖，可掃描性由 CPU 算繪的解碼測試驗證。沒有 panic。 |
| `cargo test --workspace` | 2,515 passed, 0 failed；acme-ui `--features full` 1,018；`inputs` 468、`layout` 592；其他 feature 的 `cargo check` 都通過 |
| golden 截圖 | 通過，QR 不在 golden 截圖的範圍內 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- 還沒有用實體手機掃過螢幕上的碼。目前的證據是：兩個獨立實作（rqrr 解碼、qrcode 編碼）的比對，加上 CPU 算繪的影像。
- 只支援 byte 模式和等級 M。沒有 numeric、alphanumeric、kanji 模式，也沒有 L、Q、H 等級；要選擇的話需要新增 API。
- module 取整到整數邏輯像素。在 1.25 倍這類縮放比例下，裝置像素仍可能是非整數。實際 GPU 算繪的效果沒有驗證。
- penalty 對 rule 3 的解讀比照 Nayuki：圖樣前面一格要淺色，行的兩端視為淺色。各家實作的 mask 選擇不同，但都不影響解碼。
