# ROADMAP 086 — Bounded text shape cache (checklist B3)

2026-12-14。基底 `master` @ `a0e661e`，分支 `sdk/roadmap-086-shape-cache`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 083 的量測顯示，50 個 label 的 column 在 layout 時要 shape 200 次（每個 label 4 次，Taffy 會用不同寬度量測），renderer 繪製前還要再 shape 50 次。每次 shape 都重建 cosmic-text `Buffer`、glyph vector 和 `HashSet`。即使 label 內容沒變，每幀仍要配置 100,680 次（含繪製是 125,831 次）。

B3 驗收條件：先量測每幀的 shape 次數與配置量，再用有上限的快取減少重複工作；測試必須證明字型樣式、寬度、wrap、DPI 改變後都不會讀到過期的 layout。

## 變更

新增 `crates/acme-text/src/shape_cache.rs`，`FontSystem::shape` 和 `measure` 都經過它：

- **Key**：文字、family、字級、行高、bold、italic、max width、wrap、scale。數值先經過和 shape 相同的正規化（無效字級改為 16、無效寬度改為 `None`），浮點數以 bit pattern 比較。
- **查詢不配置記憶體**：先以固定 key 的 SipHash 對借用的 key 算出 `u64` 雜湊，再和 entry 裡保存的完整 key 比對。雜湊碰撞時視為 miss，用新的 key 覆蓋。
- **上限**：最多 4,096 個 entry，估算記憶體約 8 MiB。超過任一上限時，丟掉最久沒用的 1/4，再逐一丟到兩個上限都符合。單一 layout 超過上限時不快取，直接回傳。
- **失效**：font database 在 `FontSystem` 建立後不會再改變；`set_default_family` 改變 family 時清空快取，設成相同的值則保留。
- **Diagnostics**：命中時還原該次 shape 使用的字型數，所以 `diagnostics()` 的結果和沒有快取時相同。
- **`measure`**：命中時直接讀快取裡的 layout，不複製 glyph；`shape` 命中時回傳複製的 layout。
- **公開 API**：只新增 `FontSystem::shape_cache_hits()`。`shape_calls()` 仍計算所有請求，兩者的差就是實際 shape 的次數。

## 驗證

| Gate | 狀態 |
|---|---|
| `cached_layouts_match_fresh_shaping` | 6 組隨機呼叫，每組加上各只改一個輸入的變體（文字、family、字級、行高、bold、italic、寬度、wrap、scale），共 66 組，隨機重複 900 次，期間每 97 次切換 default family。每次呼叫都和同一個實例「不經快取重新 shape」的結果逐欄位比對（含 raster glyph 與 diagnostics），使用主機字型 |
| `every_key_field_separates_entries`、`a_colliding_hash_is_a_miss_not_a_stale_hit` | 每個 key 欄位都會區分 entry；雜湊碰撞不會回傳別的 layout |
| `entry_limit_drops_least_recently_used`、`byte_limit_holds_and_oversized_layouts_are_not_kept` | LRU 淘汰、bytes 累計正確、過大的 layout 不保留 |
| `repeated_text_is_shaped_once`、`changing_the_default_family_drops_cached_layouts` | 命中次數、`measure` 共用 scale 1 的 entry、設成相同 family 不清空 |
| 13 個 mutation | 逐一讓 key 忽略 text、family、字級、行高、bold、italic、寬度、wrap、scale，拿掉碰撞比對、family 清除、命中時的 diagnostics、淘汰，每個都會讓測試失敗；已還原 |
| 關掉快取（entry 上限設為 0） | `--check-budgets` 中 2 個 label 情境 OVER，exit 1；已還原 |
| `cargo test --locked --workspace` | 2,420 passed, 0 failed（含 Gallery 截圖 golden 和 layout 的文字量測測試） |
| `cargo clippy --locked --workspace --all-targets -D warnings`、`cargo fmt --all -- --check` | PASS |

## Benchmark（release、完整模式，同一台機器，桌面非安靜狀態）

改動前取自 [ROADMAP 083](../roadmap-083/evidence/full-run-1.json)，改動後見 [`evidence/full-run-after.json`](evidence/full-run-after.json)。

| Case | median | 每次呼叫配置次數 | 每次呼叫 bytes | 命中 / shape 呼叫 |
|---|---|---|---|---|
| `text/layout_50_labels` | 31.77 ms → 0.14 ms | 100,680 → 680 | 33,802,984 → 1,169,144 | 200 / 200 |
| `text/layout_then_paint_50_labels` | 40.82 ms → 0.16 ms | 125,831 → 831 | 42,212,674 → 1,420,374 | 250 / 250 |

這兩個情境的 allocation budget 已降到新的數值，所以快取失效會讓 CI 失敗。

## 限制

- 量測的是 label 內容不變的穩定狀態；第一幀和文字改變後仍要完整 shape。
- `shape` 命中時仍要複製 layout（兩個 `Vec`）；只有 `measure` 是零複製。
- 快取放在每個 `FontSystem` 裡，不會在多個實例之間共用。
