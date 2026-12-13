# ROADMAP 078 — Remove the cargo audit exceptions (checklist D3, issue #3)

2026-12-14。基底 `master` @ `4dbf0de`，分支 `sdk/roadmap-078-audit-exceptions`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

CI 的 `audit` job 以 `--ignore RUSTSEC-2026-0194 --ignore RUSTSEC-2026-0195` 通過。兩個 advisory 都來自 `wayland-scanner 0.31.10` 鎖定的 `quick-xml ^0.39`。[issue #3](https://github.com/stevenke1981/AcmeUI-Native/issues/3) 的退出條件是：改用第一個與 Wayland 0.31 相容、且使用 `quick-xml >= 0.41` 的已發布 `wayland-scanner`，移除兩個例外，並確認各平台檢查仍正常。

## 變更

- `cargo update -p wayland-scanner --precise 0.31.11`：`wayland-scanner` 0.31.10 → 0.31.11，`quick-xml` 0.39.4 → 0.41.0。只改 `Cargo.lock`，Cargo manifest 不變，其他 95 個可升級依賴維持原版本。
- `.github/workflows/ci.yml`：`cargo audit` 不再帶任何 `--ignore`。
- `docs/guides/RELEASE.md` G16、`docs/status/todos.md` 同步更新。

## 驗證

| Gate | 狀態 |
|---|---|
| `cargo check --locked --workspace`（Windows） | PASS。Windows 不編譯 Wayland，只證明 lockfile 一致 |
| `cargo audit`（無例外） | 本機未安裝 cargo-audit，以本 PR 的 CI `audit` job 為準 |
| Ubuntu 建置與測試（實際編譯 `wayland-scanner` 0.31.11）、Android／iOS／Web 檢查 | 以本 PR 的 CI 為準 |

CI 全綠後即可關閉 issue #3。
