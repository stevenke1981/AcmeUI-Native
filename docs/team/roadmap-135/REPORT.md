# ROADMAP 135 — 0.3.0 版本準備

2026-12-15。基底 `master` @ `30f3b92`，分支 `sdk/roadmap-135-release-0-3-0`。執行模式：Claude Opus 5.5 單一寫入者。依據：[owner 決定](../../status/owner-decisions-2026-12-15.md) D5。

## 變更

- **版本號**：
  - workspace 版本和 14 個內部相依都從 `0.2.0` 改成 `0.3.0`。
  - `Cargo.lock` 只改了 18 個 workspace 成員（14 個函式庫和 4 個 app）的版本行，其他套件沒有變動。
  - `DESIGN_SYSTEM_VERSION` 依決定維持 `"0.2.0"`。它是設計系統合約的版本，不是 crate 的版本。
- **`TextInputState::move_cursor_to_offset`**：
  - 改成以字元（Unicode scalar value）為單位。例如在 `"注音"` 裡，offset 1 就在兩個字之間。
  - 落在 grapheme cluster 中間時，仍然退回該 cluster 的開頭，例如 `e` 和組合重音符號之間。
  - `cursor` 欄位和 `cursor()` 仍然是用來切字串的 byte 索引。
  - 這也解決了 AGENTS.md「不要用 byte offset 當游標」和公開 API 之間的矛盾。
- **CHANGELOG**：
  - 最上方新增「v0.3.0 — prepared 2026-12-15 (not tagged, not published)」，說明這個版本包含哪些 Unreleased 段落。
  - `v0.2.3` 標題上方加註：v0.2.0 到 v0.2.3 從來沒有真正發行，沒有 tag，也沒有套件。原文都保留。
- **MIGRATION**：補上 128 到 131 之前缺的 125 到 129 破壞性變更，加上這次的變更，共 M21 到 M26：

  | ID | 內容 |
  |---|---|
  | M21 | crate 改名和版本號 |
  | M22 | 無障礙狀態 |
  | M23 | carousel、zoom_view 的訊息拆分 |
  | M24 | scrim 和狀態前景 token |
  | M25 | 預設 builder 跟著主題 |
  | M26 | 游標改成字元 offset |

  - 摘要表、使用者檢查清單和變更歷史都一起更新。
  - M21、M22、M24、M25、M26 的範例程式碼都在 SDK consumer 裡編譯並執行。
  - M23 沒有編譯：`carousel` 和 `zoom_view` 需要 `browser` feature，consumer 沒有開。
- **RELEASE.md**：
  - 記錄 D5 的決定：選擇 Option A，版本 0.3.0。
  - 版本相關的行號和數值都更新到現況。
  - 重新檢查 G20：14 個 `acmeui-*` 名稱在 crates.io index 上都是 404，代表都還沒被用。原本「名稱被占用」的風險是針對舊名 `acme-core`，D2 改名後已經解決。
  - 準備好打 tag 的指令，但**沒有執行**。
- **其他文件**：README 和 SDK guide 的版本文字改成 0.3.0。DEFAULT_TEMPLATE.md 標題的 v0.2.0 是樣板版本，跟著 `DESIGN_SYSTEM_VERSION`，所以不改。

## 驗證

| Gate | 狀態 |
|---|---|
| 游標 | 在 `acmeui-textinput` 新增測試：<br>• 中文每次移一個字<br>• 超出範圍時停在結尾<br>• 落在組合字元中間時退回 cluster 開頭<br>• BMP 以外的 emoji 算一個字<br>原本 `ime_dpi` 測試裡從 byte 換算的地方改成字元數，那個 regression test 也改成驗證字元的語意 |
| SDK consumer | `migration_snippets` 共 21 個測試，新增 m21、m22、m24、m25、m26 |
| crates.io index | 14 個名稱都是 404，檢查日期 2026-12-15 |
| 測試數量 | • `cargo check --locked --workspace --all-targets` 通過，lock 檔已同步<br>• workspace 2,621 個全部通過<br>• acmeui-ui full 1,073 個<br>• SDK consumer 31 個，`cargo build` 也通過 |
| Clippy `-D warnings`、`cargo fmt --check` | PASS |

## 限制與後續

- **打 tag 要 owner 來做**：tag 還沒打，也還沒推。指令在 RELEASE.md §7 第 10 步。依決定不發 crates.io。
- **人工驗證還沒做**：GPU device loss、注音輸入法、DPI 125/150/200 %、螢幕閱讀器都還沒有人工驗證。發行說明要照實寫成「尚待驗證」。
- **RELEASE.md §3 的舊表格**：那張表只列到 M11。已經加註完整清單在 MIGRATION.md §2，表格本身沒有重寫。
