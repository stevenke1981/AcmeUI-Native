# ROADMAP 076 — 拆分 acme-gallery `frame()`（E2）

2026-12-14。分支 `sdk/roadmap-076-gallery-frame-split`，基底 SHA `6888ba693edb533d4d016bcdd1e765260e0428d3`（master）。

執行模式：Claude Sonnet 5.5、single writer、獨立 git worktree。`.rs` 檔一律以 Python 腳本做精確文字搬移，未使用 Edit/Write 工具。未新增依賴、未動 Cargo.toml/Cargo.lock、無公開 API 變更（全部 `pub(super)`，僅限 crate 內）。測試對象為上述 SHA 上的工作樹。

## 搬移內容

`apps/acme-gallery/src/main.rs` 的 `Application::frame` 保留為短小的流程編排，各階段移至新檔 `apps/acme-gallery/src/frame.rs`（`mod frame;`），以 `impl Gallery` 與共用結構 `FrameLayout` 實作：

| 步驟 | 方法 |
|---|---|
| 1–6、7 widget tree、retained 對應、版面、spinner 可見性、ID | `build_frame_layout` |
| 8 hit regions | `collect_frame_hit_regions` |
| 9 捲動範圍與 swipe 邊界 | `update_frame_scroll` |
| 11–13 側邊欄背景、標題、按鈕 | `paint_sidebar` |
| 14–15 工具列背景與按鈕 | `paint_toolbar` |
| 內容區（clip 內呼叫 `render_content_painter`） | `paint_page_content` |
| overlay preview | `paint_overlay_preview` |
| search 與 snackbar（scene 完成後） | `paint_scene_overlays` |

副作用順序與原本完全相同（layout → hit regions → scroll → sidebar → toolbar → content → overlay → `finish_checked` → search/snackbar → `sync_hit_layer`）。函式本體為原文字搬移，僅將 `&x` 改為已是參照的區域變數。

| 項目 | 前 | 後 |
|---|---:|---:|
| `frame()` 行數 | 298（2673–2970） | 17 |
| `main.rs` 行數 | 5,053 | 4,773 |
| 新增 `frame.rs` | — | 413 |

未拆分 `render_content_painter`（時間內不屬必要範圍），`dispatch_message` 不在範圍。

## Scene 比對

重構前先寫暫時性測試，以 `format!("{:?}", scene.commands())` 傾印 34 個狀態（1100×1000、1×）：8 個頂層分類 × 淺／深色 × 未捲動／捲動至 `max_scroll/2`（32 個），加上 Overlay 分類的 modal 開啟並捲到 modal 控制項（淺、深，2 個）。同一程式碼連跑兩次先確認傾印為確定性。重構後重跑，34 個檔案逐位元組全部相同（每側共 8,467,546 bytes）。暫時性傾印測試與檔案未提交。[scene-compare.txt](logs/scene-compare.txt)

## Gate 結果（套件 `acme-ui-gallery`）

| 指令 | 結果 | 紀錄 |
|---|---|---|
| `cargo fmt --all -- --check` | 通過 | [fmt.txt](logs/fmt.txt) |
| `cargo clippy --locked -p acme-ui-gallery --all-targets -- -D warnings` | 通過 | [clippy.txt](logs/clippy.txt) |
| `cargo test --locked -p acme-ui-gallery` | 211 passed / 0 failed / 0 ignored | [test.txt](logs/test.txt) |

注意：套件名稱是 `acme-ui-gallery`（`apps/acme-gallery`）；`-p acme-gallery` 會指到另一個套件 `apps/gallery`。

## 已發現但未修

- `paint_toolbar` 內仍呼叫 `self.current_theme()` 取得 `tb_theme`，與 `frame()` 傳入的 theme 重複計算（結果相同，為保持行為未動）。
- 工具列按鈕索引 `ids.sidebar_buttons.len() + ti` 與內容區 `btn_idx` 起點的隱含耦合仍在。
- 魔術數字（18.0、13.0、36.0）散落，未抽成常數。
- `render_content` 的 `#[cfg(test)]` 版本與 `render_content_painter` 近乎重複。
- 工作樹檔案為 CRLF，`cargo fmt` 會改寫為 LF，由 git autocrlf 正規化。
