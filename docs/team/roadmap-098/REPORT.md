# ROADMAP 098 — Toasts announce themselves; Gallery snackbar exported

2026-12-14。基底 `master` @ `77e6223`，分支 `sdk/roadmap-098-snackbar-a11y`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

todos 094 記錄 overlay、snackbar 和 Mobile search 都不在匯出的 tree 裡。實際把 tree 印出來後發現：

- Mobile search 已經在 tree 裡，是名為「Search · 搜尋」的 `TextInput`，也有 bounds。
- Snackbar 有自己的 retained tree 和 layout，完全沒有匯出，螢幕閱讀器既念不到訊息，也按不到 Undo。
- 元件庫的 `toast` 本身沒有 live region，所以任何 app 用 toast 都不會被念出來。

## 變更

- `crates/acme-ui/src/overlay/toast.rs`：訊息 label 加上 `.live(...)`。Danger 和 Warning 用 Assertive，其他 tone 用 Polite，對應 ARIA 的 alert 和 status。圖示 label 不設 live。
- `apps/acme-gallery/src/accessibility.rs`：
  - 新增 `OVERLAY_BIT = 1 << 60` 和 `OverlayTree`。把 snackbar 的 `TreeUpdate` 搬進 overlay ID 區段：節點 ID 和 children 都加上這個位元。頁面 ID 和 adapter 的 synthetic ID（從 2^56 開始）都在這個位元以下。
  - `accessibility_tree_update` 把 overlay root 接到主 root 的最後一個子節點，再附上 overlay 的節點。adapter 只認得頁面節點，所以 focus 在 snackbar 上時，在這裡手動設定 `tree.focus`。
  - `contains` 同時檢查 overlay。
  - `hit_index_of`：帶 overlay 位元的 ID 只對應 snackbar 的 hit region，頁面 ID 只對應頁面的 region，用 `is_overlay_action` 區分。
- `apps/acme-gallery/src/snackbar.rs`：`paint_snackbar` 每幀先清掉 overlay。AT 已要求 tree、而且 snackbar 正在顯示時，用 snackbar 自己的 retained binding（失敗時改用 tree order 的 ID）和位移過的 snapshot 建出 overlay。
- `apps/acme-gallery/src/frame.rs`：畫完 snackbar 後再呼叫一次 `sync_focus`。原本的 `sync_focus` 在 snackbar 更新之前就跑了，這個問題是測試先抓到的。
- `retained_layout_root` 現在只剩測試在用，標成 `#[cfg(test)]`。

## 驗證

| Gate | 狀態 |
|---|---|
| `the_message_is_a_live_region_whose_urgency_follows_the_tone` | 6 種 tone 各對應正確的 politeness，而且只有訊息是 live |
| `the_snackbar_is_exported_under_the_root_with_its_own_id_range` | overlay root 是主 root 的子節點；沒有重複的 ID，每個 child 都存在；Undo 是 Button，bounds 等於 hit rect；訊息是 Polite，value 正確 |
| `snackbar_controls_activate_through_assistive_technology_and_then_leave` | Focus 後匯出的 focus 是 Undo；Click 後 snackbar 關閉，overlay 節點消失，focus 被忘掉 |
| `page_and_snackbar_ids_resolve_to_their_own_regions` | 每個 hit region 匯出的 ID 都只對應到自己這一側的 region |
| Mutation：overlay 沒接上 root、ID 沒加位元、不區分兩側、畫完 snackbar 後沒有再同步、overlay focus 沒有匯出、Warning 改成 Polite | 全部被測試抓到。「不區分兩側」那一個證明頁面和 snackbar 的原始 ID 真的會撞號 |
| 真實視窗（autogui UIA） | UIA Invoke「Show + Undo」後，UIA 列出 Text「Item archived · 項目已封存。You can undo this change.」和 Button「Undo · 復原」，位置在視窗底部；UIA Invoke Undo 後，狀態變成「Snackbar: undone」，snackbar 也從 tree 消失；沒有 panic |
| `cargo test --workspace` | 2,466 passed, 0 failed |
| workspace、`acme-ui` all-features Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- 螢幕閱讀器在 snackbar 出現時是否真的念出來，還沒驗證：`NOT_RUN`（E1）。
- toast 關閉按鈕的名稱是「✕」。
- Overlay 頁的 popover 面板仍是沒有 bounds 的頁面節點，無法觸發。
