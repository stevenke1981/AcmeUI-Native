# ROADMAP 077 — CopyButton 寫入系統剪貼簿（checklist C3）

2026-12-14。基底 `master` @ `4dbf0de`，分支 `sdk/roadmap-077-copy-button-clipboard`。執行模式：Claude Sonnet 5.5 單一寫入者，獨立 git worktree。Windows 11，Rust/Cargo 1.88.0，`x86_64-pc-windows-gnu`。

## 設計

- `CopyButtonBuilder` 維持純訊息發送器：只送出 `GalleryMessage::CopySample`，不呼叫任何平台 API，`copy_button.rs` 未修改。
- 副作用放在 host app：`apps/acme-gallery/src/copy_button_demo.rs` 內的私有 trait `ClipboardWriter`，由 `SystemClipboard` 實作；第一次使用時才建立 `acme_platform::Clipboard`，建立失敗視為複製失敗。`Gallery` 以 `Box<dyn ClipboardWriter + Send>` 持有，測試換成替身，不碰真實 OS 剪貼簿。
- 成功：`copy_state = Copied`，清除錯誤。失敗：維持 `Idle`，在按鈕下方顯示 `Copy failed: <reason>`，顏色使用 `ColorToken::Danger`（主題 token，無寫死顏色）。切換頁面時重設回饋狀態；沒有計時器。
- Demo 放在 Foundations 頁（category 1，`render_page` 對應 `foundations_page`）。註：`design_system_page` 才是 category 0。
- 公開 API 無變動，無新依賴，Cargo.toml / Cargo.lock 未變。

## 檔案

`apps/acme-gallery/src/main.rs`（接線）、`copy_button_demo.rs`（新）、`copy_button_tests.rs`（新）。

## RED → GREEN

先寫測試，尚無 `ClipboardWriter`、`CopySample`、`copy_state` 等，編譯失敗（[red.txt](logs/red.txt)）。實作後 4 個新測試通過：成功寫入並顯示 Copied 標籤（經真實 hit-test 點擊）、失敗保持 Idle 並顯示錯誤、失敗後成功清除錯誤、切頁重設。

## Gate

| Gate | 結果 |
|---|---|
| [fmt](logs/fmt.txt) | PASS |
| [clippy -p acme-ui-gallery](logs/clippy.txt) | PASS（`-D warnings`） |
| [test -p acme-ui-gallery](logs/test.txt) | PASS，215 / 0 / 0（之前 211 / 0 / 0） |
| [clippy workspace](logs/clippy-workspace.txt) | PASS（`-D warnings`） |

## NOT_RUN

- 真實視窗中按下 Copy 後貼到其他應用程式的手動驗證：NOT_RUN。
- 真實 OS 剪貼簿寫入（`SystemClipboard` 路徑）未被自動測試覆蓋，測試只用替身。
- 繁中 IME、螢幕閱讀器：NOT_RUN。
