# ROADMAP 129 — badge、alert、banner、watermark 的預設 builder 跟著目前主題

2026-12-15。基底 `master` @ `4920068`，分支 `sdk/roadmap-129-theme-following-builders`。執行模式：Claude Opus 5.5 單一寫入者。依據：[owner 決定](../../status/owner-decisions-2026-12-15.md)的「預設 builder」一項。

## 變更

- **預設 builder 改用主題 token**：原本這幾個 builder 在建立時就用 `Theme::light()` 算出顏色，切到暗色或其他主題包時顏色不會變。現在都改成 token，畫圖時才依目前主題解析，不必重建。

  | 元件 | 改成 token 的進入點 |
  |---|---|
  | `badge` | `build()` |
  | `alert`、`banner` | `build_default()` 和 `From` |
  | `watermark` | `watermark()` |

  明確指定主題的版本照舊把該主題的顏色寫死：`build_with_theme`、`build(&theme)`、`watermark_with_theme`。字級、圓角這類非顏色的值仍然取自預設主題。
- **acmeui-ui**：
  - 新增內部的 `tone_tokens`，是 `resolve_tone` 的 token 版本。
  - status_tray 也改用它。
- **acmeui-theme**：新增 `Theme::readable_ink(status, fill)`，原本是 acme-ui 私有的 `soft_status_ink`，原封不動搬過來。
- **acmeui-style**：新增 `SuccessSoftForeground`、`WarningSoftForeground`、`DangerSoftForeground`、`InfoSoftForeground`，用在 soft 底色上的狀態色文字。
- **acmeui-widgets**：
  - 新增 `Label::text_color_in(theme)`，決定文字顏色的順序是：主題 token、固定顏色、主題前景色；之後再把 alpha 乘上 style 的 opacity。
  - 三個 host 都改用它：acme-gallery 的主畫面、`content_painter`、`apps/gallery`。
  - 所以 `Styled::opacity` 現在對 label 文字有效了；以前會被忽略。
- **`WatermarkBuilder::color`**：型別改成 `ColorToken`，`.color(ThemeColor)` 存成 `Direct`。
- **Gallery**：Overlay 頁改用預設的 `watermark()`。`watermark_with_theme` 因此不再出現在 Gallery，加進 `NOT_YET_IN_GALLERY`。

## 驗證

| Gate | 狀態 |
|---|---|
| 一致性測試 | 12 個主題包 × 亮暗兩種模式全部比對：<br>• `tone_tokens_resolve_to_resolve_tone_in_every_theme`：6 種 tone，token 解析的結果和 `resolve_tone` 一致<br>• badge `the_default_build_follows_the_current_theme`：6 種 tone × soft／solid，預設 build 沒有固定顏色，畫出的顏色和 `build_with_theme(theme)` 一致<br>• alert、banner：同樣比對 6 種 tone<br>• watermark：預設的顏色是當下主題的 muted foreground，alpha 0.3 |
| `text_color_in` 測試 | token 優先、只有固定顏色時用固定顏色、opacity 會套用到 alpha |
| Gallery 測試 | 既有的 `overlay_watermark_paints_active_muted_ink_at_configured_opacity` 換到 nord 主題包，亮暗兩種模式畫出的文字顏色都符合；這次 Gallery 改用預設 `watermark()`。Gallery 共 288 passed |
| Mutation | 以下 7 種改動都會讓測試失敗：<br>• badge 預設 build 固定顏色<br>• Success 的 soft 文字 token 錯用 `SuccessForeground`<br>• `SuccessSoftForeground` 對錯的底色計算<br>• `text_color_in` 忽略 opacity：Gallery 的 watermark 測試會失敗<br>• alert 預設 build 改用固定亮色<br>• banner 的 `From` 改用 `build(&Theme::light())`<br>• watermark 預設改用固定亮色 |
| 真實視窗 | **沒有做成**。另一個視窗擋在 Gallery 前面，視窗截圖被拒絕；依隱私規則我不做全螢幕截圖。UIA 確認 Overlay 頁的「DRAFT」浮水印存在，Gallery 沒有 panic。顏色由上面的 scene 測試驗證 |
| `cargo test --workspace --no-fail-fast` | 2,588 passed，含 golden 截圖和 benchmark 的記憶體配置預算；acmeui-ui `--features full` 1,057；`foundations` 245、`desktop` 325；其他 feature 的 `cargo check --all-targets` 都沒有警告 |
| workspace Clippy、acmeui-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS。第一次的 feature 檢查發現 `browser`、`charts` 兩個子集出現 dead-code 警告，已把 `tone_tokens` 和它的測試限定在 `foundations` feature 下 |

## 限制與發現

- **`apps/gallery` 的文字顏色優先順序變了**：原本固定顏色優先，現在和 acme-gallery 一致，改成 token 優先。只有同時設定兩者的 label 會受影響；golden 截圖沒有變化。
- **alert、banner 的文字和圖示**：仍然是主題前景色，這次只改了 soft 底色。
- **破壞性變更**：
  - `WatermarkBuilder::color` 改成 `ColorToken`。
  - `ColorToken` 多了 4 個成員。
  - 預設 builder 不再設定固定顏色，例如 `background_color`、`Label::color`。依賴這些欄位的程式碼要改用 `text_color_in`，或改讀 token。
- **人工確認**：在真實視窗切換亮色、暗色和主題包，看看實際觀感。
