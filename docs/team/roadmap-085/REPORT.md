# ROADMAP 085 — Allocation budgets as the benchmark CI gate (checklist B6)

2026-12-14。基底 `master` @ `438a0c6`，分支 `sdk/roadmap-085-alloc-budgets`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

B6 要求替 benchmark 加上 CI 門檻，只擋回歸，不設 FPS 目標。原本 `docs/guides/BENCHMARKS.md` 認為 hosted runner 的時間雜訊太大，所以 CI 不做任何門檻。

ROADMAP 083 加入每次呼叫的配置量之後，情況改變：配置量在每個 sample 都相同，不受機器負載影響。這次比對 master `438a0c6` 在 Linux CI 的 quick 結果和 Windows 的 release 完整結果，除了兩個使用主機字型的文字情境，其餘 21 個情境的配置次數與 bytes 完全相同。

## 決策

- **門檻用配置量，不用時間。** 驗收條件原本建議用「同機中位數比值」，但 CI 每次可能分到不同的 runner，沒有「同機」可言，時間門檻不是隨機失敗就是寬到擋不住任何東西。配置量是確定值，可以跨機器比較。這個取捨寫在 BENCHMARKS.md。
- **寬容度 10%，向上取整；baseline 為 0 的維持 0。** 0 配置的情境（CPU 繪製、B4 的 layer）只要開始配置就失敗。
- **每個情境都要有預算。** 少了預算、或預算對不到任何情境，都算失敗，所以新增情境時必須決定它的預算。
- **主機字型的兩個情境不設門檻**（`text/shape_prepare_4_strings`、`text/atlas_pressure_multipage`），並寫明原因：Windows 每次呼叫 1,202 次配置，Linux CI 是 11,636 次。
- 預算寫在 Rust 常數表（`apps/benchmark/src/budget.rs`），不另外做設定檔。這個 crate 沒有 serde，改預算也會出現在 PR diff 裡讓審查者看到。

## 變更

- `apps/benchmark/src/budget.rs`：`BUDGETS` 表、`limit()`、`check()`（結果分為 Within、Over、NotGated、Unbudgeted、Stale）、`print()`，並附單元測試。
- `--check-budgets` 參數：印出預算表，有失敗時以非零狀態退出；用 debug build 執行時會先警告。
- `.github/workflows/cpu-renderer.yml`：release quick 執行加上 `--check-budgets`，步驟名稱改為「timings not gated」。
- `apps/benchmark/tests/quick_suite.rs`：端到端測試加上 `--check-budgets`，並確認輸出 `allocation budgets: PASS`，所以三個作業系統的 `cargo test` 都會檢查門檻。
- 文件：BENCHMARKS.md（新增 Allocation budgets 一節、改寫門檻說明、Adding a case 第 4 步、changelog v5）、STATUS、CHANGELOG、todos、ROADMAP。

## 驗證

| Gate | 狀態 |
|---|---|
| `cargo run --release -p acme-benchmark -- --quick --check-budgets`（Windows） | PASS，21 個情境通過、2 個不設門檻，exit 0 |
| 同一指令的 debug build | PASS（配置量與 release 相同） |
| Mutation：`LayerPool::take` 每次都重新配置（等於撤銷 ROADMAP 084） | 3 個 layer 情境 OVER（1–3 次配置，3.3–10 MB），exit 1；已還原 |
| 單元測試 | 上限計算、剛好在上限、超過上限（次數和 bytes 分開檢查）、0 不容許配置、檢查最差的一次呼叫、缺少與過期的預算、不設門檻的情境、名稱不重複 |
| `cargo test --locked -p acme-benchmark` | 47 個單元測試 + 2 個整合測試通過 |
| `cargo clippy --locked -p acme-benchmark --all-targets -D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- 配置量反映的是工作量，不是時間。配置量不變但變慢的改動擋不住，仍然要在同一台機器上比較中位數。
- macOS 上的配置量由 CI 的 `quick_suite` 測試驗證（debug build），本機沒有 macOS。
