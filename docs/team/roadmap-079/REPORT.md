# ROADMAP 079 — Gallery screenshot goldens in CI (checklist E6)

2026-12-14。基底 `master` @ `b3dcbb2`，分支 `sdk/roadmap-079-gallery-goldens`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

CPU 渲染器已有不含文字的 pixel golden（`crates/acme-render-cpu/tests/golden.rs`），但 Gallery 與文字截圖沒有進 CI。原因是文字只能用系統字型，各 OS 與 CI 映像的字型不同。E6 的驗收條件：固定解析度與字型檔（或明確標示字型依賴），在 CI 產生並比對；跨平台無法收斂時，就只在單一 OS 上跑並寫明範圍。

## 變更

- `acme_text::FontSystem::with_fonts(fonts)`：只載入給定的字型資料，不讀主機字型。通用字族（`sans-serif`、`serif`、`monospace`、`cursive`、`fantasy`）都對應第一個載入的字族，locale 固定為 `en-US`。
- `FontSystem::shape`：字型資料庫沒有任何 face 時回傳空排版。原本 cosmic-text 會 panic（`no default font found`），沒裝字型的主機也會遇到。
- `apps/acme-gallery/src/screenshot_golden_tests.rs`：以 CPU 渲染器在 1100×700、scale 1.0 畫出五個 Gallery 畫面，和 `apps/acme-gallery/tests/golden/*.png` 比對，每通道容差 2、允許 0 個像素超出：
  - `design_system_dark`：Design System，深色
  - `foundations_light`：Foundations
  - `charts_light`：Charts 頁頂
  - `charts_meshes_light`：Charts 捲動 900px，涵蓋 Pie、Area、Donut 三角網格
  - `mobile_start_light`：預設起始頁 Mobile
- 字型：`apps/acme-gallery/tests/fonts/NotoSans-Regular.ttf`，未修改，取自 `cosmic-text` 0.14.2，SIL OFL 1.1，全文在同目錄 `NotoSans-OFL.txt`。Gallery 為 `publish = false`，字型不會進任何 crate。
- 防呆：每個畫面須有 200 個以上 glyph；去掉文字命令重畫一次，文字須改變 2,000 個以上像素；與角落顏色不同的像素須超過 5%。
- 不符時寫出 `target/gallery-golden-actual/<name>.png` 與紅色差異遮罩 `<name>.diff.png`；CI 的 `rust` job 失敗時上傳此目錄為 artifact。
- 重新產生：`ACME_BLESS_GOLDEN=1 cargo test --locked -p acme-ui-gallery screenshot_golden`
- 文件：CHANGELOG、STATUS、todos、SDK_GUIDE、BENCHMARKS、LICENSES（字型與 fixture 來源）。

## 過程中發現的問題

第一版把第二幀交給新的 `CpuRenderer`。Gallery 的第二幀沿用第一幀已上傳的 glyph，本身不帶 atlas 上傳，所以畫面完全沒有文字；而當時唯一的防呆只看場景裡的 glyph 數，於是無字畫面被存成 golden。修正：兩幀送進同一個渲染器，並加上「去掉文字重畫」的像素防呆。用修正後的渲染比對舊 fixture，每頁有 8,897–22,638 個像素不符，證明比對確實抓得到缺字。

## 驗證

| Gate | 狀態 |
|---|---|
| RED：`with_fonts_never_loads_host_fonts` 在加空資料庫防護前 panic（`no default font found`） | 已觀察 |
| `cargo test -p acme-ui-gallery`（Windows） | 218/0/0，含 3 個新測試 |
| `cargo test -p acme-text`（Windows） | 47 + 6 + 4 通過 |
| `cargo fmt --all -- --check`；`cargo clippy -p acme-text -p acme-ui-gallery --all-targets -D warnings` | PASS |
| PR #103 CI（`7579f1c`）：`rust` job 在 windows-latest、macos-latest（ARM64）、ubuntu-latest | 10/10 PASS；三個 job 的 log 都有 `screenshot_golden_gallery_pages_match_fixtures ... ok`。Windows 產生的 fixture 在三個平台都是 0 個像素超出容差，不必限定單一 OS |

## 範圍限制

- CJK 與 emoji：Noto Sans 沒有這些字，畫成缺字方框，各平台一致；真實系統字型下的樣子不在範圍內，仍需人工確認。
- 只涵蓋 CPU 渲染器；wgpu 截圖 golden 未做。
- 只有 scale 1.0 與上列五個畫面。
