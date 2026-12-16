# AcmeUI Native

**Rust で書かれた宣言的デスクトップ UI ランタイム。wgpu で描画し、CPU レンダラーにフォールバックします。**

> **言語：** [English](README.md) · [繁體中文](README-zhtw.md) · **日本語**

![AcmeUI Native の宣言的 UI とレンダリングパイプラインのコンセプト図](docs/assets/acmeui-native-hero.webp)

*コンセプト図であり、実際のスクリーンショットではありません。*

AcmeUI Native は、デスクトップ UI のための独立した Rust ランタイムです。UI を
型付きウィジェットのツリーとして記述すると、ランタイムが Taffy でレイアウトし、
cosmic-text でテキストを整形し、wgpu（DirectX 12、Vulkan、Metal）または
ソフトウェアレンダラーで描画します。GPUI には依存しません。

**ステータス：0.3.0 プレリリース。** マイナーバージョン間で API が変わる可能性が
あります。タグはまだ作成されておらず、crates.io にも公開していません。パスまたは
git リビジョンで参照してください。一部の機能は自動テストのみで確認しています。
詳しくは [プロジェクトの状況](#プロジェクトの状況) を参照してください。

---

## 機能

- **宣言的ウィジェットツリー**：`column`、`row`、`card`、`label`、`button` などの
  ビルダーが `WidgetNode<M>` ツリーを生成します。保持ツリーがキーによってフレーム間で
  ウィジェットの同一性を維持します。
- **メッセージ駆動のイベント**：ウィジェットはアプリケーション独自のメッセージ型を
  送信し、状態はすべてアプリケーションが管理します。
- **Flexbox レイアウト**：Taffy を使用します。
- **2 種類のレンダラー**：既定は wgpu です。GPU が起動・復旧できない場合や指定した
  場合は、`acmeui-render-cpu` と `softbuffer` が描画を引き継ぎます。
- **CJK と絵文字のテキスト**：cosmic-text による整形とグリフアトラス。
- **テキスト編集**：文字単位のカーソル、選択、クリップボード、元に戻す／やり直し、
  IME のプリエディット／確定。
- **セマンティックなデザイントークン**：ライト、ダーク、ハイコントラストのテーマ。
  ウィジェット内に色を直接書きません。
- **アクセシビリティ**：AccessKit を使用し、Windows UI Automation、macOS
  NSAccessibility、Linux AT-SPI のアダプターを内蔵しています。
- **アニメーション**：トゥイーン、イージング、遅延、往復、ループ。
- **コンポーネントライブラリ** `acmeui-ui`：8 つの feature ファミリーに 204 の
  コンポーネントモジュールがあり、shadcn/ui、Material UI、Ant Design を参考にしています。

## クイックスタート

### 必要環境

- Rust **1.88** 以降（edition 2024）。`rust-toolchain.toml` で 1.88.0 に固定しています。
- Windows 10/11、macOS、または Linux。
- GPU 描画には wgpu のバックエンド（DirectX 12、Vulkan、Metal）が必要です。
  ない場合は CPU レンダラーを使用します。

### Gallery を実行する

```powershell
# ランタイム、入力、アクセシビリティ、データのデモ（ワークスペースの既定メンバー）
cargo run -p acme-gallery

# acmeui-ui コンポーネントのショーケース
cargo run -p acme-ui-gallery
```

| アプリ | パッケージ | 用途 |
|--------|------------|------|
| `apps/gallery` | `acme-gallery` | 8 カテゴリのデモ：描画、テキストと IME、テーマ、Tree／Table／DataGrid／VirtualList、アクセシビリティ、スクリーンショットモード |
| `apps/acme-gallery` | `acme-ui-gallery` | `acmeui-ui` コンポーネントのショーケース |
| `apps/playground` | `playground` | 実験用の小さなサンドボックス |
| `apps/benchmark` | `benchmark` | ウィンドウなしのレイアウト、差分調整、フレーム構築のベンチマーク |
| `examples/sdk-consumer` | `acme-sdk-consumer` | 公開 API だけを使う独立したアプリ。外部プロジェクトでの使い方を示します |

![繁体字中国語、絵文字、テーマ操作、DPI コンテンツを表示する AcmeUI Native Gallery](docs/gallery-smoke.png)

*`acme-gallery` の実際の画面です。*

### レンダラーを選ぶ

`ACME_RENDER_BACKEND` には `auto`（既定）、`gpu`、`cpu` を指定できます。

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

CPU レンダラーは矩形、角丸の枠線、画像、クリップ、グリフ、不透明度レイヤーを
描画します。アンチエイリアスと速度は wgpu とは異なります。
[CPU レンダラー計画](docs/plans/P1-cpu-renderer.md) を参照してください。

---

## SDK の使い方

詳しいガイドは [SDK_GUIDE.md](docs/guides/SDK_GUIDE.md) にあります。コンパイル
できる完全なアプリは [`examples/sdk-consumer`](examples/sdk-consumer) にあります。

### 1. 依存関係を追加する

同じ階層にチェックアウトした場合：

```toml
[dependencies]
acmeui-platform = { path = "../AcmeUI-Native/crates/acme-platform" }
acmeui-ui = { path = "../AcmeUI-Native/crates/acme-ui" }
```

または git リビジョンを固定します：

```toml
[dependencies]
acmeui-ui = { git = "https://github.com/stevenke1981/AcmeUI-Native", rev = "<commit-sha>" }
```

`acmeui-ui` は既定で `foundations`、`inputs`、`layout`、`overlay` を有効にします。
必要に応じて `desktop`、`charts`、`mobile`、`browser` を追加するか、`full` で
8 つすべてを有効にします。

### 2. 画面を組み立てる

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
        .child(button("cancel", "キャンセル").on_click(AppMessage::Cancel))
        .child(button("save", "保存").primary().on_click(AppMessage::Save))
        .build();

    default_template::<AppMessage>("設定")
        .subtitle("作業スペースを整理された状態に")
        .child(card::<AppMessage>().child(label("環境設定")).build())
        .child(actions)
        .build()
}
```

どのコンポーネントも手順は同じです。ビルダーを作り、メソッドチェーンで設定し、
`on_click` や `on_select` などのイベントメソッドでメッセージを結び付け、
`.build()` で `WidgetNode<M>` を得ます。動的なリストや操作できるコントロールには
明示的なキーを付けてください。

### 3. メッセージを処理する

ビルダーはアプリケーションの状態を変更しません。更新処理でメッセージを照合し、
新しい状態から新しいツリーを作ります：

```rust
match message {
    AppMessage::Save => state.save(),
    AppMessage::Cancel => state.close_settings(),
}
```

### 4. テンプレートから始める

```rust
let view = default_template::<AppMessage>("Dashboard");
let native = native_template::<AppMessage>("Dashboard"); // 現在のプラットフォームに合わせる
let apple = apple_template::<AppMessage>("Dashboard");
let windows = windows11_template::<AppMessage>("Dashboard");
let ubuntu = ubuntu25_template::<AppMessage>("Dashboard");
```

どのテンプレートにも `.subtitle(...)`、`.child(...)`、`.build()` があります。
テンプレートが決めるのは余白と階層だけで、色はテーマから取得します。
`native_theme(...)` と `native_button(...)` は Windows、macOS、Linux、Android、
iOS、Web に合わせて調整されます。
[DEFAULT_TEMPLATE.md](docs/architecture/DEFAULT_TEMPLATE.md) と
[NATIVE_ADAPTATION.md](docs/architecture/NATIVE_ADAPTATION.md) を参照してください。

### 5. テーマを使う

```rust
let theme = default_theme();
let dark = Theme::dark();
assert!(theme.validate().is_ok());
```

色は `ThemeColor` と `Theme` のセマンティックなフィールドから参照してください。
そうすることで、ライト、ダーク、ハイコントラストの各モードで一貫した表示になります。

---

## アーキテクチャ

```text
App → WidgetNode ツリー → 保持ツリー → Taffy レイアウト → Scene → wgpu または CPU レンダラー → ウィンドウ
```

パッケージ名は `acmeui-*` で、フォルダーは `acme-*` の名前のままです。

| パッケージ | フォルダー | 役割 |
|------------|------------|------|
| `acmeui-ui` | `crates/acme-ui` | コンポーネントライブラリ、テンプレート、ネイティブプリセット、prelude |
| `acmeui-widgets` | `crates/acme-widgets` | `WidgetNode`、ビルダー DSL、オーバーレイ、視覚状態、データウィジェット |
| `acmeui-textinput` | `crates/acme-textinput` | カーソル、選択、クリップボード、IME、元に戻す／やり直し |
| `acmeui-layout` | `crates/acme-layout` | Taffy による Flexbox レイアウトとテキスト計測 |
| `acmeui-text` | `crates/acme-text` | cosmic-text による整形、グリフアトラス、CJK と絵文字のフォールバック |
| `acmeui-theme` | `crates/acme-theme` | セマンティックカラートークン、ライト／ダーク／ハイコントラスト |
| `acmeui-style` | `crates/acme-style` | スタイル層 |
| `acmeui-animation` | `crates/acme-animation` | トゥイーン、イージング、遅延、往復、ループ |
| `acmeui-render-wgpu` | `crates/acme-render-wgpu` | GPU サーフェス、バッチ描画、クリップスタック、デバイスロストからの復旧 |
| `acmeui-render-cpu` | `crates/acme-render-cpu` | ソフトウェアラスタライザーと `softbuffer` による表示 |
| `acmeui-platform` | `crates/acme-platform` | winit イベントループ、`Application` トレイト、ウィンドウ、IME、アクセシビリティアダプター、レンダラー選択 |
| `acmeui-accessibility` | `crates/acme-accessibility` | AccessKit ツリー、フォーカス、アクションのルーティング |
| `acmeui-core` | `crates/acme-core` | ツリー、ジオメトリ、イベント、`Scene`、`Painter`、ヒットテスト |
| `acmeui-devtools` | `crates/acme-devtools` | ウィジェットインスペクター、レイアウトインスペクター、フレーム指標 |

詳細：[ARCHITECTURE.md](docs/architecture/ARCHITECTURE.md) ·
[RENDERING_PIPELINE.md](docs/architecture/RENDERING_PIPELINE.md) ·
[API_DESIGN.md](docs/architecture/API_DESIGN.md) ·
[DESIGN_SYSTEM.md](docs/architecture/DESIGN_SYSTEM.md) ·
[ADR](docs/adr/)

### コンポーネントライブラリ

| ファミリー | モジュール数 | Feature | 既定 |
|------------|--------------|---------|------|
| `foundations` | 54 | `foundations` | ✅ |
| `inputs` | 38 | `inputs` | ✅ |
| `layout` | 24 | `layout` | ✅ |
| `overlay` | 15 | `overlay` | ✅ |
| `desktop` | 13 | `desktop` | — |
| `charts` | 20 | `charts` | — |
| `mobile` | 24 | `mobile` | — |
| `browser` | 16 | `browser` | — |
| **合計** | **204** | | |

数は各ファミリーの `mod.rs` にある公開 `pub mod` 宣言を数えたものです。実験的な
モジュールも含むため、完成済み、アクセシビリティ対応済み、または目視確認済みの
ウィジェットの数ではありません。

---

## プロジェクトの状況

| 領域 | 状況 |
|------|------|
| コア：ツリー、レイアウト、描画、テキスト、テーマ、アニメーション、ウィジェット | ✅ 実装済み、CI でテスト |
| CPU レンダラーと自動フォールバック | ✅ 実装済み。テキストを含まないピクセルのゴールデンテストを CI で実行 |
| データウィジェット：Tree、Table、DataGrid、VirtualList | 🧪 実験的。Gallery にデモあり |
| `acmeui-ui` コンポーネント | 🧪 実験的。完成度はコンポーネントごとに異なる |
| アクセシビリティ | 🧪 プラットフォームアダプターは接続済みで、両方の Gallery で有効。スクリーンリーダー（Narrator、NVDA、VoiceOver、Orca）での受け入れ確認は未完了 |
| テキスト入力と IME | 🧪 自動テストのみ |
| 繁体字中国語の注音（Zhuyin）IME | ⚠️ **手動での検証は未実施** |
| GPU デバイスロストからの復旧 | 🧪 状態機械と復旧フックはテスト済み。実際のデバイスロストは手動で未検証 |
| スクリーンショットのゴールデンテスト | 🧪 Gallery の 5 枚を CI で CPU レンダラーと同梱のラテン文字フォントで比較。GPU とシステムフォントのテキストは対象外 |
| 性能のしきい値 | 📋 未設定。CI ではメモリ割り当ての上限のみ確認 |

CI は Windows、macOS、Ubuntu でフォーマット、ビルド、clippy、テストを実行し、
さらに SDK consumer、クロスターゲットのビルド、パッケージング、依存関係の監査を
確認します。

詳細な一覧：[STATUS.md](docs/status/STATUS.md) · 手動チェックリスト：
[MANUAL_VALIDATION.md](docs/guides/MANUAL_VALIDATION.md) · 変更履歴：
[CHANGELOG.md](docs/CHANGELOG.md) · 移行ガイド：
[MIGRATION.md](docs/guides/MIGRATION.md)

---

## 開発

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# CPU のみの検証プロファイル。変更の根拠として使用します
python scripts/verify_sdk.py --profile cpu

# 外部 consumer は独自のワークスペースを持ちます
cd examples/sdk-consumer
cargo test
```

公開 struct を変更すると `examples/sdk-consumer` が壊れることがあります。その場合は
[MIGRATION.md](docs/guides/MIGRATION.md) に記録してください。リリース手順は
[RELEASE.md](docs/guides/RELEASE.md) にあります。

### リポジトリ構成

```text
AcmeUI-Native/
├── crates/              # 14 のライブラリ crate（acmeui-*）
├── apps/                # gallery、acme-gallery、playground、benchmark
├── examples/            # sdk-consumer：独立した外部アプリ
├── docs/
│   ├── architecture/    # アーキテクチャ、描画、API、デザインシステム
│   ├── adr/             # アーキテクチャ決定記録
│   ├── guides/          # SDK、テキストと IME、移行、リリース、手動検証
│   ├── specs/           # spec.md と plan.md
│   └── status/          # STATUS.md と todos.md
├── scripts/             # 検証とパッケージングのスクリプト
└── AGENTS.md            # コーディングエージェント向けのルール
```

### ルール

- GPUI は使用しない。
- ウィジェット内にテーマの色を直接書かない。
- テキストカーソルはバイトではなく文字単位のオフセットを使う。
- 公開 API にプラットフォーム固有の型を出さない。
- 手動で検証するまで、繁体字中国語 IME の対応を謳わない。
- `cargo clean` を日常的な対処法にしない。

コーディングエージェントは、まず [AGENTS.md](AGENTS.md) と
[docs/agent-team/WORKFLOW.md](docs/agent-team/WORKFLOW.md) を読んでください。

---

## ライセンス

[MIT](LICENSE-MIT) または [Apache-2.0](LICENSE-APACHE) のいずれかを選択できます。
