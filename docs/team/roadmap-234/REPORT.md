# ROADMAP 234 — tabs 和 color_picker 送出選擇訊息

2026-12-16。基底 `master` @ `c26b440`，分支 `sdk/roadmap-234-tabs-color-select`。執行模式：Claude Opus 5.5 單一寫入者。來源：擁有者在 2026-12-16 的決定（AskUserQuestion）。

## 擁有者的決定

- **tabs：** 加上 `on_select(fn(usize) -> M)`，併入 0.3.0。
- **color_picker：** 加上每個色票各自的 `on_select(fn(&str) -> M)`，保留現有的 `on_change`。
- **app_bar：** 維持沒有底色的 Row，不改樹狀結構。
- **之後：** 做完這兩個 API 就停止自我迭代，整理 0.3.0 的發行指令。

## 問題

- **tabs：** 點分頁什麼都不會送出。
- **color_picker：** `on_change` 只是存起來，從來沒有接到任何元件上，所以點色票完全沒有反應。

## 變更

- **`tabs`：**
  - 新增 `pub on_select: Option<fn(usize) -> M>` 和 `on_select(select)`；
  - 設定後，每個分頁按鈕送出 `select(index)`；
  - 沒設定時，行為和以前一樣。
- **`color_picker`：**
  - 新增 `pub on_select: Option<fn(&str) -> M>` 和 `on_select(select)`；
  - 設定後，每張色票 card 外面包一層可點擊的 column，key 是 `{id}-s{index}-select`，送出 `select(該色票的 hex)`；
  - 沒設定時，樹狀結構不變；
  - `on_change` 保留，沒有改動，但它仍然不會被送出。
- **無障礙：** 可點擊的 column 在無障礙樹裡是 Button 角色，名稱取自子項的文字（色票名稱）。這是讀 `acmeui-accessibility` 程式碼得到的結論，這批沒有另外寫測試驗證。
- **Gallery：**
  - Foundations 頁的互動區塊新增一組可以切換的 tabs（Overview / Activity / Settings），以及一個開著的 4 色 color_picker（Ocean / Leaf / Amber / Rose），各自顯示目前選擇；
  - Gallery 的點擊判定原本不認帶訊息的 column，所以在白名單加上 `ColorSelect`；
  - 區塊標題改成「Tabs, swatches, accordion and tags — typed messages」。
- **MIGRATION M56：** `ColorPickerBuilder` 的欄位全部是 pub，用 struct literal 建立的程式要補上 `on_select`。`TabsBuilder` 有私有欄位，不能用 struct literal 建立，所以只是新增 API。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | **SDK：**<br>• `each_tab_sends_its_index`：有設定時每個分頁送出自己的 index；沒設定時都不送<br>• `each_swatch_sends_its_hex`：有設定時色票是可點擊的 column，key 和 hex 都正確，裡面是原本的 card；沒設定時格子裡直接是 card<br>**Gallery：**<br>• `tab_clicks_select_their_tab`：用真的滑鼠事件點 tabs<br>• `swatch_clicks_choose_their_colour`：用真的滑鼠事件點色票<br>• 兩個 Gallery 測試也確認重複選擇和超出範圍的訊息會被忽略 |
| Mutation | 7 個全部被抓到：<br>• tabs 都送 0<br>• tabs 不送訊息<br>• 色票送固定的 hex<br>• 色票不包 column<br>• Gallery 白名單拿掉<br>• `tab_selected` 不更新<br>• `picked_color` 不更新 |
| Gallery | 淺色和深色畫面都看過：Overview 是選中樣式，四個色票各有色塊。三張 golden 截圖不變 |
| 測試數量 | • workspace 2,780 個<br>• acmeui-ui full 1,208 個<br>• Gallery 313 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 已知、未處理

- **色票沒有鍵盤操作：** Gallery 的 Tab 鍵焦點和鍵盤操作沒有涵蓋這些 column；SDK 的無障礙層會把它們當作 Button。
- **`on_change` 仍然不會被送出：** 擁有者決定保留，沒有改動。
