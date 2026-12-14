# ROADMAP 095 — Linux AT-SPI adapter

2026-12-14。基底 `master` @ `ea83e78`，分支 `sdk/roadmap-095-linux-atspi`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 092 為了避開 zbus 依賴，把 `accesskit_winit` 設成 `default-features = false`，因此 Linux 上只有 AccessKit 的 no-op adapter，Orca 看到的是空視窗（todos 092）。

## 變更

- `Cargo.toml`：
  - `accesskit_winit` 加上 `accesskit_unix` 和 `async-io` 兩個 feature。仍然不開 default features，所以 `winit/x11` 和 `winit/wayland` 依然由 workspace 決定。
  - `accesskit_unix` 是 `accesskit_winit` 只在 Linux 和 BSD target 上的依賴。Windows 和 macOS 的依賴樹不變：`cargo tree -i accesskit_unix` 在 Windows 上顯示 nothing to print。
  - `resolver = "2"` 改成 `"3"`。差別只在 lock 時優先選擇支援 `rust-version` 的版本，feature 的合併方式不變。
- `Cargo.lock`：新增 zbus、atspi、async-io 系列共 47 個 crate。`uuid` 1.29.3 需要 Rust 1.89，改由 resolver 選了 1.26.1。
- ADR 0008 已更新 Linux 的段落，並把 Orca 加進人工驗收清單。

程式碼沒有改。`acme-platform` 原本就經由 `accesskit_winit::Adapter` 建立 adapter，在 Linux 上換成真正的 AT-SPI 實作即可。

## 驗證

| Gate | 狀態 |
|---|---|
| `cargo check --target x86_64-unknown-linux-gnu -p acme-platform -p acme-gallery -p acme-ui-gallery` | PASS（Rust 1.88） |
| Linux target 的 Clippy `-D warnings`（上述 3 個 package，`--all-targets`） | PASS |
| `cargo tree --target x86_64-unknown-linux-gnu -i accesskit_unix` | `accesskit_unix` → `accesskit_winit` → `acme-platform` |
| `cargo update --workspace --dry-run`（resolver 3） | 0 個 package 變動，lockfile 都相容 1.88 |
| Windows：`cargo check --workspace --all-targets` 和 `cargo test -p acme-platform` | PASS（83 passed） |
| CI ubuntu job | 在 Linux 上實際編譯並測試，結果見 PR |
| Linux 真實視窗加 Orca | `NOT_RUN`：這台建置機沒有 Linux 桌面，也沒有 WSL 發行版 |

## 給人工驗收的步驟（E1）

1. 在有 GNOME 或 KDE 的 Linux 上啟動 `at-spi2` bus（桌面環境通常會自動啟動），並開啟 Orca。
2. 執行 `cargo run -p acme-gallery` 或 `cargo run -p acme-ui-gallery`。
3. 用 Orca 的 Tab 和方向鍵瀏覽，確認按鈕和文字的名稱都會念出來，再按 Enter 觸發按鈕。
