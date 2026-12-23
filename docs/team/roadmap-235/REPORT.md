# ROADMAP 235 — 端到端幀成本：結果

2026-12-23。基底 `master` @ `fc38dfa`。方案見 [PLAN.md](PLAN.md)。執行模式：Claude Opus 5.6 擔任 Lead 和整合者；實作和捲動優化由代理在各自的 worktree 完成；三個沒有參與實作的 Claude Sonnet 5.6 代理負責審查。

## 結果

真實 Gallery 8 頁，1100×700，CPU renderer，release。優化前、後兩份執行檔交替各跑 5 次，取中位數。單位 µs，數字是 `frame()` 加 raster。原始輸出：[profile-interleaved.txt](evidence/profile-interleaved.txt)。

| 頁面 | 重複幀 | 捲動 | hover |
|---|---|---|---|
| Design System | 6,086 → 564（10.8×） | 7,220 → 888（8.1×） | 6,758 → 148（46×） |
| Foundations | 11,056 → 1,160（9.5×） | 10,416 → 1,614（6.5×） | 11,394 → 381（30×） |
| Inputs | 5,865 → 674（8.7×） | 7,160 → 773（9.3×） | 6,036 → 210（29×） |
| Layout | 6,628 → 723（9.2×） | 7,218 → 1,256（5.7×） | 6,897 → 279（25×） |
| Overlay | 29,033 → 442（66×） | 27,216 → 1,317（21×） | 29,121 → 196（149×） |
| Data | 4,494 → 242（19×） | 4,409 → 596（7.4×） | 5,039 → 148（34×） |
| Charts | 4,973 → 322（15×） | 4,891 → 927（5.3×） | 4,262 → 198（22×） |
| Mobile | 15,294 → 739（21×） | 16,188 → 2,392（6.8×） | 15,834 → 299（53×） |
| 幾何平均 | **15×** | **7.9×** | **39×** |

「重複幀」是內容不變、但重建整棵樹的幀。

- **沒有全面達到 10 倍：** 捲動只有 Overlay 超過 10 倍；重複幀有 3 頁（Foundations、Inputs、Layout）在 8.7 到 9.5 倍。
- **冷啟動第一幀：** raster 快 1.8 到 10.8 倍。`frame()` 沒有可辨識的改變：各頁有增有減，而同一份執行檔各輪之間就差 20% 到 70%。見 [profile-cold.txt](evidence/profile-cold.txt)。

## 子系統

`acme-benchmark` release，中位數。前後不是交替量的，時間只看量級；配置次數很穩定。

| 案例 | 前 | 後 |
|---|---|---|
| `retained/reconcile_steady_1011_widgets` | 780 µs，1,359 次配置 | 57 µs，1 次 |
| `text/layout_50_labels` | 222 µs，607 次 | 8.2 µs，1 次 |
| `text/layout_then_paint_50_labels` | 247 µs，758 次 | 42 µs，152 次 |
| `layout_frame/noop_500_nodes` | 280 µs | 79 µs |
| `render_cpu/layer_full_frame` | 81.0 ms | 1.8 ms |

五個案例的配置量預算調低到新水準，由 CI 把關。

## 做了什麼

- **W1：** CPU renderer 比對前一幀的繪製指令，只重畫受損的矩形。內容相同但每幀新建的圖片也視為沒變。
- **W2：** 半透明像素改用查表和整列處理。後續再減少整張重畫的成本：取整不再呼叫 libm（約占每次 blend 90 ns 中的 80 ns）、圓角內部整段填色、整像素圓角每種半徑只積分一次。
- **W3：** `FontSystem::measurement_id`（本批次唯一新增的公開 API）識別量測環境；沒變的樹不重新量測，也不重新 layout。
- **W4：** 記住沒有 bitmap 的 glyph。
- **W5：** Gallery 不畫視窗外的節點。
- **W6：** hover 和頁面捲動沿用上一幀的 layout。
- **W7：** 沒變的子節點清單不再建雜湊表。
- **W8：** QR 編碼快取，每個執行緒最多 32 筆、256 KiB。

沒有新增第三方套件、執行緒或 `unsafe`。Gallery 改為直接依賴 workspace 既有的 `unicode-segmentation`。

## 審查發現

沒有 P0 或 P1。三個 P2 都已重現、修正，並有拿掉修正就會失敗的測試：

| 問題 | 來源 |
|---|---|
| 座標約 1e19 的 mesh 會畫到受損矩形外面 | 直接繪製是本批次帶進來的；layer 殘影是既有問題 |
| 邊長超過 2^24 像素時局部重畫會 panic | 本批次 |
| 大量堆疊的組合記號在標籤捲出畫面時消失 | 本批次 |

- **CPU 對照：** 以 `f6f9f18` 的 renderer 整張重畫為準，約 66 萬幀隨機場景沒有其他差異（mesh 座標限制在 ±3e9）。這輪對照跑在 `eca9eba`，早於後來的整張重畫優化；後者靠 quad oracle、窮舉 blend 測試和 24 組 Gallery 幀序列的 checksum 驗證。
- **Gallery 對照：** 128 組、每組 300 步的隨機操作，沿用 layout 和完整重建的結果相同；33,280 幀的裁切與不裁切結果相同。

## 驗證

| Gate | 狀態 |
|---|---|
| `cargo test --locked --workspace --no-fail-fast` | PASS：2,839 通過、0 失敗、19 忽略；golden 不變 |
| `cargo test -p acmeui-ui --all-features` | PASS：1,215 |
| SDK consumer | PASS：31 |
| Clippy `-D warnings`、fmt、rustdoc `-D warnings`、`check_package.py`、配置量預算 | PASS |
| 真實視窗，CPU 和 GPU 後端（Windows 11，debug） | 以 UI Automation 確認能啟動、切頁並保持回應；CPU 後端閒置 5 秒用掉 0 秒 CPU。視窗被其他視窗遮住，沒有截圖，**沒有目視確認** |
| 真實滑鼠 hover 和捲動、GPU 幀時間、`#[ignore]` 的 GPU 測試、注音 IME、螢幕閱讀器、macOS／Linux 執行 | NOT_RUN |

## 已知、未處理

- **W1、W2 只對 CPU 後端有效。** GPU 後端只受惠於 `frame()` 變快，GPU 時間沒有量。
- **W5、W6 在 Gallery 裡，不在 SDK。** 其他 host 要自己做；放進 SDK 需要新的公開 API，由擁有者決定。
- **字型診斷：** 沒變的 layout 不再 shape 文字，所以不會刷新 `FallbackDiagnostics`（MIGRATION M57）。
- **QR 內容會留在快取：** 元件消失後，內容（可能是 `otpauth://` 這類機密）仍在記憶體裡，直到被新的 QR code 擠掉。
- **`surface_finish` 每幀重建漸層圖。** 已不會造成重畫，但建圖本身仍有成本。
- **捲動沒有平移前一幀的像素：** renderer 不知道捲動量，自行推斷不夠簡單。這是捲動要再進一步的主要方向。
