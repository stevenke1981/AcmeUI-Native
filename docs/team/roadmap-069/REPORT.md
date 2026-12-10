# ROADMAP 069 — IME preedit cursor、依賴清理、Stack 捲動範圍與主題色

**交付狀態為 BLOCKED。** B、C、D 的行為檢查已通過。A 的轉換與渲染已實作，正常 Cargo 建置在 `acme-platform` 出現 E0432，因為此套件未直接宣告已鎖定的 `unicode-segmentation 1.13.3`。任務只允許 B 修改 manifest，此依賴邊仍待授權。從工作樹直接執行 workspace 和 SDK consumer 都會在編譯階段停止。[平台診斷](logs/a-platform-build.txt) · [workspace](logs/workspace-test.txt) · [consumer](logs/sdk-consumer.txt)

基準為 `b38b64fadb753a4625440752e7d70610ef2c10b2`，分支為 `sdk/roadmap-069-ime-cursor-hygiene`。驗證對象是這個基準加上本次未提交的變更。執行模式依任務紀錄為 Codex CLI 0.174、gpt-6.2-astra、reasoning high、OpenAI API、single writer。Claude Opus 5.5 lead review pending。Windows x86_64 GNU、Rust/Cargo 1.88.0、Python 3.15.2；沿用已安裝的編譯器、Clippy、rustfmt 與鎖定套件。Debug/test 使用 `CARGO_PROFILE_DEV_DEBUG=0`、`CARGO_PROFILE_TEST_DEBUG=0`、`CARGO_INCREMENTAL=0`。基準追蹤檔案乾淨，本次寫入的報告、紀錄及 PNG 均位於 069 目錄。

## A．平台中立的組字游標

- `crates/acme-core/src/event.rs` 新增唯一的 core 公開型別 `PreeditCursor::{Hidden, Range { start, end }}`。兩個使用者是平台事件和文字輸入元件，共用 core 型別可讓兩者保持相同單位；轉換函式留在平台 crate 內。既有 core `ImeEvent` 已用 `GraphemeIndex`，本次保留其簽名。
- `crates/acme-platform/src/lib.rs` 在 winit 邊界做一次字素掃描。區間下界向下、上界向上貼齊；折疊游標向下貼齊並保持折疊；反向選取保留作用端；超長索引落在文字尾端。九筆資料涵蓋 ASCII、注音與聲調、漢字、ZWJ、組合音標、隱藏、反向、空字串和超界。初版把注音位元組範圍 3–8 原樣送出，測試預期字素範圍 1–3。[RED](logs/a-platform-red.txt) · [獨立編譯的測試執行檔，79/0/1](logs/a-platform-isolated-green.txt)
- `crates/acme-textinput/src/{lib,caret,preedit,render}.rs` 改用字素範圍繪製選取和游標。Hidden 保留組字文字、底線，以及跟隨組字尾端的捲動，移除插入游標和粗底線游標。反向選取的粗底線涵蓋完整選取，密碼欄每個來源字素只畫一個遮罩字元。FW-10 候選窗仍以已提交文字的插入點和實際捲動量定位。既有 committed-text cursor/selection 未更動。
- A 的必要 breaking surface 為 `PlatformEvent::ImePreedit::cursor`、`TextInputState::preedit_cursor`、`TextInputState::set_preedit`。兩個 Gallery 都能傳遞相同值。已更新 `apps/gallery/src/{dpi_tests,events/dispatch,events/ime}.rs`、`apps/acme-gallery/src/{mobile_list_item_tests,mobile_search_tests}.rs`、文字輸入的 unit/render/scroll/DPI/key-guard 測試，以及 `examples/sdk-consumer/tests/migration_snippets.rs`。新增 M16 和 CHANGELOG。[遷移說明](../../guides/MIGRATION.md#m16-ime-preedit-cursor-breaking-roadmap-069) · [CHANGELOG](../../CHANGELOG.md)
- 初次渲染紅燈重現 Hidden 仍有粗游標。調整一個沿用舊 byte helper 的內部測試後，文字輸入套件 190/0/0。這次完整文字輸入檢查在平台整合前執行。整合後的隔離測試也覆蓋密碼字素選取、IME key guard 和候選窗。[RED](logs/a-render-red.txt) · [文字輸入](logs/a-textinput-verified.txt)

## B．可及性依賴與後續拆分

- `Cargo.toml`、`crates/acme-accessibility/Cargo.toml` 移除未使用的 `accesskit_winit`。`crates/acme-accessibility/src/lib.rs` 說明由 host adapter 將 action request 送往 UI thread。`scripts/tests/test_accessibility_dependencies.py` 讀取 Cargo metadata，確認 bridge 保有 `accesskit` 且沒有 window adapter 依賴。1 個 Python 測試先失敗後通過。[RED](logs/b-red.txt) · [GREEN](logs/b-green.txt)
- 根 `Cargo.lock` 從 400 個 package 降至 343 個，移除 57 個，新增或升級 0 個。留下的 package 版本與 checksum 均相同。移除的兩條直接依賴邊來自 `acme-accessibility → accesskit_winit` 和 `futures-util → futures-macro`。移除的子樹包括各 OS 的 AccessKit adapter、AT-SPI、zbus、async 和舊版 Windows bindings。文字 diff 為 +25/−707；25 個新增文字行是 Cargo 去除多版本 Windows 套件引用的版本限定。獨立 consumer 的本機忽略 lockfile 已由 Cargo 同步。[workspace 依賴樹](logs/b-workspace-tree.txt) · [consumer 依賴樹](logs/b-consumer-tree.txt)
- 後續可以把 `WindowId`、`PlatformKey`、`PlatformEvent` 的定義移到不依賴 winit/wgpu 的輸入事件模組；`acme-platform` 保留原路徑的 re-export 和 winit 轉接。`AccessibilityAdapter::{handle_request,route_action}` 回傳 `Vec<PlatformEvent>`，因此需保持型別身分、variants 和欄位相容。文字輸入的 `handle_key` 及 `handle_keyboard_shortcut` 也公開接受具體的 `Clipboard`。它包含 arboard 連線及鎖，應讓平台繼續持有實作，再引入文字剪貼簿 trait 與相容入口。直接換成 trait 可能破壞函式指標與 `Option<&Clipboard>` 的呼叫端。此輪未搬移型別或更動這些公開簽名。

## C．有 padding 的 scrolling Stack

`crates/acme-layout/src/lib.rs` 的測試放入一寬一高兩個絕對定位子項，共用原點 (3, 5)。兩者的最遠邊是 (143, 125)。先以「不含尾端 padding」為反證，實測結果 (154, 142) 使其失敗。改為驗證右側 11、底部 17 均包含後即通過。**065 假說成立。** 正式程式只更新註解及局部變數名；沒有數值演算法或公開 API 改動。[反證](logs/c-null-red.txt) · [回歸測試](logs/c-green.txt)

## D．浮水印與狀態色

- `crates/acme-ui/src/foundations/watermark.rs` 保留 `watermark(text)`、公開 `color` 欄位與 `.color(...)`；預設改取淺色主題的 muted foreground。新增 `watermark_with_theme(text, &theme)` 供 host 在建構時傳入當前主題。Overlay Gallery 在每次建構使用它，所以切換主題會更新墨色。兩個入口均保留 30% 預設透明度和原有版面。測試比較 light/dark、明確 override 與相同的 LayoutNode，source guard 也涵蓋 watermark。[預設色 RED](logs/d-watermark-red.txt) · [7 項 watermark 測試](logs/d-watermark-green.txt) · [source guard](logs/d-guard-green.txt)
- `crates/acme-ui/src/lib.rs` 的私有 `contrasting_fg` 依序選可達 4.5:1 的前景與中性表面 token。12 個註冊主題 × 2 種模式 × 4 種狀態共 96 組，其中 84 組採 token。Nord、Solarized、Gruvbox、One Dark 淺色模式的 success、warning、info 共 12 組需要黑白後備；測試逐組確認選到對比最高的端點。高階色彩解析的公開簽名維持原樣。[原行為 RED](logs/d-ink-red.txt) · [12 組實測例外](logs/d-ink-all-neutral-probe.txt) · [GREEN](logs/d-ink-green.txt)
- 其餘修改為 `crates/acme-ui/tests/source_guards.rs`、`apps/acme-gallery/src/main.rs`。展示以 960 × 660、1× DPI 產生 CPU 畫面。在兩種 Nord 模式，DRAFT 都完整顯示在浮水印面板內，切換主題後水平位置與行高一致。headless 測試在展示區邊界內核對實際 glyph 和 alpha。作者檢視兩張圖的組構、標題可讀性、色彩、間距、兩態連續性與 Gallery 一致性依序為 5/5/4/5/4/5，依權重為 93/100；浮水印刻意比周圍控制文字淡。獨立視覺審查 pending。[淺色 PNG](evidence/watermark-light.png) · [深色 PNG](evidence/watermark-dark.png)
- 隔離建置以 Gallery 的實際 `frame` 加 CPU renderer 產圖。每態暖機 5 幀、量 100 幀，light p50/p95 為 29.403/33.568 ms，dark 為 47.916/64.722 ms。量測 Scene 建構，同機另有建置工作，兩筆不作效能改善比較。[擷取與量測](logs/preview-isolated.txt)

## 正常 Cargo gates

以下計數為該命令的 passed / failed / ignored；編譯中止時，Rust 測試執行數為 0。每個連結保存命令、exit code 與輸出尾段。

| Gate | 結果 | 數量或原因 |
|---|---|---|
| [acme-core](logs/test-acme-core.txt) | PASS | 94 / 0 / 0 |
| [acme-platform](logs/test-acme-platform.txt) | BLOCKED | 缺直接依賴，exit 101 |
| [acme-textinput](logs/test-acme-textinput.txt) | BLOCKED | 平台編譯中止，exit 101 |
| [acme-accessibility](logs/test-acme-accessibility.txt) | BLOCKED | 平台編譯中止，exit 101 |
| [acme-layout](logs/test-acme-layout.txt) | PASS | 23 / 0 / 0 |
| [acme-widgets](logs/test-acme-widgets.txt) | PASS | 224 / 0 / 0 |
| [acme-ui --all-features](logs/test-acme-ui.txt) | PASS | 964 / 0 / 2 |
| [acme-ui-gallery](logs/test-acme-ui-gallery.txt) | BLOCKED | 平台編譯中止，exit 101 |
| [acme-gallery](logs/test-acme-gallery.txt) | BLOCKED | 平台編譯中止，exit 101 |
| [修改的 9 個 crates 的 Clippy](logs/clippy-targeted.txt) | BLOCKED | all-targets/all-features，exit 101 |
| [workspace fmt](logs/fmt-final.txt) 及 [consumer fmt](logs/consumer-fmt.txt) | PASS | 各 exit 0 |
| [可獨立編譯的 4 個 crates 的 Clippy](logs/clippy-independent.txt) | PASS | core、layout、widgets、UI，all-features/all-targets |
| [workspace tests](logs/workspace-test.txt) | BLOCKED | 平台編譯中止，exit 101 |
| [workspace Clippy](logs/workspace-clippy.txt) | BLOCKED | all-targets，exit 101 |
| [SDK consumer --locked](logs/sdk-consumer.txt) | BLOCKED | 平台編譯中止，exit 101 |
| [SDK CPU profile](logs/cpu.txt) | PASS | 3 / 3；[CPU 測試](logs/cpu-test.txt) 87 / 0 / 1 |
| [check_package.py](logs/package.txt) | FAIL | 靜態 manifest PASS，14 個套件均因未提交修改被拒絕 |
| [check_package.py --allow-dirty](logs/package-working-tree.txt) | PASS | 14 / 14 封裝與授權檔檢查 |

**隔離診斷。** 為驗證候選實作，以僅存在於 `target/roadmap-069/` 的編譯器參數將已鎖定的 rlib 傳給 `acme-platform`。這些執行沒有改動 workspace manifest 或全域 Cargo 設定。workspace 執行到 doctest 前有 2340 / 0 / 9；rustdoc 另提供相同依賴後，14 個 doctest 套組共 2 / 0 / 5。合計候選程式 2342 / 0 / 14。Overlay Gallery 206 / 0 / 0，包含隱藏游標的 host 事件和浮水印主題切換。以 consumer 自己的 rlib 建置，獨立 SDK consumer 為 23 / 0 / 0，涵蓋 M16。正常 Cargo gates 仍以前表為準。[workspace](logs/workspace-isolated.txt) · [doctests](logs/doctests-isolated.txt) · [Gallery](logs/gallery-isolated-green.txt) · [SDK consumer](logs/sdk-consumer-isolated-final.txt)

人工 Windows 注音／繁體中文 IME、螢幕閱讀器、真實視窗、GPU 均為 **NOT_RUN**。本次沒有 commit、push 或 release build。PPM、完整輸出、編譯器測試工具與建置產物在 target 目錄；報告證據目錄只有兩張 PNG。

## Lead integration (Claude Opus 5.5)

- Authorised and added `unicode-segmentation.workspace = true` to `crates/acme-platform/Cargo.toml`. The winit boundary now splits graphemes, and the crate was already a locked workspace dependency of `acme-textinput`. The lockfile only gains a dependency edge, with no new or upgraded package.
- Reviewed the `preedit_cursor` byte-to-grapheme conversion: range endpoints round outward, a caret rounds down, reversed ranges keep their direction, and offsets are clamped.
- Accepted task C as a documented, pinned behaviour: absolutely positioned Stack children count toward the padded extent. Accepted the 12 black/white fallbacks in task D, pinned by tests.
- Gates on the integrated tree:
  - `cargo fmt --all -- --check`: PASS
  - workspace `clippy --all-targets -D warnings`: PASS
  - `cargo test --workspace`: **2342 passed / 0 failed / 14 ignored**
  - sdk-consumer `--locked` tests: **23 passed / 0 failed**; its clippy: PASS
  - `verify_sdk --profile cpu`: 3/3 PASS
  - `check_package --allow-dirty`: PASS (14 libraries)
  - `scripts/tests` unittest: 14 OK
