# ROADMAP 214 — Gallery 的卡片圓角和 Outlined 底色改成和 SDK 一樣

2026-12-16。基底 `master` @ `115d81e`（疊在 ROADMAP 213 上），#238 合併後 rebase 到 `aae53d9`。分支 `sdk/roadmap-214-gallery-card-radius`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 193 留下的兩個不一致。

## 變更

| 項目 | SDK `painter_bridge` | Gallery（之前） | Gallery（現在） |
|---|---|---|---|
| card 預設圓角 | `radii.md`（6px） | `radii.sm`（4px） | `radii.md` |
| Outlined card 底色 | `surface` | `background` | `surface` |

兩份 Gallery painter（畫面用的 `content_painter.rs`，以及測試用的 `main.rs` `render_content`）都已對齊。只動 Gallery，SDK 不變。

既有的 5 個 Gallery 測試原本寫死了舊的畫法（Outlined 用 `background`），已改成預期 `surface`：

- `density_gallery_keeps_real_extents…`
- `card_surfaces_use_theme_tokens…`
- `paper_examples_paint_the_requested_corners…`
- `snackbar_is_bottom_fixed…`
- `palette_paint_uses_each_pack_mode…`

## Golden

| 截圖 | 差異範圍 | 內容 |
|---|---|---|
| `design_system_dark.png` | (224, 219)–(1076, 700)，287,012 個像素 | Theme packs 每一列的 Outlined card：底色從 background 變成稍亮的 surface，圓角從 4 變成 6 |
| `foundations_light.png` | (224, 174)–(548, 283)，40 個像素 | Surface Finishes 兩個方塊的圓角 |

兩張都已重新 bless。我把新舊兩張並排比對過，變動只有上面這些。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • 上面 5 個測試改成預期 `surface`<br>• `card_surfaces_use_theme_tokens…` 新增圓角檢查：沒有指定圓角時是 `radii.md` |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• `content_painter.rs` 圓角改回 sm<br>• `content_painter.rs` Outlined 改回 background<br>• `main.rs` 圓角改回 sm（一開始沒被抓到，補了圓角檢查後抓到）<br>• `main.rs` Outlined 改回 background |
| 測試數量（rebase 後） | • workspace 2,751 個<br>• acmeui-ui full 1,189 個<br>• Gallery 304 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
