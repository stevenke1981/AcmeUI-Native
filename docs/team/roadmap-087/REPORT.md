# ROADMAP 087 — Retained Taffy tree in `LayoutEngine` (checklist B1)

2026-12-14。基底 `master` @ `f800e03`，分支 `sdk/roadmap-087-retained-layout`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 083 量到：`LayoutEngine::compute` 每次呼叫都新建 `TaffyTree` 和 ID 對照表。500 個節點的樹，不論是完全沒變、只改顏色、單一葉節點改尺寸或 keyed 重排，每次都配置 4,149 次、2.96 MB。保留 `NodeId` 並沒有保留 Taffy 的 layout 快取。

B1 驗收條件：量測四種情境的建樹時間與配置量；採用最小的快取方案後，`LayoutSnapshot` 必須和現行結果完全一致，且 no-op 建樹的配置量有可重現的下降。

## 變更

新增 `crates/acme-layout/src/retained.rs`，`LayoutEngine` 持有 `RetainedTree`：

- **以 `NodeId` 協調**：每次呼叫都走過新的 `LayoutNode` 樹。
  - 已存在的節點：比較 Taffy style（含 Stack 子節點的 absolute position）、文字 spec 和子節點清單，只寫入有變的部分。Taffy 的 `set_style`、`set_node_context`、`set_children` 會把該節點和祖先標成 dirty。
  - 新節點：建立後放進對照表。
  - 不在新樹裡的節點：從 Taffy 樹移除。
  - 一個節點搬到另一個父節點時，Taffy 的 `set_children` 會先從舊的父節點移除它。
- **文字 leaf**：每次 `compute_with_text` 都重新量測。呼叫端傳入的 `FontSystem` 可能換成另一個實例、改了 default family 或 scale，engine 無法得知。shape 本身有 ROADMAP 086 的快取。`compute_with_text` 之後如果接著呼叫 `compute`，會再標一次 dirty，讓文字 leaf 回到沒有 intrinsic size 的狀態。
- **錯誤**：遇到重複的 id 會丟掉保留的樹，下一次呼叫從頭建立。
- **配置**：查詢用的 `HashSet` 和子節點暫存 `Vec` 跨呼叫重用。`collect` 改用 `child_at_index`，不再每個節點複製一份子節點清單。snapshot 依節點數預先配置容量。
- **API**：`LayoutEngine` 從 unit struct 改成有私有欄位的 struct。用 `LayoutEngine` 字面值建立的程式碼需要改用 `new()` 或 `default()`；repo 內沒有這種用法。舊的 `build()` 已移除，改以「每次都用新的 engine」作為測試對照。

### 查證後修正的假設

一開始我以為 Taffy 遇到 cache 已經是空的節點就會停止往上標 dirty，而隱藏節點的 cache 會保持空的，所以自己寫了逐層往上標記。

實際測試和 mutation 都顯示不需要：隱藏節點計算完後，父節點會把結果存回它的 cache，所以 cache 不是空的。因此改回直接使用 Taffy 的 `mark_dirty`。針對「隱藏 → 顯示」的回歸測試仍然保留。

## 驗證

| Gate | 狀態 |
|---|---|
| `retained_engine_matches_a_new_engine_every_call` | 12 個 seed，每個 60 步隨機修改：換 style、改尺寸、改文字、重排、刪除、插入、跨父節點搬移、隱藏與顯示、改 kind，加上 viewport、scale、default family 的變化，以及 `compute`／`compute_with_text` 交替。每一步的 snapshot（rect、scroll metrics、text align）都和新 engine 完全相同，而且 Taffy 節點數等於樹的節點數 |
| `an_unchanged_tree_keeps_every_taffy_node` | 第二次計算時，每個 NodeId 對應的 Taffy 節點都沒有重建 |
| `a_duplicate_id_error_resets_and_the_next_call_recovers`、`showing_a_hidden_node_relayouts_its_ancestors` | PASS |
| 7 個 mutation | 不重新量測文字、`compute` 前不清掉文字 size、忽略 style、忽略 spec、忽略子節點清單、不移除舊節點、忽略 absolute，每個都讓測試失敗；已還原 |
| 每次重建（撤銷 B1） | `--check-budgets` 中 4 個 `layout_frame` 情境 OVER，exit 1；已還原 |
| `cargo test --locked --workspace` | 2,424 passed, 0 failed（含 Gallery 截圖 golden 和 layout 的文字量測測試） |
| workspace 與 `acme-ui` all-features Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## Benchmark（release、完整模式）

改動前取自 [ROADMAP 086](../roadmap-086/evidence/full-run-after.json)，改動後見 [`evidence/full-run-after.json`](evidence/full-run-after.json)。

| Case | median | 每次呼叫配置次數 | 每次呼叫 bytes |
|---|---|---|---|
| `layout_frame/noop_500_nodes` | 2,544 → 171 µs | 4,149 → 1 | 2,958,384 → 25,616 |
| `layout_frame/paint_only_500_nodes` | 2,497 → 174 µs | 4,149 → 1 | 2,958,384 → 25,616 |
| `layout_frame/leaf_resize_500_nodes` | 3,370 → 1,380 µs | 4,149 → 2,289 | 2,958,384 → 1,078,096 |
| `layout_frame/keyed_reorder_500_nodes` | 2,716 → 171 µs | 4,149 → 3 | 2,958,384 → 26,536 |
| `text/layout_50_labels` | 144 → 137 µs | 680 → 607 | 1,169,144 → 1,007,896 |
| `layout/500_nodes`（新 engine，冷啟動） | 見下方 A/B | 4,149 → 3,670 | 2,958,384 → 3,108,616 |

`layout/*_nodes` 改為每次呼叫都用新的 engine，繼續量測完整建樹的成本（一個畫面的第一幀）。改動前它們用同一個 engine，但每次都重建，做的是同樣的工作。

**冷啟動 A/B**：完整模式的時間雜訊很大，同一份程式 500 節點的中位數就在 2.4–3.2 ms 之間。所以我在 `target/` 底下的 worktree 編譯 `f800e03`，在同一個時段和新版交替執行三輪：

| Case | base `f800e03` | 新版 |
|---|---|---|
| `layout/100_nodes` | 248–252 µs | 272–275 µs |
| `layout/500_nodes` | 1.63–1.67 ms | 1.77–1.79 ms |
| `layout/1000_nodes` | 2.87–2.91 ms | 3.01–3.02 ms |

第一幀慢 5–9%，來自維護 `NodeId` 對照表和逐節點建立。穩定狀態快了約 15 倍，所以我接受這個取捨。

## 限制

- 文字 leaf 每次 `compute_with_text` 都會重新量測，所以它們的祖先也會重新計算。文字多的畫面節省的主要是建樹，而不是 flex 計算。
- 只有重用同一個 engine 才有效果：Gallery 和 `apps/gallery` 都持有長期的 engine；測試和 devtools 每次都新建 engine，行為和以前相同。
