# ROADMAP 132 — QR code 錯誤更正等級與自動編碼模式

2026-12-15。基底 `master` @ `e29624a`，分支 `sdk/roadmap-132-qr-levels`。執行模式：Claude Opus 5.5 單一寫入者。依據：[owner 決定](../../status/owner-decisions-2026-12-15.md)的「qr_code」一項——只開放錯誤更正等級 L/M/Q/H，編碼模式自動選。

## 變更

- **公開 API**：
  - 新增 `QrErrorCorrection`，有 `L`、`M`、`Q`、`H` 四個值，預設是 `M`，和原本的行為一樣。
  - `qr_code(..)` 新增 `.error_correction(level)`。`QRCodeBuilder` 多了一個公開欄位 `error_correction`。
  - 編碼模式不對外開放。
- **編碼器 `qr_encode`**（內部模組）：
  - **錯誤更正表格**：依 ISO/IEC 18004 補上 L、Q、H 三個等級的區塊表，以及各自的 format bits。
  - **自動選模式**：整個值只用一種模式。全是數字就用 numeric；只含大寫字母、數字和 ` $%*+-./:` 就用 alphanumeric；其他都用 UTF-8 byte。空字串也用 byte。
  - **計數欄位寬度**：依版本 1–9、10–26、27–40 三段，分別使用標準規定的寬度。
- **容量**：
  - 依等級而定，版本 40 可放 2,953（L）、2,331（M）、1,663（Q）、1,273（H）bytes。
  - 數字或大寫內容可以用更小的 code。例如 41 位數字在 1-L 就放得下；改用 byte 模式要到版本 3。
- **無障礙標籤**：內容放不下時，標籤會說明是在哪個等級下太長。
- **Gallery**：Foundations 頁在原本的 code 旁邊加了一個 H 等級的例子。內容 `HTTPS://ACME-UI.NATIVE/H` 是大寫，所以會用 alphanumeric 模式。

## 驗證

| Gate | 狀態 |
|---|---|
| 獨立解碼器 | • 四個等級 × 40 個版本，都用滿容量的內容編碼，再用 `rqrr` 解碼<br>• 內容、版本、等級都正確，表示區塊表和 Reed-Solomon 都對<br>• 這個測試改成每個等級一個執行緒，跑完約 7.5 秒 |
| 標準容量 | numeric、alphanumeric、byte 三種模式的容量，都和標準 Table 7 一致：<br>• 版本 1：L、M、Q、H 四個等級<br>• 版本 10：M<br>• 版本 40：L、M、Q、H 四個等級 |
| 版本遞增 | 每個等級下，內容比某版本多一個 byte，就會換到下一版；超過版本 40 就回傳 `None` |
| 模式 | • 數字、大寫網址、代碼、小寫網址、中文、空字串，都選到正確的模式，而且四個等級都能解碼<br>• numeric 和 alphanumeric 在版本 9/10、26/27 計數寬度改變的地方，滿容量都能解碼 |
| 元件 | • 畫出來的 QR code 在四個等級下都能掃描，解出的等級也正確<br>• 放不下時，標籤會依等級說明；H 等級剛好在 1,273 bytes 的上限 |
| Gallery | • H 等級的 code 在亮色和暗色下都能掃描，解出等級 H<br>• 原本的 code 仍然是 M 等級<br>• 每個主題原本的掃描測試都通過 |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• L 和 M 的 format bits 對調<br>• Q 等級的區塊表錯一格<br>• 數字內容不用 numeric 模式<br>• alphanumeric 兩個字元的順序對調<br>• numeric 兩位數組的位元數錯誤<br>• 元件忽略選定的等級<br>• 計數寬度的版本分界錯誤 |
| 測試數量 | • workspace 2,609 個全部通過<br>• acmeui-ui full 1,064 個<br>• SDK consumer 26 個 |
| Clippy `-D warnings`、`cargo fmt --check` | PASS |

## 限制與後續

- **一種模式**：整個值只用一種模式，沒有混合分段，也沒有 Kanji 模式。例如網址裡夾一長串數字時，code 不會是最小的。
- **還沒在真實視窗確認**：這批沒有改到視窗互動。Gallery 的 code 用 CPU 渲染加解碼器驗證過，但還沒用手機實際掃描。
- **人工確認**：用手機掃描 Gallery 上的兩個 code，亮色和暗色都要掃。
- **相容性**：不是破壞性變更。預設等級和原本相同，`QRCodeBuilder` 不能用 struct literal 建立，所以新增欄位不會影響使用者。
