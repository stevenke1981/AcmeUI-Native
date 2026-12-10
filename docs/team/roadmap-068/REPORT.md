# ROADMAP 068 — 級聯子選單、關閉對話框與圖表設定

2026-12-10。測試對象是 `sdk/roadmap-068-submenus-dialog-charts` 的未提交工作樹，base 與 HEAD 均為 `38db28aeba0a27f411d5b9702b69ee3f8f0bf917`。Codex CLI 0.174（`0.174.0`）、`gpt-6.2-astra`、high reasoning、OpenAI API、single writer。Claude Opus 5.5 已完成初審，修正版待複核。[工作契約](BRIEF.md)

## A．由主程式控制的子選單

- ContextMenu 的兩個 builder 和 DropdownMenu 均接受 `open_submenu(key)`。有子項的父列顯示尾端指示符，點擊仍送出父列原本的訊息。主程式選到有效且啟用的父列時，才在該列右側掛上原生 `PopoverPlacement::Right` 內容。兩層使用同一個私有面板建構函式，沿用各元件的主題、間距、停用及分隔線規則。一般平面選單有完整舊樹比對；單獨指定不存在的子選單也不會啟用浮動樣式。
- 元件測試檢查樹形、項目 key、父子訊息、停用項目、分隔線、子面板內與外部點擊。外部 SDK consumer 使用兩種真實 builder 和 AccessKit exporter，檢查子項名稱、角色及 Dropdown 的 disabled 狀態。Gallery 的 headless 測試從 Show → More → Copy path 走完整指標事件，再重新開啟確認子選單收合。[API RED](logs/a-red.txt) · [元件 GREEN](logs/a-green.txt) · [Gallery RED](logs/a-gallery-red.txt) · [Gallery GREEN](logs/a-gallery-green.txt) · [跨 crate AccessKit](logs/sdk-consumer-final.txt)
- 低階 `acme_widgets::Menu` 在父列右端使用主題前景色畫出指示符。它的公開狀態只有整體 `open`，無法區分目前展開哪個父項。依 brief 延後該原語的第二面板與子項命中。可操作的級聯路徑是上述兩個高階元件。[指示符 RED](logs/a-indicator-red.txt) · [GREEN](logs/a-indicator-green.txt)
- 實作與測試檔案為 `crates/acme-ui/src/overlay/{mod,menu_panel,context_menu,context_menu_tests,dropdown_menu}.rs`、`crates/acme-widgets/src/{overlay/popover,painter_bridge}.rs`、`examples/sdk-consumer/tests/submenu_accessibility.rs`，以及 `apps/acme-gallery/src/{main,context_menu,context_menu_tests,overlay_preview}.rs`。
- 新公開介面為 `ContextMenuBuilder::open_submenu`、`ContextMenuOverlayBuilder::open_submenu`、`DropdownMenuBuilder::open_submenu` 與其回傳的 `DropdownSubmenuBuilder<M>`。後者可繼續串接原有選項或換 key，再以 `build` 或 `Into<WidgetNode<_>>` 完成。舊 builder 的 struct literals 仍相容。`acme_widgets::Popover::overlay_layout` 供自訂 painter 取得與公開 hit bridge 一致的局部 layout 與 snapshot，讓 Gallery 不必複製脫離一般文件流的定位計算。

## B．關閉 Dialog 與 Modal

- 原先自訂 400 px 寬的關閉 Modal 仍量到 400 × 82，AccessKit 也會匯出 modal。關閉時現在只配置自身 layout ID，交給 Taffy 的 `Display::None`，不量測內容，也不增加 flex gap。直接、含 context 及綁定 retained IDs 三個入口都以 Row、Column 與 19 px gap 測試；兩側兄弟的矩形必須和移除 Modal 時完全一致。[尺寸 RED](logs/b-layout-red.txt) · [18 項 Modal 測試](logs/b-layout-final.txt)
- 一般父節點省略關閉的 Dialog。根節點、格子或透明包裝層需要保留結構位置時，輸出一個 hidden、非 modal、無子項的容器。關閉後，型別化的可及性動作不會走入該子樹。焦點若已隨對話框內容移除，adapter 與獨立 exporter 會回到有效根節點。[匯出 RED](logs/b-access-red.txt) · [焦點 RED](logs/b-focus-red.txt) · [焦點 GREEN](logs/b-focus-green.txt) · [完整套件](logs/test-accessibility-final.txt)
- 唯一新增的 B 公開介面為 `acme_layout::LayoutNode::hidden(id)`。它保留公開 LayoutNode/Style 的建構方式和 LayoutKind 的 exhaustive match。內部以合法尺寸範圍外的負無窮大 max-width 識別隱藏樣式。一般零尺寸元件仍使用原本的 flex 語意。
- `crates/acme-ui/src/overlay/modal_tests.rs` 的兩個既有 layout 測試現明確設定 `open(true)`。第一個繼續比對普通 layout 與全部內容的樹形。第二個繼續檢查 context／retained layout 對齊、Close 的 retained ID、矩形有限且為正，以及四邊都在面板內。新增的關閉案例改驗 0 × 0、零個內容 layout 節點及前後兄弟位置。舊的 `modal.rs` 正寬度、widgets 預設／自訂尺寸、layout binding、AccessKit modal／modeless 與表格後繼 ID 測試，也明示打開對話框。
- 其他檔案為 `crates/acme-layout/src/lib.rs`、`crates/acme-widgets/{src/lib.rs,tests/layout_binding.rs}`、`crates/acme-ui/src/overlay/modal.rs` 及 `crates/acme-accessibility/src/{lib,typed_actions,structure/tests_layout_ids}.rs`。`acme-core` 沒有變更。

## C．圖表與裝飾圖樣

- Pie 與 Donut 逐片使用傳入的 `ThemeColor` 繪製文字區段和圖例色塊；名稱、數值及百分比沿用一般文字色。Scatter 套用邏輯像素寬高，`show_grid` 控制相鄰點列間的水平導線。Area、Pie、Donut、Scatter 的模組 rustdoc 加上 `Placeholder:`。source guard 共檢查 16 個圖表模組及 1 個裝飾圖樣模組。
- QR 樣式 Canvas 的名稱改為 `Decorative pattern (unscannable): <value>`，Foundations Gallery 的可見標題也改為 decorative pattern。Charts Gallery 的 Pie 使用當前主題四色；headless 測試在實際 Pie 圖表範圍內檢查 Scene 帶有指定色彩的文字 glyph。[行為 RED](logs/c-red.txt) · [GREEN](logs/c-green.txt) · [文件 RED](logs/c-guard-red.txt) · [GREEN](logs/c-guard-green.txt) · [Gallery RED](logs/c-gallery-red.txt) · [Gallery GREEN](logs/c-gallery-green.txt)
- 檔案為 `crates/acme-ui/src/charts/{mod,area_chart,pie_chart,donut_chart,scatter_chart,slice_markers,fidelity_tests}.rs`、`crates/acme-ui/src/foundations/qr_code.rs`、`crates/acme-ui/tests/source_guards.rs` 與 `apps/acme-gallery/src/main.rs`。本項沒有新增公開 API。

## 初審前的驗證

Windows 11 Pro x86_64、AMD Ryzen 9 3900X、Rust/Cargo 1.88.0（Windows GNU）、Python 3.15.2。沿用既有工具與 lockfiles。為節省磁碟空間，這次 debug/test 執行使用 `CARGO_PROFILE_DEV_DEBUG=0`、`CARGO_PROFILE_TEST_DEBUG=0`、`CARGO_INCREMENTAL=0`。表內測試計數包括各命令實際執行的 doctests，各列有重疊。

| Gate | Passed | Failed | Ignored | 結果及紀錄 |
|---|---:|---:|---:|---|
| acme-ui，所有 features | 962 | 0 | 2 | [PASS](logs/test-ui.txt) |
| acme-widgets | 224 | 0 | 0 | [PASS](logs/test-widgets.txt) |
| acme-accessibility | 134 | 0 | 0 | [PASS](logs/test-accessibility-final.txt) |
| acme-layout | 22 | 0 | 0 | [PASS](logs/test-layout.txt) |
| acme-ui-gallery（Overlay 與 Charts） | 204 | 0 | 0 | [PASS](logs/test-ui-gallery-final.txt) |
| acme-gallery | 47 | 0 | 1 | [PASS](logs/test-gallery.txt) |
| 獨立 SDK consumer，真實元件 → AccessKit | 1 | 0 | 0 | [PASS](logs/sdk-consumer-final.txt) |
| workspace tests（54 套） | 2334 | 0 | 14 | [PASS](logs/workspace-test.txt) |
| 5 個修改的 workspace crates，Clippy 所有 targets/features、警告視為錯誤 | — | 0 | — | [PASS](logs/clippy-targeted-final.txt) |
| workspace fmt | — | 0 | — | [PASS](logs/fmt-final.txt) |
| workspace Clippy，所有 targets、警告視為錯誤 | — | 0 | — | [PASS](logs/workspace-clippy.txt) |
| SDK CPU profile，3/3 項檢查 | — | 0 | — | [PASS](logs/cpu.txt) |
| CPU profile 內的 acme-render-cpu 測試 | 87 | 0 | 1 | [PASS](logs/cpu-test.txt) |

CPU profile 另保存 [fmt](logs/cpu-fmt.txt) 與 [Clippy](logs/cpu-clippy.txt) 的實際命令及輸出尾段。首次完整 accessibility 檢查暴露了已移除控制項的焦點和一項未打開對話框的舊測試，兩者修正後全套 134 項通過。[首次完整檢查](logs/test-accessibility.txt)

## Gallery 驗收

以實際 Gallery 的 `Application::frame` 和 CPU renderer 產生 960 × 660、1× DPI 畫面。淺色與深色兩例均在 anchor 內按右鍵後點擊 More。初版從按鈕下緣開啟時，面板下緣太接近計數列，展示區從 170 調至 204 邏輯像素。最終畫面中，第二面板對齊 More 列，計數文字下移，啟用與停用項目均可辨識。Charts 頁的四色區段對應四列圖例。[調整前](evidence/submenu-before-spacing.png) · [淺色](evidence/submenu-light.png) · [深色](evidence/submenu-dark.png) · [Charts](evidence/chart-pie.png)

作者依專案 rubric 檢視，組構 5/5（父子面板與計數列分開）、可讀性 5/5（中英標籤與圖例完整）、色彩 4/5（停用文字較淡）、間距 4/5（浮層接縫緊湊）、互動 5/5（點擊子項及外部關閉均經事件測試）、設計一致性 5/5（使用 Gallery 現有主題和控制項）。加權 93/100，三張最終抽樣圖中發現 0 個未解的重大視覺缺陷。此分數為作者自評。初審回饋未提供獨立視覺評分。

每個場景暖機 5 幀後量 100 幀，debug `Gallery::frame` 的 p50/p95 為淺色子選單 30.859/32.969 ms、深色子選單 30.335/32.191 ms、Charts 16.962/22.006 ms。量測 Scene 建構，未計 CPU 光柵化、顯示或 GPU。暫存 driver、PPM 與逐行輸出均在 `target/roadmap-068/`。初次預覽輸出曾遇到 PPM 換行分割錯誤，後續 Charts 取樣曾引用 test-only 欄位；修正工具後重新擷取並檢視三張 PNG。[最終擷取與量測紀錄](logs/previews-verified.txt)

## Lead review fixes

**P1．子選單父項名稱與展開狀態已修正。** ContextMenu 的 Button、無點擊訊息的 Label，以及 DropdownMenu 的 Button 都以原始名稱 `More` 匯出。父項帶有 AccessKit 的 `HasPopup::Menu` 和主程式控制的 `expanded`。停用父項即使被指定也保持收合。父列保留原角色、動作與繪製的 `More  ▸`。SDK 測試檢查整棵測試樹都沒有裝飾箭頭，也另用含有相同尾碼的作者文字，驗證父項及葉項的原始名稱都能完整保留。[RED，3 項失敗](logs/review-fix-parent-red.txt) · [GREEN，3 項通過](logs/review-fix-parent-green.txt) · [元件繪製與動作，3 項通過](logs/review-fix-menu-green.txt)

- `crates/acme-widgets/src/overlay/popover.rs` 新增兩個公開方法。`Popover::submenu(key, anchor)` 建立帶指示符的父列，`Popover::submenu_label()` 讓另一個 crate 的 exporter 讀取原名。兩者沿用既有的具型別 `WidgetKey` 命名空間，只有該建構方法加上的一個指示符會被略過。這樣可同時支援 Button 與 Label，保留既有公開 struct literal，也不會替父項加上 Sidebar 的 selected/current 語意。`acme-core` 無新增 API。
- `crates/acme-ui/src/overlay/menu_panel.rs` 將父列放入同一種 Popover。收合時它僅包住 anchor，展開時才加入第二面板。一般葉項和純平面選單維持原結構。`crates/acme-accessibility/src/lib.rs` 在既有的父子語意映射中，只對這個 anchor 設定名稱及狀態。元件測試在 `context_menu_tests.rs`，對外測試在 `examples/sdk-consumer/tests/submenu_accessibility.rs`。CPU 重新產生的 960 × 660 淺色、深色子選單及 Pie Gallery 預覽均與初審前 PNG 逐位元組相同。[重繪](logs/review-fix-previews.txt) · [三張比對](logs/review-fix-preview-comparison.txt)

**P2．圖例色塊列為後續工作。** 各以一個名為 `Sales`、數值為 1 的切片建立 Pie 和 Donut，透過 `build_tree_update` 讀取 AccessKit 節點。兩張圖各匯出一個名稱恰為 `■` 且 `is_hidden() == false` 的 Label，另有完整的 `Sales — 1 (100%)` 圖例。現有 Label 沒有從可及性樹排除裝飾元素的機制。`LivePoliteness` 只控制變更通知。依初審指示，本次保留圖表實作。後續驗收應確認獨立色塊節點消失、可讀圖例完整、畫面仍顯示色塊。[Pie 與 Donut 匯出結果](logs/review-fix-swatch-probe.txt) · [待辦](../../status/todos.md)

**初審要求補充的設計取捨**

- `Popover::overlay_layout` 必須供不同 crate 的 Gallery 自訂 painter 呼叫。子面板有獨立的 layout 與局部 ID，單靠一般內容流的 snapshot 無法定位。此方法與 widget 的 paint/hit bridge 共用私有定位函式，將同一組邏輯座標的 layout 與 snapshot 交給呼叫端。若限制為 crate-private，Gallery 得複製定位與量測邏輯，繪製位置便可能與點擊位置分歧。
- `LayoutNode::hidden(id)` 保留關閉 Dialog 的位置識別，並以私有的負無窮大 max-width 記號告知 Taffy 使用 `Display::None`。這個值在有效尺寸範圍外。一般 `Length::px` 會正規化輸入。保留普通零寬、零高的 flex item 仍會產生 gap。新增欄位會破壞完整列舉欄位的公開 `LayoutNode` 或 `LayoutStyle` struct literal，新增 `LayoutKind` 變體則會破壞下游的 exhaustive match。記號只在 layout crate 解讀，呼叫端使用具名建構方法。

**修正版 gates**

計數包含各命令執行的 doctests，各列有重疊。SDK consumer 有獨立 manifest，workspace 結果不包含該套件。

| Gate | Passed | Failed | Ignored | 紀錄 |
|---|---:|---:|---:|---|
| workspace fmt | — | 0 | — | [PASS](logs/review-fix-fmt.txt) |
| workspace Clippy，所有 targets、警告視為錯誤 | — | 0 | — | [PASS](logs/review-fix-workspace-clippy.txt) |
| acme-ui，所有 features | 962 | 0 | 2 | [PASS](logs/review-fix-ui.txt) |
| acme-accessibility | 134 | 0 | 0 | [PASS](logs/review-fix-accessibility.txt) |
| 完整 SDK consumer（4 套） | 21 | 1 | 0 | [FAIL](logs/review-fix-sdk-consumer-all.txt) |
| acme-ui-gallery | 204 | 0 | 0 | [PASS](logs/review-fix-ui-gallery.txt) |
| acme-gallery | 47 | 0 | 1 | [PASS](logs/review-fix-gallery.txt) |
| workspace（54 套） | 2334 | 0 | 14 | [PASS](logs/review-fix-workspace.txt) |

完整 SDK consumer 唯一失敗為 `m06_clear_widget_focus_snippet_moves_focus_to_the_root`。測試在只有 Card 和 OK 按鈕的樹上對不存在的 ID 9999 要求焦點，並預期呼叫 `clear_widget_focus()` 前焦點曾經離開 root。068 B 的 exporter 會立即回到有效的 root，故前置斷言兩側都是 `#1`。這個案例與子選單、圖例均無關，依本輪範圍保留原測試與焦點行為。初審前只執行過單一子選單 consumer 測試。[首次失敗及斷言](logs/review-fix-sdk-consumer.txt) · [全部 22 項](logs/review-fix-sdk-consumer-all.txt)

## 範圍與交付

- 初審後指定的 8 個 gates 中，7 個 PASS，完整 SDK consumer 有 1 個失敗。人工繁體中文／注音 IME、螢幕閱讀器、真實視窗與 GPU 均為 `NOT_RUN`。Claude Opus 5.5 初審已完成，修正版待複核。
- 高階選單支援一層子選單。更深的級聯、子選單鍵盤導航、低階 Menu 的子面板與文字排印、向量圖表、真實 QR 編碼及平台 AccessKit adapter 均延後。
- 沒有 commit、push、release build、Cargo manifest 或 lockfile 變更。交付前比對全部 67 個原有未追蹤檔案的 SHA-256，全部與開始時一致。

## Lead integration fix (Claude Opus 5.5)

- `examples/sdk-consumer/tests/migration_snippets.rs` `m06`: the precondition focused synthetic `NodeId(9_999)` and expected it back as `TreeUpdate::focus`. Task B now falls back to the root for a focus that names no exported node, because AccessKit does not accept a dangling focus. The test now focuses the exported `OK` button, asserts that the synthetic ID falls back to the root, and then checks the `clear_widget_focus` snippet as before.
- `docs/guides/MIGRATION.md`: new row and section **M15**, covering the focus fallback and the closed `Dialog` layout and accessibility behaviour.
- `cargo test --locked --manifest-path examples/sdk-consumer/Cargo.toml`: **22 passed / 0 failed** ([log](logs/lead-fix-sdk-consumer.txt)).
