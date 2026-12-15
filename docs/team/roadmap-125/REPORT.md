# ROADMAP 125 — 14 個 library crate 改名為 acmeui-*（D2）

2026-12-15。基底 `master` @ `daad433`，分支 `sdk/roadmap-125-acmeui-rename`。執行模式：Claude Opus 5.5 單一寫入者。依據：[owner 決定](../../status/owner-decisions-2026-12-15.md) D2。

## 變更

- **package 名稱**：14 個 library crate 全部加上 `acmeui-` 前綴。

  | 舊名稱 | 新名稱 |
  |---|---|
  | `acme-accessibility` | `acmeui-accessibility` |
  | `acme-animation` | `acmeui-animation` |
  | `acme-core` | `acmeui-core` |
  | `acme-devtools` | `acmeui-devtools` |
  | `acme-layout` | `acmeui-layout` |
  | `acme-platform` | `acmeui-platform` |
  | `acme-render-cpu` | `acmeui-render-cpu` |
  | `acme-render-wgpu` | `acmeui-render-wgpu` |
  | `acme-style` | `acmeui-style` |
  | `acme-text` | `acmeui-text` |
  | `acme-textinput` | `acmeui-textinput` |
  | `acme-theme` | `acmeui-theme` |
  | `acme-ui` | `acmeui-ui` |
  | `acme-widgets` | `acmeui-widgets` |

  - Rust 路徑跟著改，例如 `acme_core::` 變成 `acmeui_core::`。
  - `acme-ui` 依同一規則變成 `acmeui-ui`。
- **同步更新的地方**：
  - workspace 的依賴宣告、各 crate 的 `Cargo.toml`、`Cargo.lock`
  - CI workflow 的 `-p` 參數
  - `scripts/verify_sdk.py`、`scripts/check_package.py`
  - `examples/sdk-consumer`
  - README（英文、繁中）、`docs/guides`、`docs/architecture`、`.agents`、`skills`
- **刻意不改的地方**：
  - **目錄名稱**：維持 `crates/acme-*`。上百份報告和文件都用這些路徑連結，改了會全部失效。如果目錄也要一起改，可以單獨開一個 PR。
  - **應用程式**：`acme-ui-gallery`、`acme-gallery`、`acme-playground`、`acme-benchmark` 不在這 14 個 crate 內，名稱不變。
  - **歷史文件**：team 報告、CHANGELOG 既有條目、ROADMAP 既有列、`docs/status`、`docs/reports`、`docs/plans`、`docs/adr`，都保留舊名稱。
- **防回退測試**：Gallery 新增 `every_library_crate_is_named_acmeui`，檢查 workspace 裡的 14 個 library 依賴都叫 `acmeui-*`。
- **決定紀錄**：新增 `docs/status/owner-decisions-2026-12-15.md`，記錄這次所有 owner 決定和各項的進度。

## 驗證

| Gate | 狀態 |
|---|---|
| `cargo check --workspace --all-targets` | 沒有錯誤，也沒有警告 |
| `cargo test --workspace` | 2,555 passed，golden 截圖也通過 |
| acmeui-ui | `--features full` 1,034；`inputs` 476、`layout` 600、`foundations` 243、`overlay` 374；charts、desktop、mobile、browser 的 `cargo check` 都通過 |
| workspace Clippy、acmeui-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |
| `examples/sdk-consumer`（照 CI 的做法，用根目錄的 `Cargo.lock`） | 24 passed |
| `python scripts/verify_sdk.py --profile cpu` | PASS |
| `python scripts/check_package.py --allow-dirty` | 14 個 library 全部 PASS |
| 舊名稱掃描 | 非歷史檔案裡，只剩 README 目錄樹中的 `crates/acme-*` 目錄名稱 |
| Mutation | 把 workspace 的 `acmeui-theme` 改回 `acme-theme` 時，cargo 在讀 manifest 時就報錯，因為依賴名稱必須和 key 一致。這不是測試抓到的；Gallery 測試防的是 key 和數量 |
| 真實視窗（PowerShell .NET UIAutomation） | 改名後的 Gallery 能正常開啟，8 個頁面都能用 Invoke 切換，沒有 panic |

## 限制與注意事項

- **破壞性變更**：下游專案要把依賴改成 `acmeui-*`，並把 import 改成 `acmeui_*`。0.3.0 的 CHANGELOG 會寫遷移說明。
- **doc 警告**：`cargo doc` 有 43 個 unresolved link 警告，都是原本就有的連結問題，只是名稱跟著改了，不是改名造成的。CI 沒有跑 `cargo doc`。
