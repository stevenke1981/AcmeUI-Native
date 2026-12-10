# ROADMAP 072 — Area、Pie、Donut、Scatter 向量圖表

四張圖已在 `acme-ui` 使用 Canvas 與 Painter 繪製。唯一新增的公開 API 是 `AreaChartBuilder::show_grid(bool)`。既有 builder 方法、公開欄位與 Donut 的 `From` 轉換均保留，`acme-core` 的 Painter 與 Scene 無 API 變更。[Brief](BRIEF.md)

## 執行環境

- 執行模式依任務指定為 Codex CLI 0.174，`gpt-6.2-astra`，reasoning high，ChatGPT plan login（OpenAI API credits exhausted），single writer。Claude Opus 5.5 lead review pending。
- 測試對象為 `sdk/roadmap-072-vector-charts-1` 的未提交工作樹。基準與測試時的 HEAD 均為 `11a1e137545b613229a8d10fe9ae51f158dbeadb`（`11a1e13`）。
- Windows 11 Pro 10.0.22631、AMD Ryzen 9 3900X、`x86_64-pc-windows-gnu`、Rust/Cargo 1.88.0、Python 3.15.2、Pillow 13.0.0。相依套件與 CPU 預覽工具已可用。使用 debug/test profile。

## 實作與紅綠測試

依下表順序逐張修改。每一張圖的場景測試都先在原本的 widget tree 找不到資料 Canvas 而失敗，再通過相同測試。場景檢查使用非零繪製原點，涵蓋 light/dark、空資料、退化資料、主題色及可及名稱。以下圖表檔案皆位於 `crates/acme-ui/src/charts/`。

| 圖表 | 變更與驗證 | 逐項紀錄 |
|---|---|---|
| Area | `area_chart.rs`、`plot.rs`。依序連接有限樣本，以零為基線。Painter 只有多邊形外框，故在每對樣本間用中點插值的垂直四邊形填滿到零的區域，再畫趨勢線。填色範圍由繪圖區內的座標限定。單點畫圓點。新增 `show_grid(bool)`，預設開啟，關閉後保留基線。 | [紅](logs/area-red.txt) · [綠，2 項](logs/area-green.txt) |
| Pie | `pie_chart.rs`、`radial.rs`。由十二點鐘順時針依權重分配扇形，用水平弦與兩條半徑的交集決定填色範圍。大於半圈的扇形分成兩個凸區域。單一有效切片用一個實心圓。測試四個象限、完整圓、切片色、百分比及裝飾性色票。 | [紅](logs/pie-red.txt) · [綠，1 項](logs/pie-green.txt) |
| Donut | `donut_chart.rs`、`radial.rs`，移除舊 `slice_markers.rs`。以同一組扇區裁切 `Painter::ring`，保留指定線寬、透明中心及筆直的切片交界。單一有效切片只用一個 ring。中央保留使用者文字或總計，下方保留圖例。 | [紅](logs/donut-red.txt) · [綠，1 項](logs/donut-green.txt) |
| Scatter | `scatter_chart.rs`、`plot.rs`。有限座標映射到實際畫布的 X、Y 範圍，Y 值向上增加。等值維度置中。維持寬高、格線開關及點大小語意，原中型環形字元改以空心圓表達。單一維度的映射使用 f64 差值以容納相反的 f32 極值。 | [紅](logs/scatter-red.txt) · [綠，1 項](logs/scatter-green.txt) |

Pie 與 Donut 只給有限正數角度，其他項目仍列出原始值及 0%。總量用 f64 累加。自查時補測 0.1 + 0.2 的中央文字，修正為依輸入精度顯示的 `0.3`，並驗證完整捲出視窗的圓環不產生額外裁切命令。Area 紅燈測試開發時有一次測試本身的型別錯誤，修正後才記錄行為紅燈。[小數總量紅燈](logs/radial-refinement-red.txt) · [修正驗證](logs/radial-refinement-green.txt) · [初次測試編譯診斷](logs/area-test-compile.txt)

### 既有測試調整

- `fidelity_tests.rs` 將 `fidelity_pie_and_donut_use_each_slice_color_for_segments_and_legend_markers` 改為檢查文字圖例色票，切片顏色由新場景測試直接驗證。`fidelity_scatter_sizes_the_panel_and_toggles_row_guides` 繼續檢查 231 × 147 的實際 layout，格線改為計算場景中的水平線。
- `scatter_chart.rs` 的 `scatter_with_points`、原 `scatter_empty_shows_placeholder` 改驗證 Canvas 的資料摘要與無資料名稱。Donut 的 layout 測試保留圓環區與圖例兩個子項的約定。
- `mod.rs` 與 `crates/acme-ui/tests/source_guards.rs` 更新圖表清單。八張已繪製，十二張 stub 保留 `Placeholder:` 守衛。另外保留原有非圖表 QR code 的守衛。
- 新增六個 UI 測試（`vector_tests.rs`）與一個 Gallery 測試（`apps/acme-gallery/src/main.rs`）。原有 Gallery 的 Pie 圖例字形配色測試持續執行。既有的訊息與點擊行為 API 均未修改。

## Overlay Gallery 與 CPU 證據

Charts 頁保留已有的 Area、Pie，並加入 Donut、Scatter。headless 測試捲動真正的 Gallery 頁面，以對應 Canvas 的 layout 邊界檢查資料色是否進入可見場景，兩種模式共八個案例。[Gallery 紅燈](logs/gallery-red.txt) · [Gallery 綠燈](logs/gallery-green.txt)

| 實際畫面 | Windows 11 light | Windows 11 dark |
|---|---|---|
| Area | [light](evidence/area-light.png) | [dark](evidence/area-dark.png) |
| Pie | [light](evidence/pie-light.png) | [dark](evidence/pie-dark.png) |
| Donut | [light](evidence/donut-light.png) | [dark](evidence/donut-dark.png) |
| Scatter | [light](evidence/scatter-light.png) | [dark](evidence/scatter-dark.png) |

從根目錄執行 `python docs/team/roadmap-072/preview.py` 可重製。擷取程式使用 071 的 debug CPU 建置流程及本次的 `preview_driver.rs`。每張 PNG 都裁自 960 × 620、1× 縮放的 Gallery 畫面，八張合計 87,336 bytes。初版檢視後，Area、Scatter 的標題補上數值範圍。最終明暗八張皆已逐張檢視。[初版擷取](logs/previews.txt) · [最終擷取](logs/previews-final.txt)

作者視覺自評採專案量表。構圖 4/5（圓形圖及圖例置左，右側留白較多）、可讀性 5/5（標題、數字、圖例完整）、配色 4/5（資料標記清楚，格線偏淡）、細節與間距 5/5（中央文字、圖例與繪圖區對齊）、目的與識別 5/5（沿用 Gallery 主題與既有圖表樣式）。動態與互動對這四個靜態範例為 N/A。加權 90.59/100，檢視範圍內無重大視覺缺陷。獨立視覺審查仍待 lead 執行。

在上述機器對每張 Gallery Canvas、每種模式各建構 32 次 Scene，記錄 debug paint callback 的 p50/p95。此範圍只計產生命令，完整 frame 的版面、光柵化及 GPU 延遲未量測。

| Chart | Scene 命令數 | Light p50 / p95（µs） | Dark p50 / p95（µs） |
|---|---:|---:|---:|
| Area | 669 | 176 / 185 | 175 / 180 |
| Pie | 449 | 240 / 252 | 240 / 253 |
| Donut | 1,374 | 485 / 517 | 448 / 481 |
| Scatter | 11 | 4 / 4 | 4 / 5 |

圓環的逐列裁切使其命令數最高。徑向圖的掃描列數上限為 1,024。這組量測只涵蓋 Gallery 範例大小，未建立大資料量或高 DPI 的效能門檻。[量測紀錄](logs/previews-final.txt)

## 驗證結果

所有指定自動化 gates 均為 PASS。測試數包含 doctests，表內依各命令獨立統計，同一測試可能同時出現在 targeted 與 workspace gate。

| Gate | 結果 | 通過 / 失敗 / 忽略，或其他實測 |
|---|---|---|
| [UI all-features](logs/test-ui.txt) | PASS | 975 / 0 / 2 |
| [Widgets](logs/test-widgets.txt) | PASS | 225 / 0 / 0 |
| [Overlay Gallery（acme-ui-gallery）](logs/test-ui-gallery.txt) | PASS | 211 / 0 / 0 |
| [acme-gallery](logs/test-gallery.txt) | PASS | 47 / 0 / 1 |
| [Targeted Clippy](logs/clippy-targeted.txt) | PASS | 2 個修改套件，all-features、all-targets、`-D warnings`，exit 0 |
| [Workspace fmt](logs/fmt.txt) | PASS | exit 0 |
| [Workspace tests](logs/workspace-test.txt) | PASS | 2,360 / 0 / 14，54 個 suites |
| [Workspace Clippy](logs/workspace-clippy.txt) | PASS | all-targets、`-D warnings`，exit 0 |
| [Offline SDK consumer](logs/sdk-consumer.txt) | PASS | 24 / 0 / 0，4 個 suites。[Debug build](logs/sdk-consumer-build.txt) exit 0 |
| [CPU profile](logs/cpu.txt) | PASS | 3 / 3 checks，renderer tests 87 / 0 / 1 |

為保留 `examples/sdk-consumer/Cargo.lock` 這份既有本機檔案，將七份 Git 追蹤的 consumer 檔案逐一核對 SHA-256 並複製到 `target/roadmap-072-consumer/`。該副本的 `../../crates` 直接指向同一個工作樹。依 CI 先將根目錄的 `Cargo.lock` 複製到副本，再用 `--offline --target-dir target` 執行測試與建置。原有兩份鎖檔的 SHA-256 均與前置檢查相符。[Seed 紀錄](logs/sdk-consumer-seed.txt)

## 交接狀態

- 自動化 gate 無 BLOCKED 項目。Claude Opus 5.5 的獨立程式碼與視覺審查待執行。
- **NOT_RUN** — 手動繁體中文 IME、螢幕閱讀器、真實視窗及 GPU 渲染。
- 後續 ROADMAP 處理另外十二個 stub。這批只交付未提交的工作樹，未執行 commit、push 或 release build。

## Lead review (Claude Opus 5.5)

- **Accepted:** the four conversions, the single additive API (`AreaChartBuilder::show_grid`), and the guard that still covers 12 placeholder charts. Production code has no colour literals; the literals in the tests are caller-supplied slice colours.
- **Tradeoff recorded (P2 follow-up):** `charts/radial.rs` fills Pie sectors with horizontal scan-line `fill_rect` strips (one strip per logical row, up to 1024 rows). Donut sectors clip a full ring once per row. This works without changing `acme-core`, but it has two costs:
  - A chart emits roughly one draw command per row per sector (half), and for Donut a clip push and pop per row. On the GPU path that is many scissor changes.
  - The radial slice edges are stair-stepped (only row-height precision), not anti-aliased.

  Follow-up: add a convex polygon or triangle-fan fill primitive to the `Painter`/`Scene` contract (single-writer `acme-core` work), then move `radial.rs` and the Area fill onto it.
