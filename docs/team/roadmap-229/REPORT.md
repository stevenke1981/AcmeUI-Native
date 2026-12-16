# ROADMAP 229 — 英文不再從單字中間折行

2026-12-16。基底 `master` @ `9cf5d4c`，分支 `sdk/roadmap-229-word-wrap`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Mobile 頁時發現。

## 問題

Mobile Loader 的長訊息被折成「Pleas / e wait while the request finis / hes.」，英文單字被切斷了。

原因：
- **元件用了 Character 折行：** 以下 10 個 label 都用 `LabelWrap::Character`，會在任何字元之間斷開：
  - `mobile_loader`、`mobile_banner`、`mobile_action`、`toast`；
  - `mobile_list_item` 和 `mobile_notification` 各兩個；
  - `property_grid` 兩個。
- **Word 也不能直接用：** `LabelWrap::Word` 對應到 cosmic-text 的 `Wrap::Word`，單字比整行還寬時會直接超出範圍。這也是當初這些元件選 Character 的原因：它們的測試要求很長、沒有空白的字串也不能超出。

## 變更

- **`TextWrapMode::Word` / `LabelWrap::Word`：** 改成對應 `TextWrap::WordOrGlyph`：
  - 先在單字之間斷行；
  - 只有單字比整行還寬時，才在字元之間斷開；
  - 這仍然符合原本的說明「Break at word boundaries」，和 CSS `overflow-wrap: break-word` 一樣；
  - 中文依照 Unicode 斷行規則，在字與字之間斷開，和以前一樣。
- **三個 app 的 painter：** `apps/acme-gallery` 的兩條畫字路徑和 `apps/gallery`，都改成同樣的對應，畫字和量尺寸一致。
- **上面 10 個 label：** 改用 `LabelWrap::Word`。
- **說明文件：** `TextWrapMode` 每個值都補上說明，`LabelWrap::Word` 也更新了說明。
- **Character：** 行為不變。

這是公開 enum 的行為變更，所以寫了 MIGRATION M55。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • 新增 `word_wrap_breaks_between_words_and_splits_only_long_words`（acmeui-layout）：<br>&nbsp;&nbsp;– 用 `glyph.y` 判斷畫面上的行，並確認抓到的行數和 `line_count` 一致；<br>&nbsp;&nbsp;– Word 模式在 100–170px 五種寬度下，每一行都從單字開頭開始；<br>&nbsp;&nbsp;– Character 模式至少有一種寬度會切到單字；<br>&nbsp;&nbsp;– 很長的單字在 100px 會折成兩行以上，寬度不超過 100px<br>• 新增 `gallery_painters_split_a_word_too_long_for_its_line`（Gallery）：兩條畫字路徑都把很長的單字畫在 120px 欄內，而且分成多行<br>• 6 個元件測試的預期值改成 Word |
| 測試的修正 | 第一版用 `glyph.line` 判斷換行，但那是段落行，不是畫面上的行，所以 Word 那段檢查其實什麼也沒驗證到。改用 `y` 並加上行數一致的檢查之後才是有效的測試 |
| Mutation | 5 個全部被抓到：<br>• layout 把 Word 改回 `Word`<br>• layout 把 Word 改成 `Glyph`<br>• loader 改回 Character<br>• Gallery content painter 的對應改回 `Word`<br>• Gallery main.rs 的對應改回 `Word`<br>Gallery 的兩個 mutation 一開始存活，加了 Gallery 測試之後才被抓到 |
| Gallery | 淺色和深色畫面都看過：「Loading the next page. / Please wait while the request / finishes.」都在單字之間斷行。三張 golden 截圖不變 |
| 測試數量 | • workspace 2,772 個<br>• acmeui-ui full 1,205 個<br>• Gallery 308 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
