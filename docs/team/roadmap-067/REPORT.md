# ROADMAP 067 — 浮層互動、Sidebar 可及性與安全剪下

2026-12-10，Windows 11 x86_64。測試對象是 `sdk/roadmap-067-overlay-interactions` 上的未提交工作樹，基準與 HEAD 都是 `9f5254a9ebd712495d7a86199193f246e2c0a1fb`。執行模式為 Codex CLI 0.174（本機 `0.174.0`）、`gpt-6.2-astra`、high reasoning、OpenAI API、single writer。Claude Opus 5.5 已完成首輪 lead review，提出的兩項問題已修正，尚待複核。[工作契約](BRIEF.md)

A–D 已依序完成。首輪審查的兩項修正均有回歸測試，修正後的 workspace 共 2,321 passed、0 failed、14 ignored。沒有 BLOCKED 工作項目。[修正後的 workspace 測試紀錄](logs/review-fix-workspace.txt)

## 實作與 RED → GREEN

| 任務 | 變更、涵蓋範圍與證據 |
|---|---|
| A．安全剪下 | 先重現無剪貼簿時 Ctrl+X 回傳成功且會刪除反白文字。現在只有寫入成功才呼叫既有的選取刪除與復原交易。以私有寫入回呼測試寫入失敗、成功複製完整 emoji 字素、一次 undo/redo，無需操作系統剪貼簿。更新快捷鍵 rustdoc 與先前預期會刪除的測試。公開 API 簽章維持原樣。[RED](logs/a-red.txt) · [寫入回呼測試先行](logs/a-red-writer.txt) · [GREEN](logs/a-green.txt) |
| B．ContextMenu | 新增以 anchor 原點為基準的邏輯像素偏移與外部點擊訊息。沿用 Stack 的絕對定位子項和 Card margin。選單項目優先接收點擊，面板留白吸收點擊，透明背景接收視窗內的外部點擊。測試保護原有 closed tree、位置變更後的 retained IDs 與帶 margin 的 anchor。Gallery 將右鍵位置轉為局部座標，並將 Escape 與外部點擊送往同一個 dismiss 訊息。[API RED](logs/b-red.txt) · [margin RED](logs/b-anchor-margin-red.txt) · [margin GREEN](logs/b-anchor-margin-green.txt) · [Gallery RED](logs/b-gallery-red.txt) · [Gallery GREEN](logs/b-gallery-green.txt) |
| C．Modal | 只有開啟、啟用 backdrop 且有 handler 的 Modal 會登記背景關閉動作。沿用 066 的 Dialog 面板幾何、主題 scrim 與 Z 順序，面板內留白及按鈕都不會觸發外部關閉。測試直接使用 `build_hit_layer_with_context`。Gallery 增加可切換的預覽，繪製與點擊使用相同視窗座標。[RED](logs/c-red.txt) · [GREEN](logs/c-green.txt) · [Gallery RED](logs/c-gallery-red.txt) · [Gallery GREEN](logs/c-gallery-green.txt) |
| D．Sidebar | Handler 模式的按鈕攜帶完整目的地名稱及目前選取狀態。AccessKit 保留 Button 角色及 disabled 狀態，展開及收合都省略裝飾字元。原有繪製標籤、字型量測、按鈕樣式與像素對齊測試保留。獨立連結兩個 crate 的測試直接檢查三個實際 Sidebar 項目，涵蓋兩種展開狀態和兩個目前項目。另在一般 Cargo 測試中覆蓋語意傳遞與 AccessKit 輸出。[實際 AccessKit RED](logs/d-red.txt) · [GREEN](logs/d-green.txt) |

### 檔案與公開介面

| 範圍 | 檔案（相對於 workspace） | 新增介面或職責 |
|---|---|---|
| A | `crates/acme-textinput/src/input.rs`、`src/tests/keys.rs`、`tests/ime_key_guard.rs`（後兩者相對於該 crate） | 私有剪下交易檢查及測試。 |
| B | `crates/acme-ui/src/overlay/context_menu{,_tests}.rs` | `ContextMenuBuilder::position(x, y)`、`on_dismiss(msg)`。選用時回傳 `ContextMenuOverlayBuilder<M>`，可繼續串接 `anchor/item/separator/open/position/on_dismiss`，並轉為 `WidgetNode`。原 builder 的四個公開欄位仍可用 struct literal 建構。 |
| B、C 的共用背景 | `crates/acme-core/src/{tree,hit_layer}.rs`、`crates/acme-widgets/src/{overlay/mod,foundations/container,hit_bridge,view_bridge}.rs`、`crates/acme-accessibility/src/{lib,typed_actions}.rs` | `WidgetKey::scoped::<T>()`、`is_scoped_to::<T>()` 區分生成的背景與同名一般容器。`HitTestLayer::push_viewport_region` 在視窗座標登記區域。`acme_widgets::dismissible_backdrop` 包覆面板，`Container::activation_message` 區分一般容器啟動與背景點擊，避免把面板內容變成可聚焦的關閉按鈕。定位沿用既有 layout API。 |
| C | `crates/acme-ui/src/overlay/modal{,_tests}.rs` | `ModalBuilder::on_backdrop_click(msg)`。未設 handler、未啟用 backdrop 或已關閉時沿用舊樹。 |
| D | `crates/acme-ui/src/layout/{sidebar,sidebar_accessibility_tests}.rs`、`crates/acme-widgets/src/inputs/button.rs`、`crates/acme-accessibility/src/lib.rs` | `Button::with_navigation_item(label, current)`、`navigation_label()`；既有 `accessibility_selected()` 也能讀出導覽項目狀態。 |
| Gallery | `apps/acme-gallery/src/{main,overlay_preview,context_menu,context_menu_tests,modal,modal_tests}.rs` | 私有 host 訊息、輸入與繪製整合。ContextMenu 預覽初始收合，可用右鍵或主要按鈕開啟。Modal 背景關閉初始關閉，與其他展示共存。 |

## 首輪審查前的驗證

Rust/Cargo 1.88.0、Windows GNU toolchain、Python 3.15.2，使用既有 lockfile 與 debug/test profile。沒有新增套件或修改 Cargo manifests。各 log 的前三行是命令、起始 UTC 與執行結果，後接輸出尾段。計數包含 Cargo 實際執行的 unit、integration 與 doctests；各列有重疊。

| Gate | Passed | Failed | Ignored | 證據 |
|---|---:|---:|---:|---|
| acme-textinput | 188 | 0 | 0 | [PASS](logs/test-textinput.txt) |
| acme-ui，所有 features | 952 | 0 | 2 | [PASS](logs/test-ui-final.txt) |
| acme-widgets | 223 | 0 | 0 | [PASS](logs/test-widgets.txt) |
| acme-accessibility | 132 | 0 | 0 | [PASS](logs/test-accessibility-final.txt) |
| acme-ui-gallery（Overlay 預覽所在的應用） | 202 | 0 | 0 | [PASS](logs/test-ui-gallery-final.txt) |
| acme-gallery（另一個 Gallery 應用） | 47 | 0 | 1 | [PASS](logs/test-gallery.txt) |
| 變更的 6 個 crates，Clippy 所有 targets/features、`-D warnings` | — | 0 | — | [PASS](logs/clippy-targeted-final.txt) |
| workspace fmt | — | 0 | — | [PASS](logs/fmt-final.txt) |
| workspace tests，54 個測試套件 | 2,319 | 0 | 14 | [PASS](logs/workspace-test.txt) |
| workspace Clippy，所有 targets、`-D warnings` | — | 0 | — | [PASS](logs/workspace-clippy.txt) |
| SDK CPU profile | 3 個檢查 | 0 | — | [PASS](logs/cpu.txt) · [fmt](logs/cpu-fmt.txt) · [87 個測試通過、1 ignored](logs/cpu-test.txt) · [Clippy](logs/cpu-clippy.txt) |
| 真實 Sidebar → AccessKit 跨 crate 測試（獨立於 workspace 計數） | 1 | 0 | 0 | [PASS](logs/headless-final.txt) |

一次 ContextMenu 測試探針原先落在第一個可啟動項目上，正確送出了該項訊息。改在真正的非互動區域取樣後通過。後續再以含左右、上下 margin 的 anchor 重現並修正實際座標差異。[初次探針](logs/b-green.txt) · [幾何驗證](logs/b-green-geometry.txt)

### Gallery 畫面與重現

直接從 Gallery 的 `Application::frame` 取得 Scene，以 `CpuRenderer` 輸出 960 × 660、1× DPI 圖片。淺色畫面走右鍵開啟，深色畫面開啟背景關閉。初次檢視後，浮動選單增加留白、最小寬度與停用文字的主題色。首輪審查後重新產生 Modal 圖，呈現原有對話框排版。[選單初版](evidence/context-menu-initial.png) · [選單最終版](evidence/context-menu.png) · [Modal 初版](evidence/modal-initial.png) · [Modal 修正後](evidence/modal.png)

首輪審查前，作者依專案 rubric 評定當時的畫面為 93/100。組構 5/5（面板與底層清楚區分）、易讀性 5/5（文字與關閉控制均完整）、色彩 4/5（停用列較淡）、間距 4/5（窄選單保留緊湊排列）、互動 5/5（以實際事件測了關閉及單次啟動）、設計一致性 5/5（沿用兩套 Gallery 主題）。在抽樣畫面內沒有發現阻擋操作的視覺缺陷。此分數屬作者檢視。

在 workspace 根目錄執行下列命令可重建跨 crate 測試與兩張 CPU 圖。腳本從 Cargo 的 JSON 取得相容的 Rust 程式庫與 native linker 路徑。首次單獨使用 rustc 時缺少 MinGW 的 `windows.0.52.0` 匯入程式庫；採用 Cargo 回報的搜尋路徑後完成實測。[初次連結紀錄](logs/d-compile-before.txt) · [修正後連結紀錄](logs/d-compile-native.txt)

```powershell
python docs/team/roadmap-067/evidence/check_headless.py
```

首輪審查前的重現結果中，兩張 PPM 的 RGB 均與當時的 PNG 逐像素一致。當時於 AMD Ryzen 9 3900X 量測相同場景的 debug `Gallery::frame`。每個場景暖機 5 幀後取 100 幀，淺色 ContextMenu 的 p50/p95 為 29.006/30.254 ms，深色 Modal 為 29.273/33.544 ms。時間僅計 Scene 建構，沒有包含 CPU 光柵化或呈現。實測此 target 的 `WidgetKey` 為 16 bytes，與原儲存型別 `Arc<str>` 等大。[最終 headless 測試與量測](logs/headless-final.txt)

## Lead review fixes

1. **Modal**．移除 `crates/acme-ui/src/overlay/modal.rs` 中由 `on_backdrop_click` 觸發的 16 px 內距與標頭兩端對齊。`modal_tests.rs` 以同一個含標題、關閉按鈕、內文與頁尾動作的 Modal 建構兩棵樹，斷言啟用 handler 的整棵樹等於用 `dismissible_backdrop` 包住原對話框。測試先重現差異（1 failed），修正後通過（1 passed）。[修正前](logs/review-fix-subtree-red.txt) · [修正後](logs/review-fix-subtree-green.txt)
2. **ContextMenu**．在 `crates/acme-ui/src/overlay/context_menu.rs` 的模組文件，以及兩個 builder 的 `position`、`on_dismiss` 四處 rustdoc，明列任選一個方法便會替開啟的選單套用 6 px 內距、3 px 項目間距、150 px 最小寬度（皆為邏輯像素），並使用主題的淡色前景顯示停用文字。`context_menu_tests.rs` 按 `master@9f5254a` 的結構建立預期樹，比對無設定的開啟選單，涵蓋 anchor、原有 Card 樣式、一般與停用標籤、分隔線及按鈕的 key 與訊息（1 passed）。[回歸測試](logs/review-fix-plain-tree.txt)

此次修正保留公開 API 簽章。下表列出本輪實際執行的指定檢查。Workspace 已包含兩個新增測試，各套件數不另行加總。

| 檢查 | Passed | Failed | Ignored | 紀錄 |
|---|---:|---:|---:|---|
| workspace fmt | — | 0 | — | [PASS](logs/review-fix-fmt.txt) |
| 五個指定 crate 的 Clippy，所有 targets、`-D warnings` | — | 0 | — | [PASS](logs/review-fix-clippy.txt) |
| acme-ui，所有 features | 954 | 0 | 2 | [PASS](logs/review-fix-ui.txt) |
| acme-widgets | 223 | 0 | 0 | [PASS](logs/review-fix-widgets.txt) |
| acme-ui-gallery（Overlay 預覽） | 202 | 0 | 0 | [PASS](logs/review-fix-ui-gallery.txt) |
| acme-gallery | 47 | 0 | 1 | [PASS](logs/review-fix-gallery.txt) |
| workspace，54 個測試套件 | 2,321 | 0 | 14 | [PASS](logs/review-fix-workspace.txt) |

重新執行 headless Gallery 後，960 × 660 的深色 Modal 預覽顯示關閉按鈕緊鄰標題，標題與內文沿用原有面板左緣。更新的 PNG 與 CPU 輸出逐像素一致。淺色 ContextMenu 的 CPU 輸出也與既有 PNG 逐像素一致。原有 Gallery 背景點擊、面板內點擊與關閉測試均通過，未調整測試座標或預期值。headless 腳本另執行 1 項 Sidebar 跨 crate 測試並通過。[Modal 圖](evidence/modal.png) · [headless 重現紀錄](logs/review-fix-headless.txt)

## 驗收範圍

- 人工繁體中文／注音 IME、螢幕閱讀器、真實視窗與 GPU 均為 `NOT_RUN`。目前的圖與 AccessKit assertions 是 headless 證據。
- `MenuItem::submenu`、closed Dialog 佔位及可及性匯出、圖表精確度與平台 AccessKit adapter 依 brief 延後。
- 交付狀態為指定分支上的未提交工作樹，沒有 commit、push、release build 或 lockfile 變動。原有 untracked brief、其他里程碑證據與最佳化文件均保留。Claude Opus 5.5 已完成首輪獨立審查，修正版尚待複核。
- 結尾檢查確認 67 個既有 untracked 檔案的修改時間均早於本任務，Git index 為空。工具政策拒絕了刪除本次暫存編譯／預覽檔案的選用清理命令，因此本機保留 `target/roadmap-067-visual/` 及暫存 helper。可交付的圖片、測試與重現命令均在本報告連結的路徑內。
