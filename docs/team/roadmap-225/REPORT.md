# ROADMAP 225 — tabs 標示選中的分頁

2026-12-16。基底 `master` @ `3164832`，分支 `sdk/roadmap-225-tabs-selected`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Layout 頁時發現。

## 問題

- **看不出選了哪個：** 每個分頁都是一樣的 Secondary 按鈕，只有 Underlined 樣式會在選中的分頁下面加一條 1px 的 Border 線，淺色主題下幾乎看不見。Pill 和 Segmented 完全沒有標示。
- **沒回報狀態：** 按鈕沒有選取狀態，螢幕閱讀器也分不出哪個分頁被選中。
- **設定沒作用：** `size()` 和 `full_width()` 會存起來，但從來沒被使用。

## 變更

- **選取狀態：** 每個分頁都設定 `.selected(is_selected)`，選中的分頁用主題的選取色（淡 Primary 底色、Primary 文字），也會回報選取狀態。
- **按鈕樣式：** Underlined 和 Pill 用 Subtle 按鈕，Segmented 用 Secondary。
- **底線：** Underlined 選中分頁的底線改成 2px。
- **`size()`：** 套用到按鈕尺寸（Md 對應 Medium）。
- **`full_width()`：** 每個分頁欄位加上 `flex_1` 平分整列，按鈕也撐滿欄位。

樹狀結構不變，每個分頁仍然是 Column[Button] 或 Column[Button, Separator]，所以不需要 MIGRATION。分頁會回報選取狀態，這是行為變更，寫在 CHANGELOG。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • 新增 `tabs_show_which_one_is_selected`：三種樣式都只有選中的分頁有選取狀態、按鈕樣式正確、尺寸對應、只有 Underlined 有 2px 底線<br>• 新增 `full_width_tabs_share_the_row` |
| Mutation | 7 個全部被抓到：不設選取狀態、Segmented 樣式、Underlined 和 Pill 樣式、拿掉尺寸、拿掉按鈕撐滿、拿掉 `flex_1`、底線粗細 |
| Gallery | 淺色和深色畫面都看過：「Overview」有淡 Primary 底色，「Activity」是一般文字 |
| 測試數量 | • workspace 2,768 個<br>• acmeui-ui full 1,203 個<br>• Gallery 307 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 已知、未處理

tabs 沒有點擊訊息，點分頁不會送出任何東西。要加的話會動到公開 API，需要擁有者決定。
