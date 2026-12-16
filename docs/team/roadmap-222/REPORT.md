# ROADMAP 222 — tree_select 顯示選取路徑，mentions 的輸入框不再縮成 0

2026-12-16。基底 `master` @ `2016313`，分支 `sdk/roadmap-222-tree-select-mentions`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Inputs 頁時發現。

## 問題

1. **`tree_select`：** 只要有選擇，就固定顯示字面的「Selected」，看不出選了哪個節點。placeholder 也用一般文字顏色。
2. **`mentions`：** 文字輸入框放在 row 裡卻沒有尺寸，寬度縮成 0，畫面上只剩「@」，placeholder 完全看不到。ROADMAP 131 修 command_bar 時遇過同樣的問題。

## 變更

- **`tree_select`：**
  - 選擇顯示成從根節點開始的路徑，例如「Documents / Taxes」，格式和 cascader 一樣；
  - 選擇的值不在任何節點裡時，顯示值本身；
  - 沒有選擇時，placeholder 用 MutedForeground。
- **`mentions`：** 輸入框加上 `flex_1`，撐滿「@」旁邊的空間，最小寬度 120px；row 改成垂直置中。
- **相容性：** 樹狀結構不變。tree_select 的 Label 文字會從「Selected」變成路徑，這是行為變更，寫在 CHANGELOG，沒有另寫 MIGRATION（照 ROADMAP 203 的前例）。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • 新增 `the_selection_reads_as_its_path`：一到三層的路徑、另一個根節點、不存在的值、淡色 placeholder<br>• 新增 `the_input_fills_the_row`：容器寬 100、240（很長的 placeholder）和 600px 時，輸入框至少 120px、在「@」右邊，空間夠時撐到右邊界 |
| Mutation | 4 個被抓到：只顯示最後一層、路徑少了上層、placeholder 不是淡色、拿掉 `flex_1`<br>最小寬度的 mutation 一開始存活，因為測試直接比對常數；改成寫死 120 後抓到<br>拿掉 `w(0)` 的 mutation 在長 placeholder 下仍然存活，表示它在這個 layout 引擎裡沒有作用，所以我刪掉了這行 |
| Gallery | 淺色和深色畫面都看過：tree_select 顯示「Documents / Taxes」，mentions 的輸入框撐滿、看得到 placeholder |
| 測試數量 | • workspace 2,764 個<br>• acmeui-ui full 1,199 個<br>• Gallery 307 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
