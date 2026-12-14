# ROADMAP 080 — Chart builder contract tests (checklist E5)

2026-12-14。基底 `master` @ `faec88f`，分支 `sdk/roadmap-080-chart-builder-tests`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

E5 要求為 overlay／layout／chart 的 builder 補 `#[cfg(test)]`：不得依賴字型或 GPU，並涵蓋 builder 預設值、child 數量與 key 穩定性。overlay 與 layout 已在 ROADMAP 042–054 補齊（`menu_keyboard` 有 `menu_keyboard_tests.rs`，`menu_panel` 由 ContextMenu／DropdownMenu 測試涵蓋，`layout/mod.rs` 只有 re-export），只剩 charts：20 個 chart 模組裡有 14 個沒有測試，包括 12 個 placeholder。

## 變更

新增 `crates/acme-ui/src/charts/builder_tests.rs`，只建立 widget tree 並呼叫 `to_layout`，不排版文字、不計算 layout、不繪製：

- `painted_chart_builders_keep_documented_defaults`：8 個繪圖 builder 的公開預設值。
- `canvas_charts_are_keyed_fixed_size_leaves`：Bar、Line、Area、Gauge、Scatter、Sparkline 都是單一 key 的 Canvas，有尺寸、有無障礙標籤、沒有點擊訊息，layout 為 `Leaf` 且尺寸為 `Px`。
- `canvas_charts_follow_size_setters`：尺寸 setter 反映到 Canvas。
- `pie_is_a_column_of_plot_and_legend`、`donut_stacks_the_center_label_over_the_ring`：Column／Stack 結構、widget 與 layout 的 child 數量，legend 每個 slice 一列（含權重為 0 的 slice），每列兩個 label。
- `empty_charts_still_build_their_keyed_structure`：沒有資料時結構與 key 不變。
- `chart_keys_are_stable_unique_and_derived_from_the_id`、`chart_keys_do_not_depend_on_data`：同 id 兩次建構 key 相同、key 不重複、都以 id 為前綴、換 id 後 key 跟著換、資料量不影響 key。
- `placeholder_charts_render_a_keyless_card_with_only_the_title`：12 個 placeholder 都是只含標題 Label 的 Card，沒有 key。

只新增測試，沒有改動任何公開 API 或行為。

## 驗證

| Gate | 狀態 |
|---|---|
| `cargo test --locked -p acme-ui --features charts --lib charts::builder_tests` | 9/0/0 |
| Mutation：legend key 改成固定字串、Gauge 預設尺寸 120→100 | 6/9 失敗，已還原 |
| `cargo test --locked -p acme-ui --all-features` | lib 978/0/0，其餘 suite 全過 |
| `cargo test --locked -p acme-ui --no-default-features --features charts --lib charts::` | 38/0/0 |
| `cargo clippy --locked --workspace --all-targets -D warnings`、`-p acme-ui --all-features` | PASS |
| `cargo fmt --all -- --check` | PASS |

## 記錄但未變更

placeholder chart 只接受標題、不接受 id，因此沒有 key，retained identity 只靠位置。改變簽章會破壞相容性，等這些 chart 真正實作時再處理。
