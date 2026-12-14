# ROADMAP 108 — Gallery 導覽會框出目前步驟的目標

2026-12-15。基底 `master` @ `3905ece`，分支 `sdk/roadmap-108-tour-spotlight`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

todo 裡有一項「Tour target highlighting（scroll to + spotlight element）」還沒做。`TourStep` 已經有 `target` 欄位，但 Gallery 的導覽完全沒有設定，`tour.rs` 的註解也寫著「target spotlight placement is separate」。

元件本身不保存狀態，所以畫聚光框要由使用它的程式負責。這次在 Gallery 端完成，不需要新增 API。

## 變更（`apps/acme-gallery`）

- 新增三張有 key 的目標卡片：Search、Filters、Export。導覽的三個步驟各自用 `.target(key)` 指向其中一張。
- `TourDemo::target()`：導覽進行中時，回傳目前步驟的目標 key；導覽結束後回傳 `None`。
- 每一幀，`update_tour_spotlight` 會在 Overlay 頁的 layout 裡找出這個目標的位置。
- `paint_tour_spotlight` 用主題的 ring 色在目標外圍 3 px 畫一圈 2 px 的框。框會跟著頁面捲動，也會被 viewport 裁切。它畫在 AT 焦點框之前。
- ring 色由 062 gate 保證對比度至少 3:1（非文字元素的標準）。

## 驗證

| Gate | 狀態 |
|---|---|
| `the_spotlight_follows_each_step_target` | 三個步驟的框，位置都等於各自目標卡片的 layout 位置。按 Previous 會回到第 2 步；Finish 之後沒有框；Restart 之後框回到第 1 步；換到其他頁面就沒有框。 |
| `the_spotlight_is_painted_around_the_target_in_the_ring_colour` | 亮色和暗色模式都測。畫好的 Scene 裡有一個透明填色、ring 色邊框的 quad，位置等於目標往外擴 3 px 再扣掉捲動距離。 |
| `the_tour_names_a_target_for_each_running_step_only` | `target()` 的行為：第 1 步、第 3 步各有對應的目標，結束後是 `None` |
| Mutation | 被抓到 5 個：永遠用第 1 步的目標、結束後仍有目標、不畫框、框沒有跟著捲動、不在每一幀更新。<br>存活 1 個：拿掉「只在 Overlay 頁才找」的判斷。其他頁面本來就沒有這些 key，結果一樣是 `None`，兩者等價。這個判斷保留下來，用途是省掉在其他頁面搜尋整棵樹。 |
| 既有測試 | 導覽原本的 4 個測試照樣通過，包括「每個階段的繪製和點擊區域都正確」。 |
| 真實視窗（PowerShell .NET UIAutomation client） | 在 Overlay 頁，三張目標卡片並排出現，第 1 步的文字是「Search finds anything on the page.」。Invoke「Next」之後，出現第 2 步的文字「Filters narrow the results.」。截取視窗時，因為有別的視窗擋住而被拒絕；依隱私規則不改用整個螢幕的截圖，框由 Scene 測試驗證。沒有 panic。 |
| `cargo test --workspace` | 2,507 passed, 0 failed |
| workspace Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 限制

- 換步驟時不會自動捲動到目標。這三張卡片和導覽並排，所以一定看得到；如果目標在頁面其他地方，就需要 scroll-to。
- 框外沒有加暗色遮罩，只有外框。
- 這個做法只在 Gallery 端；元件本身不提供 spotlight 的 API。
