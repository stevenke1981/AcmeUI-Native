# ROADMAP 128 — scrim token 與狀態前景色 token；backdrop、status_tray 跟著主題

2026-12-15。基底 `master` @ `972bf56`，分支 `sdk/roadmap-128-scrim-status-tokens`。執行模式：Claude Opus 5.5 單一寫入者。依據：[owner 決定](../../status/owner-decisions-2026-12-15.md)的 `backdrop` 和 `status_tray` 兩項。「預設 builder 跟著主題」（badge、alert、banner、watermark）範圍較大，另開 ROADMAP 129。

## 變更

- **acmeui-theme**：
  - `ColorTokens` 新增 `scrim`。內建主題包的值：
    - 亮色 `SCRIM_LIGHT`：黑色 40%
    - 暗色 `SCRIM_DARK`：黑色 60%
    - high-contrast 包亮暗兩種模式都用 `SCRIM_HIGH_CONTRAST`：黑色 80%
  - `ColorTokens` 新增 `success_foreground`、`warning_foreground`、`danger_foreground`、`info_foreground`，型別是 `Option<ThemeColor>`。內建主題包都是 `None`，表示用計算出的對比色。
  - 新增 `Theme::contrasting_foreground(bg)`，就是原本 acme-ui 私有的 `contrasting_fg` 搬過來，演算法不變。
  - JSON：`scrim` 和其他顏色一樣讀寫；四個狀態前景色有設定才寫出，讀入時設為 `Some`。
- **acmeui-style**：`ColorToken` 新增 `Scrim`、`SuccessForeground`、`WarningForeground`、`DangerForeground`、`InfoForeground`。前景色 token 有主題自己的值時用它，沒有時用 `contrasting_foreground`。
- **`resolve_tone`**：主題自己的狀態前景色優先，沒有時才用計算出的對比色，和 token 的規則一致。
- **`backdrop`**：原本是透明的 Stack，什麼都不畫。現在底層是鋪滿的 scrim canvas，畫圖時才依目前主題解析 `scrim` token；子元件疊在上面，整個 backdrop 也撐滿父層。
- **`status_tray`**：原本用 `Theme::light()` 在建立時就算好顏色，所以暗色主題下顏色也不會變。現在每個 tone 用一組底色 token 和前景 token，例如 Success 用 `Success` 和 `SuccessForeground`。字級、圓角仍然取自預設主題，它們不是顏色。
- **Gallery**：backdrop 加進 Overlay 頁，status_tray 加進 Layout 頁的 Desktop 目錄，兩者從 `NOT_YET_IN_GALLERY` 移除，清單剩 6 項。

## 驗證

| Gate | 狀態 |
|---|---|
| 主題測試 | • `every_pack_has_a_translucent_scrim_per_mode`：12 個主題包 × 亮暗兩種模式，scrim 都是半透明，且亮色 < 暗色 < 高對比<br>• `scrim_and_status_foregrounds_round_trip`：JSON 來回轉換後一致；沒設定的前景色不會寫出 |
| 元件測試 | • backdrop `the_scrim_paints_the_current_themes_scrim_token`：亮色、暗色、高對比各畫出自己的 scrim<br>• status_tray `chips_use_theme_tokens_instead_of_fixed_light_colours`<br>• `status_text_is_readable_in_every_pack_and_mode`：12 包 × 2 模式 × 4 種狀態，對比都 ≥ 4.5，且和 `resolve_tone` 一致<br>• `a_themes_own_status_foreground_wins_over_the_computed_one` |
| Gallery 測試 | • `the_catalog_backdrop_paints_the_current_themes_scrim`：切換 windows11 亮色、windows11 暗色、high-contrast 暗色，Gallery 實際渲染的 scene 裡，scrim 都是一個蓋滿預覽框、顏色等於當下主題 scrim 的 quad<br>• `check_catalog` 涵蓋兩個新項目在亮暗模式下都有畫出內容<br>• Gallery 共 288 passed |
| Mutation | 以下 8 種改動都會讓測試失敗：<br>• `Scrim` 改解析成 `surface_overlay`：元件測試和 Gallery 測試都會失敗<br>• 暗色 scrim 改成和亮色一樣<br>• `DangerForeground` 忽略主題自己的值<br>• status_tray 的 Success 改用 Primary token<br>• JSON 不讀 `scrim`<br>• `resolve_tone` 忽略主題自己的值<br>• backdrop 不放 scrim<br>• 修 Clippy 改寫 scrim 測試後重做「暗色 scrim 和亮色一樣」 |
| 真實視窗 | **沒有做成**。另一個視窗擋在 Gallery 前面，視窗截圖被拒絕；依隱私規則我不做全螢幕截圖。改用上面的 Gallery scene 測試作為渲染證據 |
| `cargo test --workspace --no-fail-fast` | 2,581 passed，含 benchmark 的記憶體配置預算和 golden 截圖；acmeui-ui `--features full` 1,052；`desktop` 320、`overlay` 372；其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acmeui-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS。第一次 Clippy 擋下兩個常數 assert，已改成比較主題包的實際值 |

## 限制與發現

- **`mobile_drawer` 的遮罩**：仍然用不透明的 `surface_overlay`。要不要改用 scrim 沒有列在 owner 決定裡，留作後續。
- **status_tray 的字級和圓角**：仍然取自預設亮色主題。這兩項不是顏色，主題包目前也沒有改動它們。
- **破壞性變更**：`ColorTokens` 和 `ColorToken` 都多了成員，用 struct literal 建立主題、或對 `ColorToken` 做完整 match 的程式碼要補上。
- **人工確認**：亮色、暗色、高對比的實際觀感，等使用者在真實視窗看過再確認。
