# AcmeUI Native

**以 Rust 撰寫的宣告式桌面 UI 執行環境，用 wgpu 繪製，並有 CPU 後備渲染。**

> **語言：** [English](README.md) · **繁體中文** · [日本語](README-ja.md)

![AcmeUI Native 宣告式 UI 與渲染管線概念插畫](docs/assets/acmeui-native-hero.webp)

*概念插畫，不是實際截圖。*

AcmeUI Native 是獨立的 Rust 桌面 UI 執行環境。你用有型別的 Widget 樹描述
介面，執行環境用 Taffy 排版、用 cosmic-text 處理文字，再以 wgpu（DirectX 12、
Vulkan 或 Metal）或軟體渲染器繪製。它不依賴 GPUI。

**狀態：0.3.0 預發行版。** 次版本之間 API 仍可能變動。目前尚未建立 tag，也沒有
發布到 crates.io，請用路徑或 git revision 引用。部分功能只有自動化測試，詳見
[專案狀態](#專案狀態)。

---

## 功能

- **宣告式 Widget 樹**：`column`、`row`、`card`、`label`、`button` 等 Builder
  產生 `WidgetNode<M>` 樹；保留樹依 key 在每一幀之間維持 Widget 身分。
- **訊息驅動事件**：Widget 送出應用程式自訂的訊息型別，狀態全部由應用程式管理。
- **Flexbox 排版**：使用 Taffy。
- **兩種渲染器**：預設為 wgpu。GPU 無法啟動或復原，或你指定使用時，改由
  `acmeui-render-cpu` 搭配 `softbuffer` 繪製。
- **中日韓文字與表情符號**：cosmic-text 塑形加字形圖集。
- **文字編輯**：以字元為單位的游標、選取、剪貼簿、復原／重做、IME 預編輯／提交。
- **語意化設計 Token**：淺色、深色、高對比主題，Widget 內不寫死顏色。
- **無障礙**：透過 AccessKit，內建 Windows UI Automation、macOS NSAccessibility
  與 Linux AT-SPI adapter。
- **動畫**：補間、緩動、延遲、來回播放與迴圈。
- **元件庫** `acmeui-ui`：八個 feature 家族共 204 個元件模組，參考 shadcn/ui、
  Material UI 與 Ant Design 的設計。

## 快速開始

### 需求

- Rust **1.88** 以上（edition 2024），`rust-toolchain.toml` 固定為 1.88.0。
- Windows 10/11、macOS 或 Linux。
- GPU 渲染需要 wgpu 後端（DirectX 12、Vulkan 或 Metal）；沒有時改用 CPU 渲染器。

### 執行 Gallery

```powershell
# 執行環境、輸入、無障礙與資料元件展示（workspace 預設成員）
cargo run -p acme-gallery

# acmeui-ui 元件展示
cargo run -p acme-ui-gallery
```

| 應用程式 | 套件 | 用途 |
|----------|------|------|
| `apps/gallery` | `acme-gallery` | 八個分類的展示：渲染、文字與 IME、主題、Tree／Table／DataGrid／VirtualList、無障礙、截圖模式 |
| `apps/acme-gallery` | `acme-ui-gallery` | `acmeui-ui` 元件展示 |
| `apps/playground` | `playground` | 小型實驗沙盒 |
| `apps/benchmark` | `benchmark` | 無視窗的排版、調和與幀建置基準測試 |
| `examples/sdk-consumer` | `acme-sdk-consumer` | 只使用公開 API 的獨立應用程式，模擬外部專案的用法 |

![AcmeUI Native Gallery 顯示繁體中文、表情符號、主題控制與 DPI 內容](docs/gallery-smoke.png)

*取自 `acme-gallery` 實際畫面。*

### 選擇渲染器

`ACME_RENDER_BACKEND` 可設為 `auto`（預設）、`gpu` 或 `cpu`。

```powershell
# Windows PowerShell
$env:ACME_RENDER_BACKEND = "cpu"
cargo run -p acme-gallery
Remove-Item Env:ACME_RENDER_BACKEND
```

```bash
# macOS / Linux
ACME_RENDER_BACKEND=cpu cargo run -p acme-gallery
```

CPU 渲染器可以繪製矩形、圓角邊框、圖片、裁剪、字形與透明圖層，抗鋸齒與速度
和 wgpu 不同。詳見 [CPU 渲染器計畫](docs/plans/P1-cpu-renderer.md)。

---

## 使用 SDK

完整說明在 [SDK_GUIDE.md](docs/guides/SDK_GUIDE.md)；可編譯的完整應用程式在
[`examples/sdk-consumer`](examples/sdk-consumer)。

### 1. 加入相依套件

放在同一層目錄時：

```toml
[dependencies]
acmeui-platform = { path = "../AcmeUI-Native/crates/acme-platform" }
acmeui-ui = { path = "../AcmeUI-Native/crates/acme-ui" }
```

或固定 git revision：

```toml
[dependencies]
acmeui-ui = { git = "https://github.com/stevenke1981/AcmeUI-Native", rev = "<commit-sha>" }
```

`acmeui-ui` 預設啟用 `foundations`、`inputs`、`layout`、`overlay`。需要時再加入
`desktop`、`charts`、`mobile`、`browser`，或用 `full` 一次啟用全部八個。

### 2. 組合畫面

```rust
use acmeui_ui::prelude::*;

#[derive(Clone, Debug, PartialEq)]
enum AppMessage {
    Save,
    Cancel,
}

fn settings_view() -> WidgetNode<AppMessage> {
    let actions = row::<AppMessage>()
        .gap(8.0)
        .child(button("cancel", "取消").on_click(AppMessage::Cancel))
        .child(button("save", "儲存").primary().on_click(AppMessage::Save))
        .build();

    default_template::<AppMessage>("設定")
        .subtitle("讓工作區保持專注")
        .child(card::<AppMessage>().child(label("偏好設定")).build())
        .child(actions)
        .build()
}
```

每個元件的用法都一樣：建立 Builder，用鏈式方法設定，用 `on_click`、`on_select`
等事件方法綁定訊息，最後呼叫 `.build()` 取得 `WidgetNode<M>`。動態列表與互動
控制項請給明確的 key。

### 3. 處理訊息

Builder 不會修改應用程式狀態。在更新步驟比對訊息，再依新狀態產生新的樹：

```rust
match message {
    AppMessage::Save => state.save(),
    AppMessage::Cancel => state.close_settings(),
}
```

### 4. 從模板開始

```rust
let view = default_template::<AppMessage>("Dashboard");
let native = native_template::<AppMessage>("Dashboard"); // 依目前平台調整
let apple = apple_template::<AppMessage>("Dashboard");
let windows = windows11_template::<AppMessage>("Dashboard");
let ubuntu = ubuntu25_template::<AppMessage>("Dashboard");
```

每個模板都有 `.subtitle(...)`、`.child(...)`、`.build()`。模板只決定間距與層級，
顏色由主題提供。`native_theme(...)` 與 `native_button(...)` 會配合 Windows、
macOS、Linux、Android、iOS 或 Web 調整。詳見
[DEFAULT_TEMPLATE.md](docs/architecture/DEFAULT_TEMPLATE.md) 與
[NATIVE_ADAPTATION.md](docs/architecture/NATIVE_ADAPTATION.md)。

### 5. 使用主題

```rust
let theme = default_theme();
let dark = Theme::dark();
assert!(theme.validate().is_ok());
```

請透過 `ThemeColor` 與 `Theme` 的語意欄位取用顏色，淺色、深色與高對比模式才會
一致。

---

## 架構

```text
App → WidgetNode 樹 → 保留樹 → Taffy 排版 → Scene → wgpu 或 CPU 渲染器 → 視窗
```

套件名稱為 `acmeui-*`，資料夾維持 `acme-*` 的名稱。

| 套件 | 資料夾 | 角色 |
|------|--------|------|
| `acmeui-ui` | `crates/acme-ui` | 元件庫、模板、原生平台預設、prelude |
| `acmeui-widgets` | `crates/acme-widgets` | `WidgetNode`、Builder DSL、Overlay、視覺狀態、資料元件 |
| `acmeui-textinput` | `crates/acme-textinput` | 游標、選取、剪貼簿、IME、復原／重做 |
| `acmeui-layout` | `crates/acme-layout` | Taffy Flexbox 排版與文字量測 |
| `acmeui-text` | `crates/acme-text` | cosmic-text 塑形、字形圖集、中日韓與表情符號後備字型 |
| `acmeui-theme` | `crates/acme-theme` | 語意色彩 Token，淺色／深色／高對比 |
| `acmeui-style` | `crates/acme-style` | 樣式層 |
| `acmeui-animation` | `crates/acme-animation` | 補間、緩動、延遲、來回播放、迴圈 |
| `acmeui-render-wgpu` | `crates/acme-render-wgpu` | GPU Surface、批次繪製、裁剪堆疊、裝置遺失復原 |
| `acmeui-render-cpu` | `crates/acme-render-cpu` | 軟體光柵化與 `softbuffer` 顯示 |
| `acmeui-platform` | `crates/acme-platform` | winit 事件迴圈、`Application` trait、視窗、IME、無障礙 adapter、渲染器選擇 |
| `acmeui-accessibility` | `crates/acme-accessibility` | AccessKit 樹、焦點、動作路由 |
| `acmeui-core` | `crates/acme-core` | 樹、幾何、事件、`Scene`、`Painter`、點擊測試 |
| `acmeui-devtools` | `crates/acme-devtools` | Widget 檢查器、排版檢查器、幀指標 |

延伸閱讀：[ARCHITECTURE.md](docs/architecture/ARCHITECTURE.md) ·
[RENDERING_PIPELINE.md](docs/architecture/RENDERING_PIPELINE.md) ·
[API_DESIGN.md](docs/architecture/API_DESIGN.md) ·
[DESIGN_SYSTEM.md](docs/architecture/DESIGN_SYSTEM.md) ·
[ADR](docs/adr/)

### 元件庫

| 家族 | 模組數 | Feature | 預設 |
|------|--------|---------|------|
| `foundations` | 54 | `foundations` | ✅ |
| `inputs` | 38 | `inputs` | ✅ |
| `layout` | 24 | `layout` | ✅ |
| `overlay` | 15 | `overlay` | ✅ |
| `desktop` | 13 | `desktop` | — |
| `charts` | 20 | `charts` | — |
| `mobile` | 24 | `mobile` | — |
| `browser` | 16 | `browser` | — |
| **總計** | **204** | | |

數量是各家族 `mod.rs` 中公開的 `pub mod` 宣告。其中包含實驗性模組，因此不代表
已完成、具備無障礙或已通過視覺驗收的 Widget 數量。

---

## 專案狀態

| 領域 | 狀態 |
|------|------|
| 核心：樹、排版、渲染、文字、主題、動畫、Widget | ✅ 已實作，CI 測試通過 |
| CPU 渲染器與自動切換 | ✅ 已實作；無文字的像素黃金測試在 CI 執行 |
| 資料元件：Tree、Table、DataGrid、VirtualList | 🧪 實驗性，附 Gallery 展示 |
| `acmeui-ui` 元件 | 🧪 實驗性，各元件完成度不一 |
| 無障礙 | 🧪 平台 adapter 已接上，兩個 Gallery 皆已啟用；螢幕閱讀器（Narrator、NVDA、VoiceOver、Orca）驗收待完成 |
| 文字輸入與 IME | 🧪 只有自動化測試 |
| 繁體中文注音 IME | ⚠️ **尚未經人工驗證** |
| GPU 裝置遺失復原 | 🧪 狀態機與復原鉤子已測試；實際裝置遺失尚未人工驗證 |
| 截圖黃金測試 | 🧪 五張 Gallery 截圖在 CI 以 CPU 渲染器與內附拉丁字型比對；GPU 與系統字型文字未涵蓋 |
| 效能門檻 | 📋 尚未設定；CI 只檢查記憶體配置預算 |

CI 在 Windows、macOS、Ubuntu 上執行格式檢查、建置、clippy 與測試，另外檢查
SDK consumer、跨平台目標建置、打包與相依套件稽核。

完整清單：[STATUS.md](docs/status/STATUS.md) · 人工檢查清單：
[MANUAL_VALIDATION.md](docs/guides/MANUAL_VALIDATION.md) · 變更紀錄：
[CHANGELOG.md](docs/CHANGELOG.md) · 升級指南：
[MIGRATION.md](docs/guides/MIGRATION.md)

---

## 開發

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 只用 CPU 的驗證設定，作為變更的佐證
python scripts/verify_sdk.py --profile cpu

# 外部 consumer 有自己的 workspace
cd examples/sdk-consumer
cargo test
```

修改公開 struct 可能讓 `examples/sdk-consumer` 無法編譯，請記錄在
[MIGRATION.md](docs/guides/MIGRATION.md)。發行步驟見
[RELEASE.md](docs/guides/RELEASE.md)。

### 儲存庫結構

```text
AcmeUI-Native/
├── crates/              # 14 個函式庫 crate（acmeui-*）
├── apps/                # gallery、acme-gallery、playground、benchmark
├── examples/            # sdk-consumer：獨立的外部應用程式
├── docs/
│   ├── architecture/    # 架構、渲染、API 與設計系統
│   ├── adr/             # 架構決策紀錄
│   ├── guides/          # SDK、文字與 IME、升級、發行、人工驗證
│   ├── specs/           # spec.md 與 plan.md
│   └── status/          # STATUS.md 與 todos.md
├── scripts/             # 驗證與打包腳本
└── AGENTS.md            # 給 coding agent 的規則
```

### 規則

- 不使用 GPUI。
- Widget 內不寫死主題顏色。
- 文字游標使用字元位移，不使用位元組位移。
- 公開 API 不暴露平台專屬型別。
- 未經人工驗證，不宣稱支援繁體中文 IME。
- `cargo clean` 不是例行修復手段。

Coding agent 請先閱讀 [AGENTS.md](AGENTS.md) 與
[docs/agent-team/WORKFLOW.md](docs/agent-team/WORKFLOW.md)。

---

## 授權

可任選 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 授權。
