# ROADMAP 117 — Dialog 的標題：畫出來，也讓螢幕報讀器念得出來

2026-12-15。基底 `master` @ `54755af`，分支 `sdk/roadmap-117-dialog-titles`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 116 用 UIA 查 Overlay 頁時，找不到「Command Palette」，也找不到「Delete draft?」。查下去發現：

- acme-widgets 的 `Dialog` 雖然有 `title` 欄位，卻既不畫、也不排進版面。
- acme-accessibility 也沒有給 dialog 任何名稱。
- acme-ui 的 `modal` 會自己把標題放成內容裡的 label，但 `confirm_dialog` 和 `command_palette` 沒有這麼做，所以它們的標題完全看不到。

## 變更

- **acme-accessibility**：Dialog 節點改用 `title` 當無障礙名稱，dialog 打開時螢幕報讀器就能念出它的名字。沒有標題的 dialog 仍然沒有名稱。
- **`confirm_dialog`**：照 `modal` 的做法，把標題當成內容裡第一個 label（20 px）。標題是空字串時不加這個 label。
- **`command_palette`**：同樣把「Command Palette」標題放成內容裡第一個 label。
- **Gallery**：兩個 dialog 以展開、非 modal 的 inline 預覽加進 Overlay 頁的展示區塊，不會在整頁蓋上遮罩，也不會擋住點擊。盤點清單從 55 項減為 53 項。

`Dialog` 本身仍然不畫標題。要讓所有 dialog 自動畫出標題，就得改 acme-widgets 的版面和繪製，golden 截圖也會跟著變，所以這次沿用 `modal` 的既有做法，在元件層把標題放進內容。

## 驗證

| Gate | 狀態 |
|---|---|
| `an_open_dialog_is_named_by_its_title` | 有標題的 Dialog 節點名稱是「Delete draft?」；沒有標題的則沒有名稱 |
| `the_title_is_painted_as_the_first_content_label`、`the_title_is_the_first_content_label` | 兩個元件的內容第一個 label 就是標題；confirm_dialog 沒有標題時不會多出 label |
| `the_dialog_previews_are_modeless_titled_and_named` | Gallery 的兩個預覽都是展開且非 modal；無障礙樹裡的 Dialog 以標題命名，也有標題 label |
| Mutation | 以下 4 種改動都會讓測試失敗：<br>• 拿掉 Dialog 名稱：accessibility 和 Gallery 測試都失敗<br>• 不加 confirm_dialog 的標題 label：單元測試和 Gallery 測試都失敗<br>• 把 command_palette 標題改成空字串：單元測試和 Gallery 測試都失敗<br>• 預覽保留 modal：Gallery 測試失敗 |
| 真實視窗（PowerShell .NET UIAutomation） | • Overlay 頁的「Command Palette」和「Delete draft? · 刪除草稿？」都是 Pane 名稱，也都以 Text 出現<br>• 「Keep」「Delete」都是 Button<br>• 側欄的 Inputs 按鈕仍然可以使用<br>• 沒有 panic |
| `cargo test --workspace` | 2,537 passed，golden 截圖也通過；acme-ui `--features full` 1,025；`inputs` 472、`layout` 596；其他 feature 的 `cargo check` 都通過 |
| workspace Clippy、acme-ui full Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- **`Dialog` 本身**：仍然不畫標題。直接用 `acme_widgets::dialog` 的程式必須自己把標題放進內容。這次已經讓它在無障礙樹裡被正確命名。
- **非 modal 的 dialog**：在 UIA 裡是 Pane，不是 Window。這是 AccessKit 對非 modal Dialog 的對應方式；modal 的情形沒有在真實視窗驗證。
- **剩下的缺口**：還有 53 項沒有 Gallery 證據。
