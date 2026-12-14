# ROADMAP 092 — AccessKit platform adapter (checklist A3)

2026-12-14。基底 `master` @ `abf1a5e`，之後 merge 了 `0c95b41`（ROADMAP 091）。分支 `sdk/roadmap-092-accesskit-adapter`。執行模式：Claude Opus 5.5 單一寫入者。決策紀錄：[ADR 0008](../../adr/0008-platform-accessibility-adapter.md)。

## 背景

`acme-accessibility` 會建 AccessKit tree，也會轉送 `ActionRequest`，但沒有任何平台層把它們接到作業系統：

- `handle_request` 只有文件說明。
- `acme-platform` 和 `apps/` 都沒有 `accesskit_winit` 的使用點。ROADMAP 069 把沒用到的相依移除了。

結果是螢幕閱讀器只看到一個空的視窗。

驗收條件：平台層把 ActionRequest 轉到 UI 執行緒，並依序派送事件；附上 Narrator／NVDA 的實機步驟和人工簽核欄，簽核前狀態維持 NOT_RUN。

## 變更

- **相依**：`accesskit_winit` 0.29.2，對應 winit 0.30 和 accesskit 0.21，關閉 default features。
  - Windows 編入 UI Automation、macOS 編入 NSAccessibility，其他平台用 AccessKit 的 no-op adapter。
  - Linux 的 AT-SPI（zbus）沒有編入。
  - lockfile 新增 `accesskit_windows`、`accesskit_macos`、`accesskit_consumer`，以及 windows 0.61 系列，既有套件沒有升版。
- **`crates/acme-platform/src/accessibility.rs`**（private）：
  - `UserEvent { Wake, AccessKit(..) }` 取代原本的 `()` user event，`Waker` 送出 `Wake`。
  - `WindowAccessibility` 持有 adapter、是否 active，以及最後一次的 root。
- **Runtime**：
  - `run` 只在 `Application::accessibility_enabled()` 為 true 時建立 proxy。
  - `create_window_state` 先用 `with_visible(false)` 建立視窗，接著建 adapter，再 `set_visible(true)`。AccessKit 要求 adapter 必須在第一次顯示之前建立，否則會 panic。沒有 opt in 的 app 維持原本的建立流程。
  - 每個 window event 都先交給 adapter，再交給 app。
  - adapter 從平台執行緒回呼，透過 proxy 回到 UI 執行緒：
    - `InitialTreeRequested`：標記為 active，並送出 tree。
    - `ActionRequested`：依到達順序交給 `Application::accessibility_action`，回傳 true 時重繪。
    - `AccessibilityDeactivated`：停止送 tree。
  - active 期間，每幀畫完後送出 `accessibility_tree`。
  - root 的 transform 乘上 scale factor：app 用 logical px，平台要 physical px。實測時發現了這個問題，見下文。
- **公開 API**：`Application` 新增三個有預設值的方法，只用到平台中立的 `accesskit::TreeUpdate` 和 `ActionRequest`，這兩個型別 `acme-accessibility` 本來就公開。`accesskit_winit` 和 winit 的型別都沒有公開。
- **原版 Gallery**（`apps/gallery`）opt in：
  - `accessibility_tree` 回傳 `AccessibilityAdapter::build_tree_update()`。
  - Focus：依 node 移動 keyboard focus。
  - Click、Activate：先移動 focus，再走 Enter 啟動。tree 的 bounds 是沒有套用 scroll 的 layout 座標，合成 pointer 事件可能按到別的控制項，所以不用座標。
  - ScrollIntoView、SetValue：照舊經 `handle_request` 轉送。
  - Expand、Collapse：tree row 是 synthetic 節點，不處理。

## 驗證

| Gate | 狀態 |
|---|---|
| `acme-platform` 單元測試 | 4 個：initial request 會啟用、deactivate 會停止；不同視窗的 request 依序到達；root 只縮放一次，會套在 app 自己的 transform 之後，沒有 `tree` 的 update 沿用上次的 root，NaN 視為 1；adapter event 會包成 `UserEvent` |
| Gallery 測試 | 3 個：accessibility Click 只切換目標（theme 和 density），focus 跟著移動；Focus 只移動 focus，下一幀匯出的 tree 的 focus 跟著變；未知節點、Blur、Expand 都不改變狀態 |
| 3 個 mutation | Gallery 不先移動 focus 就按 Enter、platform 不標 active、恢復 `(0,0)`（091），各自讓測試失敗；已還原 |
| 真實視窗（Windows 11，150 % 縮放，autogui 讀 UI Automation） | Gallery 視窗暴露 AccessKit tree：sidebar 和 toolbar 的 Button 都有名稱和 Invoke／Focus pattern，focus 在「Foundations」。修正前 root 是 1280×800（logical），修正後「Dark」按鈕是 195×48，等於 130×32 × 1.5，位置和畫面一致。對「🌙 Dark」做 UIA Invoke 後，名稱變成「☀ Light」，focus 移到該按鈕。兩次執行都正常結束（exit 0），log 沒有 panic |
| `cargo test --locked --workspace` | 2,437 passed, 0 failed |
| workspace、`acme-ui` all-features、`acme-platform` all-features Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 未完成

- 用 Narrator、NVDA、VoiceOver 實際閱讀和操作：`NOT_RUN`，需要人工簽核（E1）。建議步驟：
  1. 啟動 `acme-gallery`（`apps/gallery`）。
  2. 開啟 Narrator（Ctrl+Win+Enter）。
  3. 用 Tab 和 Narrator 的方向鍵走過 sidebar，確認每個按鈕都會念出名稱。
  4. 在「Dark」按鈕上按 Narrator 的啟動鍵（CapsLock+Enter），確認主題切換，而且 focus 留在原處。
  5. 在 150 % 縮放下確認 Narrator 的 focus 外框對準按鈕。
- Text／Label 節點在 UIA 的 Name 是空的，文字沒有對應到平台的 name。要回 `acme-accessibility` 查。
- 沒有編入 Linux 的 AT-SPI adapter。
- 新版 Gallery（`apps/acme-gallery`）還沒有 opt in，它沒有 `AccessibilityAdapter`。
