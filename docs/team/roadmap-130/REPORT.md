# ROADMAP 130 — label 的底線與刪除線；標記做成有底色的小塊

2026-12-15。基底 `master` @ `3abdee9`，分支 `sdk/roadmap-130-text-decorations`。執行模式：Claude Opus 5.5 單一寫入者。依據：[owner 決定](../../status/owner-decisions-2026-12-15.md)的「Label」一項。

## 變更

- **acmeui-style**：新增 `TextDecoration`，值有 `None`、`Underline`、`Strikethrough`。`line_rect` 負責算出一行文字上的線段位置：
  - 底線在基線下方 0.1 倍字級。
  - 刪除線在基線上方 0.3 倍字級，大約是小寫字母的中間。
  - 線的粗細是字級 ÷ 14，最細 1 px。
- **acmeui-text**：新增 `TextLayout::line_extents()`，回傳每一個視覺行的水平範圍和基線。
- **acmeui-widgets**：
  - `Label` 新增 `decoration` 欄位，`LabelBuilder` 新增 `.underline()`、`.strikethrough()`。
  - `Label` 比較是否相同時也會比對裝飾線，所以只改裝飾線也會觸發重畫。
- **Host**：以下三處都用文字顏色畫出每一行的線：
  - acme-gallery 的 `content_painter`（實際畫面）
  - acme-gallery 測試用的 `render_content`
  - `apps/gallery`
- **`text()`**：

  | 文字類型 | 原本 | 現在 |
  |---|---|---|
  | Delete | 把 `~~` 記號畫出來，螢幕閱讀器也會讀到 | 畫刪除線 |
  | Underline | 把 `_` 記號畫出來，螢幕閱讀器也會讀到 | 畫底線 |
  | Mark | 把 `==` 記號畫出來，螢幕閱讀器也會讀到 | 像 inline code 一樣的小塊，可以設 key；底色 `WarningSoft`，文字 `Foreground`，兩者都是主題 token |

- **Gallery**：Foundations 頁的 text 項目一起展示粗體、刪除、底線、標記四種效果。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • `line_extents_follow_each_wrapped_line`：單行時範圍等於文字寬度；換行後每一行各有一個範圍，基線依序往下<br>• `decoration_lines_sit_under_and_through_the_text`<br>• `decorations_make_labels_differ` |
| 元件測試 | • `delete_and_underline_are_decorations_without_markers`<br>• `mark_is_a_tinted_chip_readable_in_every_theme`：12 個主題包 × 亮暗兩種模式，標記文字和底色的對比都 ≥ 4.5 |
| Gallery scene 測試 | `the_catalog_text_paints_strikethrough_and_underline`：亮色和暗色下，text 項目的範圍內各畫出兩條文字顏色的細線，一條刪除線、一條底線。Gallery 共 289 passed |
| Mutation | 以下改動都會讓測試失敗：<br>• Delete 不畫線<br>• 刪除線畫到基線下方<br>• `line_extents` 不分行<br>• 標記沒有底色<br>• `Label` 比較時忽略裝飾線<br>• `content_painter` 不畫線<br><br>第一次改的是 `main.rs` 的 `render_content`，測試沒有失敗，因為它只在測試中使用，不是實際畫面的路徑。改成對 `content_painter` 做同樣的 mutation 之後，測試就會失敗 |
| 換行測試抓到的錯誤 | 第一版用 `ShapedGlyph::line` 分組，但那是原始段落的編號，同一段換行後的每一行都相同，所以三行被當成一行。已改成依基線分組 |
| 真實視窗（UIA） | • 四個文字都存在，名稱分別是「Strong · 粗體」「Deleted · 刪除」「Underlined · 底線」「Marked · 標記」<br>• 沒有任何名稱帶 `~~`、`==`、`_` 記號<br>• 沒有 panic<br>• 視窗截圖仍然被前面的視窗擋住；依隱私規則我不做全螢幕截圖 |
| `cargo test --workspace --no-fail-fast` | 2,594 passed，含 golden 截圖和記憶體配置預算；acmeui-ui `--features full` 1,059；`foundations` 247；其他 feature 的 `cargo check --all-targets` 都沒有警告 |
| workspace Clippy、acmeui-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制與發現

- **無障礙樹不會報告裝飾線**：刪除的文字只讀出文字本身，沒有回報「已刪除」。AccessKit 0.21 有 text decoration 欄位，要不要接上需要另外決定。
- **`apps/gallery` 的畫線路徑沒有測試涵蓋**。
- **破壞性變更**：`Label` 多了 `decoration` 欄位。
- **人工確認**：在真實視窗看線的位置和粗細，尤其是中文字型。
