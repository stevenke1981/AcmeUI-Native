# ROADMAP 104 — 表示狀態與裝飾用的符號不再被當成文字朗讀

2026-12-15。基底 `master` @ `f3c0482`，分支 `sdk/roadmap-104-state-glyphs`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 100 替只畫符號的按鈕補上了名稱。todo 裡還剩兩類符號會被螢幕報讀器唸出來：

- **選項按鈕把狀態畫在文字裡**：radio cards 畫成「◉ Pro」、checkbox cards 畫成「☑ Email」、slider marks 畫成「▣ 50」。報讀器會先唸符號，而且讀不到「已選」這個狀態。
- **純裝飾的符號**：select 的「▾」、搜尋圖示「⌕」「🔍」、markdown 清單的「•」、drawer 收起時的「☰」、沒有 `on_close` 時 modal 和 fullscreen 的「✕」、拖曳把手「⋯」、日期範圍中間的「→」、multi-select chip 的「✕」、lightbox 收起時的「📷」。

另外，在真實視窗用 UIA 掃描時，發現 combobox 的展開按鈕名稱是「▾」。它的符號是在執行時才選的，所以 ROADMAP 100 只掃描原始碼字面字串的做法沒有抓到。

## 變更（`crates/acme-ui`）

不新增 API，只使用既有的 `with_accessible_name`、`with_accessibility_toggled` 和 `label_builder(..).decorative()`。

- **選項按鈕**（radio_cards、checkbox_cards、slider_marks）：
  - 名稱改用純文字，例如 `option.title`、`mark.label`。
  - 狀態改用 toggled 表達，在 UIA 是 TogglePattern。
  - 畫面上的符號不變。
- **combobox 展開按鈕**：收起時名稱是「Show options」，展開時是「Hide options」。
- **上面列出的 12 個被動符號**：標為 decorative。畫面照樣畫，但 accessibility tree 會略過。

## 驗證

| Gate | 狀態 |
|---|---|
| `crates/acme-ui/tests/state_glyph_names.rs`，6 個測試 | 選項按鈕：radio cards、checkbox cards（包括有焦點時的「▸」前綴）、slider marks 的名稱都是純文字，toggled 狀態正確。<br>被動符號：12 個元件裡，AT 不會讀到只有符號的 label。<br>畫面：裝飾符號仍然會畫出來。<br>combobox：兩種狀態的名稱都正確。 |
| Gallery `no_clickable_node_on_any_page_is_named_only_by_glyphs` | 逐頁建出 AT tree，確認可點擊的節點名稱都不是只有符號。把 combobox 改回原本的版本後，這個測試會抓到「Inputs: Button "▾"」。 |
| Mutation | 15 個改到的元件檔案，逐一換回 master 版本，每次都有測試失敗。 |
| 既有測試 | acme-ui full 原有的 992 個測試全部通過，沒有任何測試依賴這些符號被朗讀。 |
| 真實視窗（PowerShell .NET UIAutomation client） | Inputs 頁的 TogglePattern 名稱是：<br>• radio cards：「入門方案、專業方案、企業方案」<br>• checkbox cards：「電子郵件、簡訊…」<br>• slider marks：「0%…100%」，其中 50% 是 On<br>對「專業方案」做 UIA Toggle 後，它變成 On，其他兩個維持 Off。<br>修好 combobox 之前，整頁唯一以符號開頭的名稱就是那顆「▾」。沒有 panic。 |
| `cargo test --workspace` | 2,494 passed, 0 failed；acme-ui `--features full` 1,006 passed |
| 最小 feature 組合（同 CI） | `inputs` 460 passed、`layout` 584 passed，其他 feature 的 `cargo check` 都通過 |
| workspace Clippy `-D warnings`、acme-ui full Clippy、`cargo fmt --all -- --check` | PASS |

## 限制

- 被動的 `radio()` 指示點（●／○）、carousel 圓點、rating 星號：這些符號本身就是唯一的狀態資訊，標成 decorative 會讓狀態消失，所以維持原樣。要改需要 radio、slider 這類角色的 API，留待決定。
- 被動（沒有 handler 時）的 radio/checkbox cards，仍然是「◉ 標題」這樣的單一 label。
- `input_group` 的 trailing「✕」是呼叫端自己傳入的，可以用 `label_builder(..).decorative()`。
- `search_bar` 和 `drag_region` 寫死了 `Theme::light()` 的顏色，不在這次範圍內，另外記為待辦。
- 實際的報讀器（Narrator、NVDA）屬於 E1，`NOT_RUN`。
