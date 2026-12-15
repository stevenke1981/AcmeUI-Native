# ROADMAP 123 — paragraph 依 grapheme 截斷；inline code 改成底色小塊

2026-12-15。基底 `master` @ `de8abc5`，分支 `sdk/roadmap-123-typography`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

處理 todos 上「inline `code` 會畫出，也會回報，原樣的反引號」這一項時，又在 `foundations/typography.rs` 找到兩個問題：

- **`paragraph(..).ellipsis(true)` 會 panic**：它用 `&b.text[..77]` 按 byte 切字串。只要中文段落超過 80 byte（大約 27 個中文字），切點就會落在一個 3 byte 的中文字中間，直接 panic。
  - 這違反了 AGENTS.md「文字游標不用 byte offset」的原則。
  - 原本的測試只用 ASCII 的 `"a".repeat(100)`，所以一直沒抓到。
- **`text()` 的類型沒有作用**：Secondary 和 Disabled 跟一般文字一模一樣；Code、Delete、Underline、Mark 則直接把 `` ` ``、`~~`、`_`、`==` 當作文字顯示出來。

## 變更

- **`paragraph` 截斷**：改成計算 grapheme cluster，最多 80 個，超過時取前 79 個再加「…」。
  - acme-ui 新增依賴 `unicode-segmentation`。workspace 早已鎖定這個 crate，`acme-textinput` 也在用。
  - 中文、emoji 序列（例如 👨‍👩‍👧）都不會被切開。
- **inline `code`**：
  - 改成用 key 識別的小卡片，裡面是 13px 的文字，不再加反引號。
  - 原本沒有作用的 `variant` 現在會決定卡片樣式：Soft、Solid 用 Muted，Outline 用 Outlined，Ghost 則是不加外框的純文字。
  - 原本沒有作用的 `key` 也會套用。
- **`text(..).code()`**：改用同一個 code 小卡片。
- **`text()` 的 Secondary、Disabled**：改用主題的 `MutedForeground` 顏色。
- **沒有改的**：Delete、Underline、Mark 仍然保留標記符號，因為 label 目前不支援刪除線、底線、螢光標記之類的文字裝飾。

## 驗證

| Gate | 狀態 |
|---|---|
| `paragraph_ellipsis_cuts_between_characters` | 120 個中文字截成 80 個字元，結尾是「…」；短句維持原樣 |
| `paragraph_ellipsis_keeps_graphemes_whole` | 90 個 👨‍👩‍👧 截成 79 個加「…」，沒有被切開 |
| `code_inline_is_a_chip_without_backticks`、`code_variants_pick_the_chip`、`text_code_is_a_chip_without_backticks` | 產生帶 key 的卡片，文字是「foo」；Ghost 是純文字，Outline 是 Outlined |
| `secondary_and_disabled_text_are_muted` | 兩者的 `text_color` 都是 `MutedForeground` |
| Mutation | 以下 3 種改動都會讓測試失敗：<br>• 改回按 byte 切：3 個測試失敗，訊息是 `byte index 77 is not a char boundary; it is inside '體'`，這正是舊版的 panic<br>• inline code 改回帶反引號的 label<br>• Secondary 不再用 muted 顏色 |
| 真實視窗（PowerShell .NET UIAutomation） | • Foundations 頁的 code 項目讀成「cargo test -p acme-ui」<br>• 整頁沒有任何名稱帶反引號<br>• 沒有 panic |
| `cargo test --workspace` | 2,552 passed，golden 截圖也通過；acme-ui `--features full` 1,033；`inputs` 476、`layout` 600、`foundations` 243；其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |
| `python scripts/verify_sdk.py --profile cpu` | PASS |

## 限制

- **文字裝飾**：Delete、Underline、Mark 仍然顯示標記符號。要拿掉，label 得先支援文字裝飾。
- **字型**：沒有等寬字型，code 仍然用一般字型。
- **截斷長度固定**：`paragraph` 仍然固定截在 80 個 grapheme，不會依照實際寬度截斷。要依寬度截斷可以改用 label 的 `truncate`，但這會改變目前的行為，所以沒有改。
