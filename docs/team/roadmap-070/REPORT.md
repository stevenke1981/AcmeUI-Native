# ROADMAP 070 — 選單鍵盤導覽與裝飾標籤

ContextMenu 與 DropdownMenu 現在都能以穩定的項目 key 導覽並啟動動作。Pie、Donut 的 AccessKit 圖例保留名稱、值與百分比，裝飾色塊不會匯出為獨立標籤。P1 修正後，workspace 共 **2349 passed / 0 failed / 14 ignored**，外部 SDK consumer **24/0/0**。[合約](BRIEF.md) · [Lead review fixes](#lead-review-fixes)

## 執行與相容性

- 執行模式為 Codex CLI 0.174、`gpt-6.2-astra`、reasoning high、OpenAI API、single writer。測試對象為分支 `sdk/roadmap-070-menu-keyboard-decorative` 上的未提交工作樹，基底 SHA 為 `77bf75ef5faa674d1d4fde5f269ad516984fb743`（`77bf75e`）。Claude Opus 5.5 已接受 B；A 依 P1 決議改為 Label 欄位，待複審。
- 環境檢查 **PASS**。Windows 11 Pro、PowerShell 7.7、Rust/Cargo 1.88.0、rustfmt 1.8.0、Clippy 0.1.88、Python 3.15.2。沿用專案 toolchain 與已鎖定相依套件，沒有安裝項目。Cargo gate 使用 debug/test profile，設定 `CARGO_PROFILE_DEV_DEBUG=0`、`CARGO_PROFILE_TEST_DEBUG=0`、`CARGO_INCREMENTAL=0`。
- 舊的 `Label { ... }` 完整 struct literal 需加上 `decorative: false`，既有建構函式預設提供此值。此項 source-breaking 變更已列入 M17 與 CHANGELOG，並有外部 SDK consumer 編譯測試。選單 API 維持 additive；workspace 與 consumer 皆沿用既有 manifests 和 lockfiles。[M17 遷移說明](../../guides/MIGRATION.md#m17-decorative-labels-breaking-for-struct-literals-roadmap-070) · [Changelog](../../CHANGELOG.md)

## A — 裝飾標籤

- **公開 API**。`acme-widgets/src/foundations/label.rs` 在 `Label` 上保存 `pub decorative: bool`，且 `PartialEq` 比對此值。可用 `label_builder("■").color(ink).decorative().build()` 明確設為裝飾。下游收到單一 `WidgetNode::Label`。
- **匯出與識別**。`acme-accessibility/src/{lib,structure,typed_actions}.rs` 在匯出與計算名稱時讀取欄位。裝飾 Label 仍取得原有 layout ID，AccessKit 略過該節點，可點容器、樹列與表頭的名稱也略過其文字。整棵樹只有裝飾時，AccessKit 收到必要的空根節點。
- **測試**。`acme-accessibility/src/tests_container_actions.rs` 有 1 個新回歸測試，涵蓋 sequential/retained 匯出、父名稱、後續 Label ID、layout 相等、焦點回根與全裝飾根。`chart_accessibility.rs` 另有 1 個跨 crate 測試，直接將兩種 chart builder 的結果送入 `build_tree_update`。初版確實讀到 `["PieChart — 1 slices", "████████████████████", "■", "茶 — 1 (100%)"]`，完成後兩張圖各只保留一個完整圖例名稱。以相同視窗尺寸、捲動定位和 CPU renderer 重繪 960×660 Charts Gallery，整張 PNG 與 068 基準逐位元組相同。[API RED](logs/a-red.txt) · [API GREEN](logs/a-green.txt) · [Charts RED](logs/a-chart-red.txt) · [Charts GREEN](logs/a-chart-green.txt) · [像素比對](logs/a-chart-pixels.txt)

### acme-ui 字元標籤稽核

逐一檢查固定符號、重複字元、由變數產生的圖示，以及符號和文字共用 Label 的位置。判斷以該字元是否提供獨立資訊為準。

| 位置 | 決定與理由 |
|---|---|
| `charts/slice_markers.rs`，Pie、Donut 共用 | 將 `■`、比例 `█`、補位 `░` 與空資料的後備 `█` 標為裝飾。逐列數值、百分比、標題和 Donut 中央文字都保留。 |
| `foundations/timeline.rs`、`inputs/tree_select.rs` | 固定圓點 `●` 與縮排用空白為裝飾；事件標題、說明、時間及樹項名稱照常匯出。 |
| `layout/breadcrumb.rs`、`layout/resizable.rs`、`desktop/resize_handle.rs` | 預設路徑分隔符 `/`、面板間的 `⋮/⋯` 和分隔線 `║/═` 為裝飾。其他使用者提供的 breadcrumb 分隔文字仍然可讀。 |
| `charts/area_chart.rs`、`charts/scatter_chart.rs` | 面積條與名稱、數值共用一個 Label；散點標記與座標共用一個 Label。保留完整資料列。 |
| `overlay/menu_panel.rs`、`layout/{sidebar,navigation_menu,anchor,pagination}.rs`、`desktop/{sidenav,menubar}.rs`、`inputs/{radio_cards,checkbox_cards}.rs` | 子選單箭頭沿用 068 的 popup／expanded 與乾淨名稱。其他前綴與選取狀態、項目名稱或具操作意義的按鈕共用文字。沒有整列隱藏。 |
| `foundations/{collapsible,accordion,list,indicator,drag_region}.rs`、`browser/{carousel,lightbox}.rs`、`inputs/{select,multi_select}.rs` | 保留展開、勾選、狀態、拖曳提示、目前投影片、關閉的媒體入口、選單開口及移除項目的提示。單獨的 DragRegion 也可能只顯示握把。 |
| `foundations/kbd_combo.rs`、`inputs/{time_picker,date_range_picker,mentions,password_input}.rs` | `+` 表示組合鍵、`:` 分隔時分、`→` 表示範圍方向、`@` 是提及語法，密碼圓點代表遮蔽的內容。全部保留。 |
| `inputs/{search_input,form_message,text_field,form_field,icon_button}.rs`、`mobile/{search_bar,mobile_banner}.rs`、`foundations/{alert,banner,result}.rs`、`overlay/{toast,notification}.rs` | 搜尋圖示可能是唯一搜尋提示；tone、成功、錯誤等圖示傳達狀態，警告前綴也可能與訊息共用文字。保留。 |
| `overlay/{drawer,modal,fullscreen,about_dialog,speed_dial}.rs`、`mobile/{mobile_drawer,mobile_action,mobile_list_item,bottom_nav}.rs`、`desktop/{title_bar,status_tray,command_bar}.rs`、`foundations/{icon,empty_state}.rs` | 保留開啟、關閉、應用程式識別、狀態與作者指定的圖示。AppBar、InputGroup 等任意 child、日期／分頁／移轉操作按鈕也保留作者的文字。空內容或零字元佔位沒有可分類的 glyph。 |

## B — 選單與 Gallery

- **公開 API**。`acme-ui::overlay` 新增 `MenuIntent::{Next, Previous, First, Last, OpenSubmenu, CloseSubmenu}` 與 `MenuFocus { item, submenu }`，兩欄都是 `Option<WidgetKey>`。ContextMenuBuilder、ContextMenuOverlayBuilder、DropdownMenuBuilder、DropdownSubmenuBuilder 都提供 `navigate(current, intent)`、`activate(current)`、`keyboard_focus(state)`。前兩者是純查詢；最後一個把 host 的狀態套用到下一次建樹。相同面板內的項目 key 應唯一，不同面板可以重用 key。
- **規則**。`overlay/{menu_keyboard,menu_panel,context_menu,dropdown_menu,mod}.rs` 共用同一套面板選擇與搜尋。Next/Previous 循環，略過停用項目與分隔線；無焦點或 key 過期時分別由首／尾項開始。開子選單選第一個可用子項，關閉回父項，全部停用也能退出。關閉的選單、過期的子面板、停用或不存在的項目不會回傳動作。每次查詢最多線性掃描一層，不配置候選清單。
- **繪製與相容性**。可操作項目直接使用 2 px 的 `ColorToken::Ring` 邊框，沒有 handler 的 ContextMenu Label 使用零 padding 的 Interactive Card 焦點框，仍然保留 Label 與 submenu anchor 的身分。只對可見面板中明確指定的焦點繪製。測試獨立重建既有 ContextMenu、DropdownMenu 的完整預設樹，再與普通 builder 及空焦點兩種輸出比對。
- **實際 host**。`apps/acme-gallery/src/{context_menu,main,overlay_preview}.rs` 以 F6/F7 開啟並捲動至對應範例。上下鍵、Home/End 移動焦點，Right 進子選單，Left/Escape 先退出子層、再關主選單。Enter/Space 共用原有 typed message，忽略按住產生的重複啟動。Ctrl/Alt/Meta 與 IME 組字期間不觸發選單動作。兩個範例共用彈出面板的繪製／點擊幾何；Dropdown 範例明確預留雙語項目的寬度。
- **測試與迭代**。`overlay/menu_keyboard_tests.rs` 新增 3 個測試，`apps/acme-gallery/src/context_menu_tests.rs` 新增 2 個完整 host 測試。初次執行時 API 缺失且第一次 Escape 直接關閉整個 ContextMenu。初次預覽也顯示 Dropdown 面板偏窄、子列靠近視窗下緣。調整範例間距、寬度與位置後，明暗兩態皆從實際 Scene 核對子列的 2 px 焦點框、可視範圍、相同 hit rectangle 與點擊訊息。[API RED](logs/b-red.txt) · [host RED](logs/b-host-red.txt) · [導覽 GREEN](logs/b-nav-final.txt) · [host GREEN](logs/b-gallery-final.txt) · [Gallery 全套](logs/test-ui-gallery-final.txt)

## Gallery 預覽

以下三張 PNG 都來自實際 Gallery 的 `event`、`frame` 與 CPU renderer。影像為 920×540、1×，可重現的入口是 `python docs/team/roadmap-070/headless.py preview`。另兩個模式 `charts` 與 `chart-pixels` 分別執行跨 crate 匯出測試與像素基準比對。Python 只使用標準函式庫，臨時編譯、PPM 與完整輸出均在 `target/`。[Context 淺色父項](evidence/context-light.png) · [Context 深色子項](evidence/context-child-dark.png) · [Dropdown 淺色子項](evidence/dropdown-child-light.png)

| 主代理視覺自評 | 分數 | 最終預覽與互動觀察 |
|---|---:|---|
| 構圖／層級 | 5/5 | 鍵盤開啟的 Context 面板在 trigger 下方，兩種子面板皆接在父列右側。 |
| 可讀性 | 4/5 | 中英文與捷徑在 1× 均可辨認，次要文字沿用 Gallery 較小的字級。 |
| 色彩／對比 | 5/5 | 兩個主題都有單一焦點框，停用、普通、焦點三種狀態可辨。 |
| 間距／細節 | 4/5 | 最終子列完整可見；Gallery 在收合的 Dropdown 下保留展示區空間。 |
| 互動／連續性 | 5/5 | 框跟隨目前面板，返回父項與按鍵後點擊均通過。 |
| 與既有 Gallery 一致性 | 5/5 | 使用既有主題 ring、Card 與 Button 語彙。 |

自評 **94/100**，所有分項至少 4/5，這三態未發現未解的嚴重視覺／操作問題。每態暖機 5 幀後量測 40 次 `Gallery::frame`；淺色父項 p50/p95 為 29.804/30.051 ms，深色子項 29.620/29.887 ms，淺色 Dropdown 子項 28.487/29.789 ms。數值只涵蓋此機的 Scene 建構，當時有並行 gate，不作效能提升或原生顯示幀率主張。[擷取、幾何與時間](logs/preview-final.txt)

## 初次送審 gates（P1 修正前）

計數為 passed / failed / ignored，同一測試可能出現在多個 gate，因此各列不相加。每份 log 包含原指令、exit code 與輸出尾段。

| Gate | 結果 |
|---|---|
| [acme-widgets](logs/test-widgets.txt) | PASS · 224 / 0 / 0 |
| [acme-accessibility](logs/test-accessibility.txt) | PASS · 135 / 0 / 0 |
| [acme-ui --all-features](logs/test-ui.txt) | PASS · 967 / 0 / 2 |
| [acme-ui-gallery](logs/test-ui-gallery-final.txt) | PASS · 208 / 0 / 0 |
| [acme-gallery](logs/test-gallery.txt) | PASS · 47 / 0 / 1 |
| [五個套件 Clippy](logs/clippy-targeted-final.txt) | PASS · all-targets、all-features、0 warnings |
| [workspace fmt](logs/fmt-final.txt) | PASS · exit 0 |
| [workspace tests](logs/workspace-test.txt) | PASS · 2348 / 0 / 14，54 個測試套組 |
| [workspace Clippy](logs/workspace-clippy.txt) | PASS · all-targets、0 warnings |
| [SDK consumer --locked](logs/sdk-consumer.txt) | PASS · 23 / 0 / 0 |
| [SDK CPU profile](logs/cpu.txt) | PASS · 3 / 3；內含 CPU crate 測試 87 / 0 / 1 |

本期支援一層子選單；typeahead、menubar 與低階 Menu 巢狀面板屬合約範圍外。

## Lead review fixes

Claude Opus 5.5 已接受 B 的選單鍵盤導覽。A 的 P1 修正已實作，待 lead 複審。

- `LabelBuilder::decorative()` 現在設定 Label 本身的欄位。六個 acme-ui 檔案的 11 個裝飾標記位置全部沿用。刪除初版的 `build_decorative()`、`DecorativeLabelScope`、`is_decorative_label` 及其特例，`WidgetNode::key()`、view bridge 與 Gallery retained 測試均恢復通用路徑。沒有新增 acme-core 公開 API。
- 單一葉節點的回歸測試先在舊實作失敗（0 passed / 1 failed），改為欄位後通過（1/0）。同一測試驗證三種建構方式的預設值、相等性、layout、retained tree 與實際命中目標。AccessKit 測試也驗證第一個子項是裝飾標籤時，樹列仍取得後續文字的名稱。[RED](logs/review-fix-red.txt) · [GREEN](logs/review-fix-green.txt) · [AccessKit](logs/review-fix-accessibility.txt)
- M17 說明外部程式如何補上 `decorative: false`。新增的外部 consumer 測試同時編譯完整 struct literal 與裝飾標籤 builder。這兩個新測試使 workspace 和獨立 consumer 各增加 1 個通過項目。[M17](../../guides/MIGRATION.md#m17-decorative-labels-breaking-for-struct-literals-roadmap-070) · [Consumer 測試](../../../examples/sdk-consumer/tests/migration_snippets.rs)
- 透過實際 Gallery CPU renderer 重繪 960×660 Charts 預覽，與 ROADMAP 068 的 PNG 逐位元組相同。Pie 和 Donut 的匯出測試均保留完整圖例文字。另重繪三個已驗收的 Overlay 狀態，3/3 PNG 與初次送審的影像逐位元組相同。[Charts PNG](logs/review-fix-chart-pixels.txt) · [Pie / Donut 匯出](logs/review-fix-charts.txt) · [Overlay 重繪](logs/review-fix-overlay-previews.txt) · [3 張 PNG 比對](logs/review-fix-png-compare.txt)

| 修正後 gate | 結果（測試欄依序為 passed / failed / ignored） |
|---|---|
| [workspace fmt](logs/review-fix-fmt.txt) | PASS，exit 0 |
| [workspace Clippy](logs/review-fix-clippy.txt) | PASS，all-targets，0 warnings |
| [五個套件 Clippy](logs/review-fix-clippy-targeted.txt) | PASS，all-targets、all-features，0 warnings |
| [workspace tests](logs/review-fix-workspace.txt) | PASS，2349 / 0 / 14，54 個測試套組 |
| [acme-widgets](logs/review-fix-widgets.txt) | PASS，225 / 0 / 0 |
| [acme-accessibility](logs/review-fix-accessibility.txt) | PASS，135 / 0 / 0 |
| [acme-ui --all-features](logs/review-fix-ui.txt) | PASS，967 / 0 / 2 |
| [acme-ui-gallery](logs/review-fix-ui-gallery.txt) | PASS，208 / 0 / 0 |
| [acme-gallery](logs/review-fix-gallery.txt) | PASS，47 / 0 / 1 |
| [SDK consumer --locked](logs/review-fix-consumer.txt) | PASS，24 / 0 / 0 |
| [SDK CPU profile](logs/review-fix-cpu.txt) | PASS，3 / 3 個步驟，內含 Rust 測試 87 / 0 / 1 |

自動化 gates 全數通過，沒有 BLOCKED 項目。手動繁體中文 IME、螢幕閱讀器、實體視窗與 GPU 檢查皆為 **NOT_RUN**。驗證使用 debug/test profile，工作樹留待複審，未提交或推送。

## Lead verification (Claude Opus 5.5)

- Task B was accepted after review. For Task A, I rejected the Popover-wrapper design and chose a `pub decorative: bool` field on `Label` (MIGRATION M17). I re-reviewed the redesign: the wrapper, `DecorativeLabelScope` and `is_decorative_label` are gone.
- Gates on the final tree:
  - `cargo fmt --all -- --check`: PASS
  - workspace clippy `-D warnings`: PASS
  - `cargo test --workspace`: **2349 passed / 0 failed / 14 ignored**
  - sdk-consumer, run as CI does (root `Cargo.lock` seeded): **24 passed / 0 failed**; its clippy: PASS
  - `verify_sdk --profile cpu`: 3/3 PASS
