# AcmeUI-Native 加強優化 Checklist

- 稽核日期：2026-11-10（Asia/Taipei）
- 來源 SHA：`7171d4b2d492f44075cbe029f3ee037a2d5188d4`（`master`，PR #32 合併後）
- 工作樹狀態：dirty（既有未追蹤的 `docs/team/roadmap-012/evidence/`、`result_*.md`、`.sites-runtime/`；本次僅新增本文件與稽核 brief）
- CI 證據：同一 SHA 的 `CI`（run 42633662227）與 `CPU renderer evidence`（run 42633662154）皆為 success，已於本次以 `gh run view` 核對 job 級結果
- 本次未執行：本機 workspace 測試、真實 GPU、Windows 注音 IME、物理 DPI／觸控、螢幕閱讀器（皆 NOT_RUN）
- 分類約定：**OBSERVED**＝現行程式直接可見；**TRACKED**＝專案文件已明確記載的限制；**HYPOTHESIS**＝需量測或重現才會定論；**NOT_RUN**＝未執行

> **2026-11-26 重新查核（ROADMAP 065，來源 SHA `354aabe`，僅讀程式碼、未執行 GPU／IME／螢幕閱讀器）：** 下方各項的行號與敘述為 `7171d4b` 當時的狀態，多數已位移或過時；以本表為準，細節見 [`../team/roadmap-065/REPORT.md`](../team/roadmap-065/REPORT.md)。
>
> | 狀態 | 項目 |
> |---|---|
> | 已修正（清單未更新） | A1（`e0dcd42`，GPU 回歸測試為 `#[ignore]`，CI 未跑）、A4（`4ec4add`）、A6（`e0dcd42`）、B2（`ac1c3fb`）、E3（ROADMAP 030）、E4（ROADMAP 040） |
> | 本批次處理 | C5 四處灰色字（watermark 與 `contrasting_fg` 未處理）、C6、D1 |
> | 部分完成 | C2（LiveRegion 已接上；VisuallyHidden 未處理）、C4（已有 `on_select_day`，但 payload 只有日、預設路徑仍無訊息）、E5（只剩 charts） |
> | 仍未解 | A2、A3、A5、B1、B3、B4、B5、B6、C1、C3、D3、D4、D5、E1、E2、E6 |
> | 需主人決策 | D2 |
>
> B 區的驗收條件目前多數無法量測：repo 內沒有配置量計數器、沒有含 layer 或 scroll 的 benchmark 情境、沒有 wgpu benchmark；B6 的「CI 門檻」與 `docs/guides/BENCHMARKS.md` 的結論相抵觸。動手優化前須先補量測工具。

> 原則：只列「現在還能更好」的項目。ROADMAP 011–018 已完成的 retained 失效傳播、atlas LRU／starvation、GPU fractional clip、mobile card/progress/loader/search/chip 不再重列為缺失。

---

## A. P1｜正確性與可靠性（先做，會影響使用者可見行為）

- [ ] **A1. 修正「略過 GPU 幀導致一次性 glyph upload 遺失」**
  - 證據：OBSERVED／HYPOTHESIS 混合。`crates/acme-render-wgpu/src/renderer/frame.rs:52-61` 在 surface 取得失敗時，於 `:71-84` 的 atlas upload 之前就 return；`crates/acme-text/src/lib.rs:242-265` 一旦 CPU atlas 命中就不再產生 upload；`crates/acme-platform/src/lib.rs:1876` 對 `Skip` 也清 `dirty`，未安排重試。
  - 影響：Timeout／Occluded 之後新增的文字可能缺字，或整幀停在舊內容。
  - 驗收：注入 Timeout／Occluded／Outdated；第一幀加入新 glyph、第二幀 CPU atlas 命中，恢復後不需清 atlas 或額外輸入即完整繪出最新 Scene。保留 RED log 與對應 regression 名稱。
- [ ] **A2. GPU 補上 group opacity（BeginLayer 參數）**
  - 證據：OBSERVED。`crates/acme-render-wgpu/src/batch.rs:116-122` 只累加 `layer_depth`，忽略 `BeginLayer` 的 opacity；`crates/acme-render-wgpu/src/draws.rs:9-37` 的 batch descriptor 不帶 layer／opacity；CPU 端 `crates/acme-render-cpu/src/lib.rs:645-659` 已做 layer 合成。相同 Scene 在兩個後端語意不一致。
  - 驗收：兩個重疊圖形＋巢狀 layer 的 CPU／GPU 像素比對（容差事先寫明）；不得只用「各 primitive 乘 opacity」冒充 group opacity（會讓重疊區變暗兩次）。
- [ ] **A3. 接上真正的 AccessKit 平台 adapter**
  - 證據：TRACKED。`docs/status/todos.md:51` 明列未完成；`crates/acme-accessibility/src/lib.rs:239-253` 的 `handle_request` 只有文件說明，`crates/acme-platform` 與 `apps/` 皆無 `accesskit_winit` 使用點（grep 無命中）。另 `:273` 在缺 bounds 時靜默回 `(0,0)`。
  - 驗收：平台層把 ActionRequest 轉到 UI 執行緒並依序派送事件；缺 bounds 時有可觀測的診斷而非假座標；附 Windows Narrator／NVDA 實機步驟與人工簽核欄（未簽核前狀態維持 NOT_RUN）。
- [ ] **A4. 統一 Scene 結構驗證（clip 與 layer 一致）**
  - 證據：OBSERVED。`crates/acme-core/src/scene.rs:432-447` 只驗 clip 平衡；CPU 在 `crates/acme-render-cpu/src/lib.rs:590-618` 另驗 layer；GPU `batch.rs:121` 對多餘 `EndLayer` 用 `saturating_sub` 默默吞掉。
  - 影響：同一個 malformed Scene 在 CPU 被拒、在 GPU 被畫出，行為依後端而異。
  - 驗收：共用 preflight 契約涵蓋 clip／layer 的 underflow 與未閉合；CPU／GPU 對同一批 malformed commands 一致拒絕，且在任何資源更新前完成檢查。CPU 專屬的 allocation budget 保留。
- [ ] **A5. 讓 `max_lines` 真正生效或被移除**
  - 證據：OBSERVED。`crates/acme-widgets/src/lib.rs:568-573` 把 `max_lines` 放進 `TextMeasureSpec`，但 `crates/acme-layout/src/lib.rs:326-338` 的量測完全不讀它；`crates/acme-widgets/src/lib.rs:624` 還傳 `Some(1)`，等於靜默失效的公開 API。
  - 驗收：明確定義 `None`／`0`／`1`／`N` 語意；對顯式換行、窄寬換行、CJK、emoji，layout 高度與實際繪出行數一致；若要新增 truncation/ellipsis API，先寫 ADR。
- [ ] **A6. 正規化 `background_poll_interval`**
  - 證據：OBSERVED（影響為 HYPOTHESIS）。`crates/acme-platform/src/lib.rs:344-348` 允許任意 `Duration`，`:619-639` 直接 `now + interval`；零值會形成忙迴圈，極大值有加法溢位風險。
  - 驗收：抽出純 deadline policy，覆蓋 zero／正常／極大／動態變更／Some→None；使用 checked arithmetic 或明示降級；native idle smoke 證明沒有非預期持續喚醒。

## B. P2｜效能（一律先量測，再改；不得憑感覺宣稱加速）

- [ ] **B1. Layout 每幀重建 Taffy tree**
  - 證據：OBSERVED。`crates/acme-layout/src/lib.rs:250-269` 與 `:302-304` 每次 `compute` 都新建 `TaffyTree` 與 ID map；`:369` 另複製文字 context。保留 `NodeId` 不等於保留 Taffy 快取，純 paint 更新仍付全額建樹成本。
  - 驗收：先量 no-op、paint-only、單葉 resize、keyed reorder 四種情境的建樹時間與配置量（用 `acme-benchmark` 既有的 methodology，見 `docs/guides/BENCHMARKS.md`）；採最小快取方案後 `LayoutSnapshot` 與現行 oracle 完全一致，且 no-op 建樹配置量有可重現的下降。
- [ ] **B2. 巢狀 scroll 的 `descendant_extent` 重複遞迴**
  - 證據：OBSERVED。`crates/acme-layout/src/lib.rs:422-449` 對每個 `Overflow::Scroll` 節點再遞迴整棵子樹；深層巢狀可退化為平方級訪問量。
  - 驗收：改為 bottom-up 累積 subtree extent，以訪問計數測試證明每節點固定次數；nested Scroll／Stack／overflow 的 `ScrollMetrics` 與現行結果逐值相同。
- [ ] **B3. 文字 shaping 與量測的重複工作**
  - 證據：HYPOTHESIS。`crates/acme-text/src/lib.rs:167-205` 每次 shape 都新建 Buffer、glyph vectors 與 HashSet；`:220-226` 純量測也建完整 `TextLayout`；layout 量測後 Gallery 又自行 shape 一次（`apps/acme-gallery/src/main.rs:1755` 附近）。
  - 驗收：先記錄每幀 shape 次數與配置量；再以有界快取降低重複工作；測試必須覆蓋字型樣式、寬度、wrap、DPI 變更都讀不到 stale layout。
- [ ] **B4. CPU layer 每次配置全畫面 buffer**
  - 證據：OBSERVED。`crates/acme-render-cpu/src/lib.rs:645-659` 每個 `BeginLayer` 配置整張 framebuffer，`EndLayer` 再掃全張；即使內容只占小區域也如此。已有 allocation budget，缺的是重用／damage region。
  - 驗收：比較小區域／全畫面／巢狀 layer 的 allocation bytes 與合成像素數；採 buffer 重用或 bounded damage region 後，goldens 逐位元相同且 budget 仍生效。
- [ ] **B5. GPU 每幀 scratch 與 image 重用搜尋**
  - 證據：OBSERVED。`crates/acme-render-wgpu/src/renderer/frame.rs:74,92-100` 每幀新建 upload set、batches、instance vectors；`crates/acme-render-wgpu/src/renderer/scene_images.rs:55-64` 每張新 revision 線性掃描 resident images（多張圖同時更新接近平方）。
  - 驗收：固定 Scene 暖機後量測配置次數／bytes 與 comparison count；重用有界 scratch、加入私有索引後，batches／page runs／painter order 不變，並有容量回收政策。
- [ ] **B6. 為 benchmarking 加上 CI 門檻（先只擋回歸，不設 FPS 目標）**
  - 證據：TRACKED。`.github/workflows/cpu-renderer.yml:37-38` 明寫 "no thresholds; numbers are noisy"；`docs/status/STATUS.md:61` 列為未驗證。
  - 驗收：以同機、release、固定 warmup／samples 的相對比值（例如對 baseline 的 median 比值）設寬鬆門檻，並在 PR 貼出機器雜訊說明；不得宣稱絕對 FPS。

## C. P2｜SDK／元件行為與公開 API 誠實性

- [ ] **C1. 讓「看起來是輸入框」的元件真的能輸入，或改名**
  - 證據：OBSERVED。`crates/acme-ui/src/inputs/text_field.rs:115-117` 把 placeholder 畫成 `[ … ]` 的 Label，`disabled`／`on_change` 只存不用；`crates/acme-ui/src/inputs/textarea.rs:71-76`、`crates/acme-ui/src/inputs/input_group.rs:66` 同類。對照 `mobile_search`（ROADMAP 022）已接真 `TextInput`，桌面端不一致。
  - 驗收：`text_field`／`textarea`／`input_group` 要嘛接 `acme-textinput`（含 focus／caret／IME／readonly），要嘛改名為 `*_display`／`*_skeleton` 並在 rustdoc 標明；先寫 ADR 說明是否破壞相容性。
- [ ] **C2. `LiveRegion`／`VisuallyHidden` 進入 accesskit tree**
  - 證據：OBSERVED。`crates/acme-ui/src/foundations/live_region.rs:46-54` 與 `visually_hidden.rs:30-38` 只是 `font_size = 0.0` 的 Label；`acme-widgets` 無任何 live-region／visually-hidden 角色或屬性（grep 無命中）。`politeness` 目前完全不影響輸出。
  - 驗收：accesskit 節點帶正確 Role 與 live 屬性，polite／assertive 差異可測；Gallery 有示範頁；同時修正對照的 `docs/status/todos.md:561`。
- [ ] **C3. `CopyButton` 真正寫入剪貼簿**
  - 證據：TRACKED。`crates/acme-ui/src/foundations/copy_button.rs:64-74` 只是 Button＋訊息；`docs/status/todos.md:603`。
  - 驗收：接 `acme-platform` 剪貼簿（非同步結果要能回饋 Copied 狀態），失敗有可讀錯誤；測試涵蓋成功／權限失敗；不得在 widget 內直接呼叫平台 API 而繞過抽象層。
- [ ] **C4. `DatePicker` 的 per-cell `on_change` 未接線**
  - 證據：OBSERVED。`crates/acme-ui/src/inputs/date_picker.rs:18` 自己註明 "not yet wired per-cell"，`:261-264` 只在最外層 Column 掛 `on_click`，點任何一天都送同一訊息且無法得知是哪一天。
  - 驗收：每個日期 cell 帶自己的 key／payload（例如 `DaySelected { year, month, day }`），鍵盤可選擇且與滑鼠行為一致；有 real-layout 點擊測試。
- [ ] **C5. 清掉 widget 內的硬編色**
  - 證據：OBSERVED 且違反 `AGENTS.md`（Never hardcode theme colors inside widgets）。例：`crates/acme-ui/src/mobile/action_sheet.rs:105`、`crates/acme-ui/src/foundations/hero.rs:79`、`watermark.rs:28`、`crates/acme-ui/src/layout/section.rs:94`、`browser/image_gallery.rs:142`、`crates/acme-ui/src/lib.rs:111-129`（`fg: rgb(255,255,255)`）。
  - 驗收：改為 theme token（含 light／dark／high-contrast 三套解析），並以既有 `Theme::wcag_report` 檢查對比；回歸測試用非預設 theme pack 驗證顏色確實跟著變。
- [ ] **C6. 標示或補完仍是版面的 placeholder 元件**
  - 證據：TRACKED/OBSERVED。`crates/acme-ui/src/foundations/qr_code.rs:37-45` 只畫「⬜ 值」；`crates/acme-ui/src/charts/mod.rs:1-6` 自述為 structural placeholder；`docs/status/todos.md:427,493,561-565,603-607` 仍列多項。
  - 驗收：每個 placeholder 在 rustdoc 第一段標明 `Placeholder:`（已有部分如此），STATUS.md 逐項列出成熟度；若要真做 QR／圖表，先確認依賴政策（`deny.toml`）與是否引入新 crate。

## D. P1/P2｜發布治理（會阻擋第一次 publish）

- [ ] **D1. 把 LICENSE 檔複製進每個 crate 目錄**
  - 證據：OBSERVED。`crates/**/LICENSE*` 無命中；根目錄僅有 `LICENSE-MIT`／`LICENSE-APACHE`；`docs/guides/LICENSES.md:211` 已列 OPEN, GAP。
  - 驗收：`scripts/check_package.py` 增加規則（或 `include` 設定），並以實際解開 `.crate` 內容證明含授權檔。
- [ ] **D2. 解決 `acme-core` 名稱被 crates.io 佔用**
  - 證據：TRACKED。`docs/guides/RELEASE.md:180`（2026-11-07 查核）。
  - 驗收：與主人裁決名稱（例如統一前綴），或改為不發布的內部 crate；裁決後一次性改名並更新 `Cargo.toml`、文件、範例與 `crates.io` 引用。**此項需主人決策，不自行改名發布。**
- [ ] **D3. `cargo audit` 的兩個 RUSTSEC 例外要有關閉條件**
  - 證據：TRACKED。`.github/workflows/ci.yml:113-121` 以 `--ignore RUSTSEC-2026-0194`／`0195` 通過，註解指向 issue #3。
  - 驗收：issue 有 owner 與檢查日期；每次 CI 執行在 artifact 留下例外清單；上游修正後移除例外並確認 CI 仍綠。
- [ ] **D4. Clippy baseline 由「忽略」改為「燃盡」**
  - 證據：OBSERVED。`scripts/check_changed_clippy.py:126-148` 只擋 changed files，其餘計數後忽略；2026-11-08 曾清過 `acme-ui` 全 crate（35 條）。
  - 驗收：對每個 crate 建立 strict clippy 進度表，逐 crate 轉為 `-D warnings` 全量門檻；不得用 `#[allow]` 掩蓋新診斷。
- [ ] **D5. 版本／MIGRATION／RELEASE 文件定案**
  - 證據：TRACKED。`docs/guides/MIGRATION.md:3` 與 `RELEASE.md:3` 皆為 draft、版本未定；`RELEASE.md:137-140` 的 G17／G19 為 NOT_RUN。
  - 驗收：主人決定下一個版本號與是否發布；release commit 上以釘住的 1.88.0 跑完整閘門並保留證據。

## E. P2｜測試、結構與人工驗收

- [ ] **E1. 完成三項人工驗收並留下簽核**
  - 證據：TRACKED。`docs/guides/MANUAL_VALIDATION.md:18-19` 兩份清單皆 NOT YET MANUALLY VALIDATED；`docs/status/todos.md:71-72,80,113,126-132` 一致記載 NOT_RUN。
  - 範圍：Windows 注音（100/125/150/200%）、真實 GPU device loss 與恢復後文字完整、螢幕閱讀器（TreeItem／Row／ColumnHeader／mobile 元件）、物理觸控與 DPI。
  - 驗收：清單的機器／GPU／Windows 版本／結果欄位填妥並附截圖路徑；未完成前 README／STATUS 不得出現「已驗證」字樣（`AGENTS.md` 硬規則）。
- [ ] **E2. 拆解 Gallery 巨型 `frame()`**
  - 證據：OBSERVED。`apps/acme-gallery/src/main.rs` 共 2286 行，`frame()` 自 `:1225` 起；`docs/status/todos.md:267` 仍列為待辦。
  - 驗收：按頁面拆為 builder 函式，行為以「同一輸入產生逐位元相同 Scene」驗收（可加 scene snapshot 測試），不得順手改視覺。
- [ ] **E3. 補齊 mobile 元件測試與剩餘示範**
  - 證據：TRACKED。`docs/status/todos.md:247-253`：`mobile_avatar`／`mobile_banner`／`mobile_notification`／`mobile_list_item`／`mobile_action`／`mobile_sheet_handle` 仍缺互動與 real-layout 測試（對照已完成的 chip／search 有專屬 `*_tests.rs`）。
  - 驗收：每個模組至少涵蓋 layout kind、預設值、事件訊息、retained ID 穩定；Gallery 有對應示範。
- [ ] **E4. 讓 spinner／loader 真正動起來（含 reduced-motion）**
  - 證據：TRACKED。`docs/status/todos.md:23,243`；`crates/acme-ui/src/foundations/spinner.rs:43` 是靜態 `⟳` Label。
  - 驗收：以 `acme-animation`／runtime scheduling 驅動旋轉，reduced-motion 下停用動畫；有 frame-time 測試證明不會每幀重建整個 widget tree。
- [ ] **E5. 為 overlay／layout／chart 的 builder 補 `#[cfg(test)]`**
  - 證據：TRACKED。`docs/status/todos.md:270`。
  - 驗收：新增測試不得依賴字型或 GPU；覆蓋 builder 預設值、child 數量與 key 穩定性。
- [ ] **E6. Gallery 截圖 golden 納入 CI（自願性、但要真跑）**
  - 證據：TRACKED。`docs/status/STATUS.md:40,60`：CPU 無文字 pixel goldens 已有，Gallery／文字截圖仍未進 CI。
  - 驗收：固定解析度與字型檔（或明確標示字型依賴），在 CI 產生並比對；若跨平台字型差異無法收斂，就先只在單一 OS 上跑並在文件寫明範圍。

---

## 建議執行順序

1. **A2、A4、A5、A6**（小改動、可在同一 crate 內完成，先把後端語意與 API 誠實性補齊）
2. **A1**（需要注入 acquire 失敗的測試骨架，先寫 RED）
3. **C1、C2、C3、C4**（SDK 行為；C1 先寫 ADR 再動 API）
4. **B1–B5**（量測 → 小步行優化，每項附 before/after JSON）
5. **D1、D4**（可自動化的發布／CI 治理）
6. **E2、E3、E4**（結構與 mobile 收尾）
7. **E1、D2、D5**（需主人或人工參與者；D2 為不可逆決策，須明示授權）

## 明確不重列（已完成或已驗證）

- retained-tree 失效傳播與 keyed reorder（`crates/acme-core/src/tree.rs:139-153,218-235`）
- atlas deferred eviction／demand LRU／page eviction（`crates/acme-text/src/atlas.rs:238-247,392-400,432-458`）
- GPU fractional clip 與 analytic quad coverage（ROADMAP 017）
- mobile card／progress／loader／search／chip 的實作與 retained ID 驗收（ROADMAP 019–023）

## 來源

- 專案規範：`AGENTS.md`、`.agents/README.md`、`docs/agent-team/WORKFLOW.md`
- 規格與狀態：`docs/specs/spec.md`、`docs/specs/plan.md`、`docs/status/STATUS.md`、`docs/status/todos.md`
- 路線圖與批次報告：`docs/agent-team/ROADMAP.md`、`docs/team/roadmap-019/REPORT.md` 至 `docs/team/roadmap-023/REPORT.md`
- 發布文件：`docs/guides/RELEASE.md`、`docs/guides/LICENSES.md`、`docs/guides/MIGRATION.md`、`docs/guides/MANUAL_VALIDATION.md`、`docs/guides/BENCHMARKS.md`
- CI 定義：`.github/workflows/ci.yml`、`.github/workflows/cpu-renderer.yml`、`scripts/check_changed_clippy.py`、`scripts/check_package.py`
- CI 實跑：`gh run view 42633662227`、`gh run view 42633662154`（headSha `7171d4b2d492f44075cbe029f3ee037a2d5188d4`，均 success）