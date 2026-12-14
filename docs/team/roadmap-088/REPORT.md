# ROADMAP 088 — VisuallyHidden takes no layout space (checklist C2)

2026-12-14。基底 `master` @ `316f96f`，分支 `sdk/roadmap-088-visually-hidden`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

`VisuallyHidden` 和 `LiveRegion` 都是 font size 0 的 Label。兩個 painter（`apps/acme-gallery/src/content_painter.rs`、`apps/gallery/src/render/content.rs`）都會跳過 font size ≤ 0 的 Label，所以畫面上看不到字。

但 layout 沒有跳過：`label_layout` 會用 16 px 的預設字級量測文字。實測一個 VisuallyHidden 佔了 147×20 px，還把後面的 Label 往下推了 20 px（column gap 另計）。「看不見但佔位」違背了 VisuallyHidden 的用途。todos 也列著「Give VisuallyHidden an accessibility-tree treatment」。

## 變更

- `crates/acme-widgets/src/lib.rs` `label_layout`：算出 font size 後，若值 ≤ 0 或 NaN，就回傳 `LayoutNode::hidden(id)`。這個節點沒有尺寸，也不參與 gap 和 wrap。`to_layout` 和 `to_layout_with_context` 兩條路徑都經過這裡。
- Label 仍然留在 widget tree，所以 accessibility tree 照樣匯出：role 是 `Label`，帶文字和 live level，bounds 為 0×0。
- Gallery Foundations 頁在 LiveRegion 範例下方新增一列：可見的說明、一個 VisuallyHidden，以及「(end of row)」。

## 驗證

| Gate | 狀態 |
|---|---|
| `acme-widgets` `zero_size_labels_take_no_layout_space` | font size 0、−3、NaN 在兩條 layout 路徑都是 0×0，而且下一個 Label 前只有一個 gap |
| `acme-ui` `visually_hidden_and_live_region_take_no_space_in_a_row` | row（gap 8）裡，VisuallyHidden 和 LiveRegion 都是 0×0，「After」緊接在「Before」加一個 gap 之後 |
| `acme-accessibility` `zero_size_labels_are_exported_without_taking_space` | 兩個 font size 0 的 Label 都以 `Role::Label` 匯出、沒有標成 hidden、live level 正確、bounds 0×0，而且可見的 Label 的 `y0 == 0` |
| Mutation：移除 `return LayoutNode::hidden(id)` | widget 測試失敗（多出 8 px gap）；已還原 |
| Gallery 截圖 golden | 3 個 golden 測試 PASS，fixture 沒變：新增的列在截圖範圍下方。另外渲染了 Foundations 頁底部確認：hidden 文字沒畫出來，「(end of row)」緊接在說明文字後 |
| `cargo test --locked --workspace` | 2,423 passed, 0 failed（rebase 前，基底 `f800e03`） |
| workspace 與 `acme-ui` all-features Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 未驗證

- 螢幕閱讀器實際念出 VisuallyHidden 的文字、播報 LiveRegion：`NOT_RUN`。平台 AccessKit adapter 仍未接上（checklist A3）。
