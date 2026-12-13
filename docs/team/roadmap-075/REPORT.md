# ROADMAP 075 — Full fmt and Clippy CI gates; stale todo reconciliation

2026-12-14。基底 `master` @ `c03b71c`（PR #98 合併後），分支 `sdk/roadmap-075-full-lint-gate`。執行模式：Claude Opus 5.5 單一寫入者。

## 變更

| 項目 | 內容 |
|---|---|
| D4（2026-11-10 checklist） | `.github/workflows/ci.yml` 的 `rust` job 不再只檢查變更檔：改為 `cargo fmt --all -- --check`、`cargo clippy --locked --workspace --all-targets -- -D warnings` 與 `cargo clippy --locked -p acme-ui --all-targets --all-features -- -D warnings`，三個作業系統都會執行。`scripts/check_changed_{rustfmt,clippy}.py` 保留供本機使用，CI 不再呼叫。`docs/guides/RELEASE.md` 的 G2、G6 同步更新。 |
| 過期待辦 | ROADMAP 068 的 P2「Pie/Donut 每個色塊匯出一個 `■` Label」已在 ROADMAP 070 以 `Label::decorative` 解決（`charts/radial.rs` 的色塊為 `.decorative()`；070 報告有跨 crate 匯出測試）。068 的「SDK consumer 21/1」自 070 起為 24/0/0。兩項改為已完成並註明來源。 |
| C4 不處理 | DatePicker 加上含年月的 payload 需要在全公開欄位的 `DatePickerBuilder` 新增欄位，會破壞 struct literal，且 host 本來就持有年月狀態，`on_select_day` 已足以組出完整日期。留待主人決定是否值得一次破壞性變更。 |

## 驗證

| Gate | 狀態 |
|---|---|
| [`cargo fmt --all -- --check`](logs/fmt.txt) | PASS，exit 0 |
| [Workspace Clippy `-D warnings`](logs/clippy-workspace.txt) | PASS，exit 0 |
| [`acme-ui` all-features Clippy `-D warnings`](logs/clippy-ui-all-features.txt) | PASS，exit 0 |
| macOS／Linux 上的全量 Clippy | 本機未跑，以本 PR 的 CI 為準 |

無程式碼變更，未跑測試。
