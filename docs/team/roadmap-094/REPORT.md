# ROADMAP 094 — Showcase Gallery accessibility opt-in

2026-12-14。基底 `master` @ `12c922c`，分支 `sdk/roadmap-094-acme-gallery-a11y`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 092 讓原本的 Gallery（`apps/gallery`）接上 AccessKit 平台 adapter，但較新的展示 Gallery（`apps/acme-gallery`，package `acme-ui-gallery`）還沒有接上（todos 092）。

## 變更

- `apps/acme-gallery/src/accessibility.rs`（新檔）：
  - `GalleryAccessibility` 持有 `AccessibilityAdapter`、「AT 是否已要求 tree」的旗標、AT focus，以及頁面 scroll view 的 ID。
  - `accessibility_tree_update`：第一次被呼叫時開始建 tree。對 scroll view 的子節點套上 `translate(0, -scroll)`；Gallery 的 layout 矩形不含 scroll offset，畫面上的位置靠繪製時位移，所以匯出時也要位移。
  - `accessibility_request`：
    - Focus 只接受 tree 中存在的節點。
    - Click 和 Activate 透過 `hit_nodes` 找到 hit index，再呼叫 `activate`。這和指標點擊走同一條路，不另外合成指標事件。
    - ScrollIntoView 只處理頁面內的控制項。
    - SetValue、Expand、Collapse 回傳 false。
  - `sync_focus`：節點離開 tree 後就忘掉 focus。adapter 已經會把不存在的 focus 退回 root；這裡再忘掉它，避免之後 ID 被重用時 focus 落到另一個 widget。
- `apps/acme-gallery/src/frame.rs`：
  - 新增 `update_frame_accessibility` 步驟，位在 scroll 更新之後、繪製之前。AT 還沒要求 tree 時直接略過。
  - 使用 retained binding 時用 `update_with_binding`，讓 ID 和 layout 一致；fallback 時用 `update`。
  - `FrameLayout` 新增 `retained_ids`。`retained_layout_root_bound` 回傳 binding 是否被採用，原本的 `retained_layout_root` 保持不變。
- `apps/acme-gallery/src/main.rs`：實作 `accessibility_enabled`、`accessibility_tree` 和 `accessibility_action`。
- `crates/acme-platform`：`push_tree` 改為回傳是否送出了 tree。初次要求時應用程式若回傳 `None`，平台會重繪一次，讓下一幀把 tree 送出。這支援「AT 要求後才開始建 tree」的應用程式；`Application::accessibility_tree` 的文件也已更新。

## 驗證

| Gate | 狀態 |
|---|---|
| `accessibility_tests`（8 個） | AT 要求前不建 tree；側欄 Button 有名稱，bounds 等於 hit rect；Click 會啟動並移動 focus；Focus 只落在存在的節點上，而且不會啟動；離開頁面後 focus 回到 root 並被忘掉；捲動後頁面內容帶有 translation，viewport 本身不動；ScrollIntoView 把控制項帶進 viewport，第二次呼叫回傳 false；不支援的動作和非控制項不會改變任何狀態 |
| Mutation：拿掉捲動 transform | 捲動測試失敗 |
| Mutation：focus 不檢查節點是否還在 | 換頁測試失敗 |
| Mutation：Click 不呼叫 activate | Click 測試失敗 |
| 真實視窗（Windows 11、150 %，用 autogui 讀 UIA） | 不做任何輸入，UIA 就看到具名的 Button（Design System … Mobile、☀ Light、🎨 default ✓AA、ℹ Info）和 Text（「AcmeUI」「Mobile」、中英混合的說明文字），bounds 為 physical px。UIA Invoke「Design System」後切換到該頁，focus 也移過去。執行都沒有 panic |
| 真實視窗 mutation：拿掉初次要求時的重繪 | UIA 只看到系統 title bar，沒有 Gallery 的 tree；還原後重新建置 |
| `cargo test --workspace` | 2,451 passed, 0 failed |
| workspace、`acme-ui` all-features 與 `acme-platform` all-features 的 Clippy `-D warnings`，以及 `cargo fmt --all -- --check` | PASS |

## 限制

- Overlay preview、snackbar 和 Mobile search 由各自的 host 繪製，還不在匯出的 tree 裡。
- AT focus 沒有畫出共用的 focus ring。展示 Gallery 的鍵盤 focus 由各個 demo 自己管理。
- 用螢幕閱讀器實際收聽：`NOT_RUN`（E1）。
