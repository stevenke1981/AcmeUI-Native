# ROADMAP 073 — Scene 三角網格與向量圖表

2026-12-11。A–D 已實作。Claude Opus 5.5 lead review 已完成並接受，見文末〈Lead review〉。分支 `sdk/roadmap-073-mesh-primitive`，基底與測試時的 HEAD 均為 `f12ac369e38caa62f3a65c063dff10596fd2ca0d`。測試對象是該 SHA 上未提交的工作樹。

執行模式依任務指定為 Codex CLI 0.174、gpt-6.2-astra、reasoning high、ChatGPT plan login（OpenAI API credits exhausted）、single writer。Windows 11 Pro 22631，AMD Ryzen 9 3900X，Rust/Cargo 1.88.0，`x86_64-pc-windows-gnu`，Python 3.15.2，Pillow 13.0.0。沿用專案指定工具鏈、繁中報告及 072 的離屏 Gallery 流程。所需工具均已存在。

## 實作與相容性

| 任務 | 實作、檔案與公開介面 | 紅燈 → 綠燈 |
|---|---|---|
| A · Scene | `crates/acme-core/src/{scene,painter}.rs`。新增 `DrawCommand::Mesh { triangles: Vec<[Point<Logical>; 3]>, color: Color }` 與 `SceneError::InvalidMesh`，讓自訂後端能讀取命令並回報驗證錯誤。固定三點一組，自帶邏輯像素單位，省去索引表、越界索引與不完整的尾端三角形。代價是共用頂點會重複儲存。`Scene::validate` 驗證有限座標與每個命令最多 65,536 個三角形。`Point::new` 原本即會正規化非有限輸入。 | [缺少 mesh 介面](logs/a-red.txt) → [core 96 項通過](logs/a-green.txt) |
| A · Painter | 唯二新增的公開方法為 `fill_triangles` 與 `fill_convex_polygon`。頂點套用累積平移，依當前 clip 剔除，命令保留在原有 clip/layer 範圍。凸多邊形使用三角扇。共用私有描邊函式產生 butt cap、bevel join 與封閉接點。單段水平、垂直線沿用精確 quad。極長路徑分批以遵守上限。 | Offset、裁切、圖層、容量上限、離屏剔除和既有水平／垂直線斷言均通過。 |
| B · CPU | `crates/acme-render-cpu/src/{lib,mesh}.rs`。每個裁切後的像素列取八個垂直樣本，合併同一網格的水平區間，累加水平覆蓋長度後才呼叫既有 alpha 混色函式。重疊三角形和共邊只合成一次。沿用當前圖層緩衝區與既有 premultiplied 貢獻計算。無新增公開 API。 | [缺少 CPU 分派](logs/b-red.txt) → [六項像素測試](logs/b-green.txt)。最終另有一項全幀參照測試。[CPU gate](logs/test-cpu-final.txt) |
| C · wgpu | `crates/acme-render-wgpu/src/{batch,draws,mesh,lib}.rs`、`mesh.wgsl`、`renderer/{frame,state,init,recovery}.rs`。公開增加 `batch::BatchPipeline::Mesh`，讓 batch 檢視工具能辨識 mesh。mesh 頂點經分數像素裁切，GPU 將幾何寫入可重用的 4× MSAA 遮罩，resolve 後經既有 shader 將顏色畫到當前 surface 或圖層。遮罩大小依本幀可見網格的最大包圍範圍配置。無 mesh 的幀不建立遮罩。 | [缺少 GPU 分派](logs/c-red.txt) → [batch 測試](logs/c-green.txt)。首次 Vulkan 讀回在邊界像素多出 63 灰階，改為先裁切幾何後，兩種 adapter 均通過。[首次讀回](logs/c-offscreen.txt) · [最終對照](logs/mixed-pixel-parity.txt) |
| D · 圖表 | `crates/acme-ui/src/charts/{radial,area_chart}.rs`。Pie 每個扇區建立三角扇，Donut 每個扇區連接內外圓弧。Area 使用相鄰樣點到零軸的梯形，穿越零軸時在交點拆開，再畫一條連續趨勢線。LineChart 直接使用 Painter 的折線更新。沿用既有資料、版面、語意及主題顏色。無新增 widget 公開 API。 | [四項行為測試失敗](logs/d-behavior-red.txt) → [七項圖表測試通過](logs/d-behavior-green.txt)。過程中亦修正測試變數與 `Point<Logical>` 型別註記。 |

`DrawCommand` 保留 exhaustive，讓編譯器提示後端新增對應分支。此次新增的三個 enum variants 會影響下游 exhaustive match。遷移指南說明新分支、填色規則與描邊外觀。非凸形狀由呼叫端提供三角形。未新增套件依賴。[Migration M18](../../guides/MIGRATION.md#m18-solid-triangle-meshes-roadmap-073) · [Changelog](../../CHANGELOG.md)

回歸檔案包括 CPU 的 `tests/mesh.rs` 與 `tests/fixtures/mesh_parity.rs`、wgpu 的 `src/tests.rs` 與 `src/clip.rs` 測試輔助程式、UI 的 `charts/{vector_tests,contrast_tests,gauge,line_chart,sparkline}.rs` 及 `foundations/progress_ring.rs`、widgets 的 `src/painter_bridge.rs`、Overlay Gallery 的 `apps/acme-gallery/src/main.rs`。更新既有斷言以辨識新的墨色幾何。選單父項指示器的原測試只辨識 quad，修正後仍檢查指示器的位置、主題顏色與是否存在。[原斷言](logs/test-widgets.txt) · [回歸結果](logs/test-widgets-final.txt)

## 命令數與 Gallery

同一個 960 × 620、1×、Windows 11 主題的 Overlay Gallery，各圖表實際 Canvas 分別在淺／深色建構 32 次。命令數兩種模式相同。時間為淺色 debug paint callback 的 p50 / p95，單位 µs，不涵蓋 GPU、完整 frame 或展示時間。

| 場景 | 基底命令 | 073 命令 | 基底 p50 / p95 | 073 p50 / p95 |
|---|---:|---:|---:|---:|
| Pie，四個扇區 | 449 | 4 | 272 / 335 | 16 / 22 |
| Donut，三個扇區 | 1,374 | 3 | 769 / 818 | 28 / 29 |
| Line，五個樣點及標記 | 367 | 15 | 116 / 137 | 9 / 10 |
| Area，五個樣點 | 669 | 7 | 193 / 218 | 9 / 10 |
| 200 段折線，線寬 2，x 每段加 1，y 在 0 與 3 間交替 | 1,000 | 1 | 未量測 | 未量測 |

`python docs/team/roadmap-073/preview.py` 可重建預覽。驅動程式取實際捲動後的 CPU frame，並對相同 Canvas 計數。每個 mesh 在 wgpu 有遮罩繪製與合成兩次 draw，表中數字是 Scene 命令數。[基底紀錄](logs/baseline.txt) · [最終紀錄](logs/final-previews.txt) · [驅動程式](preview_driver.rs)

| 已檢視的預覽 | 淺色 | 深色 |
|---|---|---|
| Pie | [pie-light.png](evidence/pie-light.png) | [pie-dark.png](evidence/pie-dark.png) |
| Donut | [donut-light.png](evidence/donut-light.png) | [donut-dark.png](evidence/donut-dark.png) |
| Line | [line-light.png](evidence/line-light.png) | [line-dark.png](evidence/line-dark.png) |
| Area | [area-light.png](evidence/area-light.png) | [area-dark.png](evidence/area-dark.png) |

作者視覺自評 94/100。構圖 5/5（標題與圖面完整），可讀性 4/5（圖例可辨，字級較小），色彩 5/5（兩種模式的扇區與折線可辨），細節 5/5（折線與標記對齊，圓環保留中央數字），連續性 4/5（靜態採樣的折線與圓弧連續），參考一致性 5/5（保留原 Gallery 外觀與資料）。此次檢視發現的重大視覺缺陷為 0。Headless Gallery 測試檢查捲動後的 Area、Pie、Donut、Line、Scatter 在兩種模式的畫布內確實產生對應顏色的記號。[Gallery 測試](logs/test-ui-gallery-final.txt)

**修改的既有 golden 共 0 個。** 六張既有 CPU fixture 各 12,301 bytes，逐檔重新渲染並逐位元組比對一致：`solid_quads`、`rounded_bordered`、`nested_clips`、`nested_layers`、`overlapping_alpha`、`rgba_image`。新增兩幀 8 × 8 文字形式的像素參照及上述八張 PNG（共 88,782 bytes）。PPM、可執行檔及完整建置輸出僅存於 `target/`。[逐位元組比對](logs/legacy-byte-check.txt)

## 驗證

通過／失敗／忽略數包含 doctests，各列分開計算。

| Gate | 狀態 | 實測 |
|---|---|---|
| [acme-core](logs/test-core.txt) | PASS | 96 / 0 / 0 |
| [acme-render-cpu](logs/test-cpu-final.txt) | PASS | 94 / 0 / 1 |
| [acme-render-wgpu](logs/test-wgpu-final.txt) | PASS | 82 / 0 / 7 |
| [acme-widgets](logs/test-widgets-final.txt) | PASS | 225 / 0 / 0 |
| [acme-ui all-features](logs/test-ui.txt) | PASS | 976 / 0 / 2 |
| [Overlay Gallery · acme-ui-gallery](logs/test-ui-gallery-final.txt) | PASS | 211 / 0 / 0 |
| [acme-gallery](logs/test-gallery.txt) | PASS | 47 / 0 / 1 |
| [Targeted Clippy](logs/clippy-acceptance.txt) · [fmt](logs/fmt-acceptance.txt) | PASS | 7 個套件、all-features、all-targets、`-D warnings`；全 workspace 格式檢查 exit 0 |
| [Workspace tests](logs/workspace-test-final.txt) | PASS | 2,371 / 0 / 15，55 個 suites |
| [Workspace Clippy](logs/workspace-clippy-final.txt) | PASS | all-targets、`-D warnings`，exit 0 |
| [Offline SDK consumer](logs/sdk-consumer.txt) · [debug build](logs/sdk-consumer-build.txt) | PASS | 24 / 0 / 0，4 個 suites，建置 exit 0 |
| [CPU profile](logs/cpu-profile.txt) | PASS | 3 / 3，fmt、tests、Clippy |
| [GPU ignored](logs/gpu-ignored.txt) | PASS | 7 / 0 / 0。NVIDIA GeForce RTX 3060／Vulkan 與 Microsoft Basic Render Driver／DX12 WARP 均完成 mesh 離屏讀回 |

CPU 與 GPU 對同一組兩幀共 128 個像素逐一比對。第一幀含相反 winding 的重疊三角形、分數裁切、圖層與覆蓋 quad。第二幀含雙三角半透明方形、image、glyph 及另一個尺寸的前景 mesh。CPU 比對精確 RGB。每台 adapter 的 RGBA 容差為 2，第一幀唯一面積為 1/8 像素的裁切尖端容差為 17（4× MSAA 量化及 0.5 圖層透明度）。[像素紀錄](logs/mixed-pixel-parity.txt)

## 交接

- SDK consumer 既有本機鎖檔受保護。將七份 Git 追蹤的 consumer 檔案以 SHA-256 核對後複製至 `target/roadmap-073-consumer/`，其相對路徑依賴仍指向當前工作樹。只在副本以工作區鎖檔作種子，再照 CI 跑離線測試及 debug build。[Seed 紀錄](logs/sdk-consumer-seed.txt)
- 初次 Gallery 測試的隔離 runner 設為 MSVC，GNU host 未採用。既有高對比測試將原位元組寫回 Git 忽略的 `apps/acme-gallery/acme-gallery-theme.conf`，更新了時間戳記。已移除這段多餘的寫回，因為測試模式本來就會略過主題儲存。最終以一般 Cargo 指令重驗。具名的既有未追蹤文件、073 brief 和原有鎖檔均保留。
- 手動繁中 IME、螢幕閱讀器、真實 Gallery 視窗及人工 GPU 視覺檢查均為 **NOT_RUN**。實體 Intel／AMD GPU 及 Linux Mesa 亦為 **NOT_RUN**。自動化 GPU gate 包含既有隱藏視窗測試。
- 自動化 gate 無 BLOCKED。Claude Opus 5.5 程式碼審查已完成（見〈Lead review〉），視覺審查仍只依作者 PNG 自評。完整 frame 延遲及各 GPU 的實際呈現效能未量測。
- 交付為未提交工作樹。沒有 commit、push、release build、Cargo manifest 或受版控鎖檔變更。建置與測試暫存留在 `target/`。

## Lead review

2026-12-14，Claude Opus 5.5 審查 `scene.rs`、`painter.rs`、CPU `mesh.rs`、wgpu `mesh.rs`／`mesh.wgsl`、`batch.rs` 與 `renderer/frame.rs`。結論：接受，無阻擋合併的問題。圖表（`charts/`）與測試檔未納入本次審查，依作者的測試與 Gallery 證據。

- P3：`stroke_path` 在超過 65,532 個三角形時切成多個 mesh。切點的 join 屬於兩個 mesh，半透明顏色在該處會合成兩次。一般圖表遠低於此上限。
- P3：wgpu 遮罩在本幀最大 mesh 範圍改變時就重建。範圍逐幀變動時會反覆配置，建議改為只增不減。
