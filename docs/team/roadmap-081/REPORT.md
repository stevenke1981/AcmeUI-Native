# ROADMAP 081 — Split the apps/gallery frame

2026-12-14。基底 `master` @ `05d0dd6`，分支 `sdk/roadmap-081-gallery-frame-phases`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 076 把 `apps/acme-gallery` 的 `frame()` 從 298 行拆成 17 行，當時留下 `apps/gallery`（套件 `acme-gallery`）約 180 行的 `frame()`。實際為 196 行。

## 變更

- 新增 `apps/gallery/src/frame_phases.rs`：`FrameLayout`（description、layout root、snapshot、結構 ID、theme）與六個依序呼叫的 `Gallery` 方法：
  1. `build_frame_layout`：atlas 計數、widget tree、retained 綁定、layout、accessibility 更新、結構 ID。retained binding 借用 `self.retained`，只在這個階段內使用，不放進 `FrameLayout`。
  2. `collect_frame_hits`：hit region 與資料元件 hit；頁面或 hit list 改變時取消 press。
  3. `sync_frame_focus`：鍵盤焦點跟隨目標，並同步到 accessibility。
  4. `update_frame_scroll`：scroll 限制、hit layer、hover。
  5. `paint_frame`：sidebar、toolbar、頁面內容、文字輸入 overlay。
  6. `refresh_ime_caret`：overlay 更新後重新計算 IME caret。
- `Application::frame` 從 196 行變成 9 行，只依序呼叫上列方法。各階段的程式碼是從原函式逐段搬移；Python 腳本先確認各段串接後與原函式完全相同才搬移，只把區域變數改成 `FrameLayout` 欄位。
- `render::GalleryNodeIds` 改為 re-export，供 `FrameLayout` 使用；`main.rs` 頂端的架構圖加上 `frame_phases.rs`。

## 驗證

暫時加入一個 dump 測試（未提交）：每個頁面 × 淺色／深色 × 三個連續 frame（scale 1.0；scale 1.0 加游標 (300, 200)、scroll 120、focus 3；scale 1.5），共 216 個狀態。每個狀態輸出 Scene、hit region、focus、hover、press、scroll、viewport rect、IME caret、hit layer fingerprint 與 accessibility tree 的 `Debug` 文字。

| Gate | 狀態 |
|---|---|
| 重構前跑兩次 dump | 完全相同（49 MB），輸出可重現 |
| 重構前後 dump 比對 | 216/216 逐位元組相同 |
| Mutation：對調 `collect_frame_hits` 與 `sync_frame_focus` | 216/216 不同，已還原 |
| `cargo test --locked -p acme-gallery` | 48/0/1 |
| `cargo clippy --locked --workspace --all-targets -D warnings` | PASS |
| `cargo fmt --all -- --check` | PASS |

## 未處理

`apps/acme-gallery` 的 `render_content_painter`（337 行）仍是單一函式，留給後續批次。
