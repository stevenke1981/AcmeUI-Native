# ROADMAP 133 — 24 個佔位元件標成實驗性

2026-12-15。基底 `master` @ `aeeb395`，分支 `sdk/roadmap-133-experimental-placeholders`。執行模式：Claude Opus 5.5 單一寫入者。依據：[owner 決定](../../status/owner-decisions-2026-12-15.md)的「24 個佔位元件：標成實驗性，不列入 0.3.0 承諾；之後先做折線圖和長條圖的資料 API」。

## 變更

- **哪 24 個**：就是 Gallery `PLACEHOLDERS_NOT_SHOWN` 列的 24 個。這些元件只畫一張帶標題的卡片，不接受資料。
  - `browser` 12 個：audio_player、code_viewer、document_viewer、embed、map_view、media_grid、pdf_viewer、rich_text、url_preview、video_player、web_frame、web_preview。
  - `charts` 12 個：box_plot、bubble_chart、candlestick_chart、funnel_chart、heatmap、histogram、parallel_coordinates、radar_chart、radial_bar、timeline_chart、treemap、waterfall。
- **文件標記**：每個元件的 module doc 和建構函式 doc 都加上「**Experimental:** outside the 0.3.0 compatibility promise; it may change or be removed in any release」。
- **SDK guide §7**：新增「Experimental components」一節。
  - 依 module 列出這 24 個元件。
  - 說明 0.3.0 的相容承諾不包含它們，任何版本都可能修改或移除。修改仍會記在 CHANGELOG，但不需要升 minor 版本。
  - 註明接下來會先做折線圖和長條圖的資料 API。
- **API**：沒有改動。名稱、路徑和 feature 都不變，所以使用者的程式不受影響。
- **沒有用 feature 開關**：我沒有把它們改成另外開 feature 才能用。那樣算破壞性變更，而 owner 的決定只要求標成實驗性。

## 驗證

| Gate | 狀態 |
|---|---|
| 守衛測試 | `the_placeholders_are_marked_experimental_and_listed_in_the_sdk_guide`：<br>• 24 個元件的 module doc 和建構函式 doc 都有標記<br>• SDK guide 兩個標記之間列的元件，剛好就是這 24 個 |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• 拿掉建構函式 doc 的標記<br>• 改掉 module doc 的標記文字<br>• guide 少列一個元件<br>• guide 多列一個元件 |
| 原有守衛 | `placeholders_are_listed_or_captioned_as_placeholders` 仍然通過 |
| 測試數量 | workspace 2,610 個全部通過 |
| Clippy `-D warnings`、`cargo fmt --check` | PASS |

## 限制與後續

- **rustdoc 沒有實驗性標籤**：只能靠文件文字標示，`cargo doc` 不會另外顯示實驗性標籤。
- **`textarea` 不在這 24 個裡**：它在 Gallery 上標成「read-only display」，仍算在 0.3.0 承諾內。
- **既有的 rustdoc 錯誤**：`RUSTDOCFLAGS="-D warnings" cargo doc -p acmeui-ui --features full` 在 master 上就有 19 個 unresolved link 錯誤，例如 `WidgetNode`、`Row`。這次沒有新增，也還沒修，CI 沒有檢查這一項。
- **下一步**：折線圖和長條圖的資料 API。
