# ROADMAP 097 — Action sheet selection and image gallery columns

2026-12-14。基底 `master` @ `bbd0721`，分支 `sdk/roadmap-097-action-sheet-gallery`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

todos 記錄這兩個元件「只有原始碼掃描的 guard」。補行為測試時發現，兩個公開 API 存下了設定，卻完全沒有使用：

- `action_sheet` 會儲存 `on_select` 和 `disabled`，但 `build()` 從來沒有用到：沒有任何 action 會送出訊息，disabled 的 action 仍然是啟用狀態。destructive 的 action 用的是 `primary()`，不是主題的 danger 樣式。
- `image_gallery` 會儲存 `columns`，但所有縮圖都放在同一個 row 裡。

## 變更

- `crates/acme-ui/src/mobile/action_sheet.rs`：
  - 每個 action 都是 `button(...).disabled(action.disabled)`；destructive 的 action 改用 `ButtonVariant::Danger`。
  - 有 `on_select` 時接上 `on_click(on_select(i))`。disabled 的 button 本身就不會 activate（`Button::activate`），所以不需要再另外判斷。
  - 模組文件說明了 index 的計算方式：disabled 的 action 也算在內。
- `crates/acme-ui/src/browser/image_gallery.rs`：grid 改成一個 column，裡面每個 row 最多放 `columns` 張縮圖。row 的 key 是 `{id}_row_{n}`。
- `apps/acme-gallery`：Mobile 頁新增 "Action Sheet — typed selection" 和 "Image Gallery — two columns" 兩個 section。新增 `GalleryMessage::ActionSheetPick(usize)`，選擇結果顯示為 `Sheet: …`。

## 驗證

| Gate | 狀態 |
|---|---|
| acme-ui 新增 4 個測試 | 啟用的 action 送出自己的 index，disabled 的不送，Cancel 沒有訊息；destructive 是 `Danger`；沒有 `on_select` 時不送訊息；在真實 layout 下點擊 Share、Archive、Delete，分別得到 `[0]`、`[]`、`[2]` |
| image_gallery 新增 2 個測試 | 5 張圖、2 欄排成 `[2,2,1]`（另外測了 4 張 4 欄、3 張 1 欄、0 張的情況）；真實 layout 下第 3 張落在下一個 row，x 和第 1 張相同 |
| 舊測試 | 兩個寫死「grid 是單一 Row」的測試改成新結構 |
| Gallery 新增 2 個測試 | 只有 Share 和 Delete 有 hit region；用滑鼠點擊 Delete、Share 後，`action_sheet_pick` 和狀態文字都正確；demo 排成 `[2,2,1]` |
| Mutation | 沒接 `on_click`、拿掉 `.disabled(...)`、destructive 改回 `primary()`、永不換行，都被測試抓到。原本的 `!action.disabled` guard 是等價 mutation（`Button::activate` 已經會擋），所以已移除 |
| `cargo test --workspace` | 2,462 passed, 0 failed |
| workspace、`acme-ui` all-features Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 待決定

- `action_sheet` 的 Cancel 按鈕沒有任何訊息。加上 `on_cancel` 會擴大公開 API，所以留待決定。
