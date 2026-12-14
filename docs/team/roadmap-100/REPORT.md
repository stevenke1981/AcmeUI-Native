# ROADMAP 100 — Glyph-only buttons carry accessible names

2026-12-14。基底 `master` @ `857e908`（實作時的基底是 `8f703d4`，之後 rebase），分支 `sdk/roadmap-100-icon-button-names`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

很多 acme-ui 按鈕畫出來只有一個符號，例如「✕」「◀」「+」「«」「─」、FAB 的圖示和 carousel 的圓點。這些按鈕以畫出來的文字當名稱匯出，所以 UIA 讀到的就是「✕」。ROADMAP 098 的 Gallery 已經看得到這個問題：Overlay 頁有 3 個按鈕叫「✕」，speed dial 的主按鈕叫「+」。

## 變更

- `acme-widgets` `Button`：
  - 新增 `with_accessible_name(name)` 和 `accessible_name()`。
  - 只影響輔助技術讀到的名稱，畫面不變。
  - 欄位是私有的，所以不會影響外部的 struct literal。
- `acme-accessibility`：Button 的名稱依序取 `accessible_name`、`navigation_label`、畫出來的 label。
- `acme-ui` `IconName`：新增 `accessible_name()`，給只畫圖示的控制項用（例如 Plus 是 "Add"、Close 是 "Close"）。
- `acme-ui` 共 27 個元件補上名稱：
  - **Close／Dismiss**：alert、banner、toast、mobile_banner、modal、notification、lightbox、drawer、mobile_drawer、fullscreen。
  - **Remove {文字}**：tag、tag_input。
  - **上一個／下一個**：carousel 和 mobile_carousel 的 slide（mobile_carousel 的圓點用「Slide N」，目前那張是「Slide N, current」）、date_picker 的月份、pagination 的四個按鈕。
  - **增減與縮放**：zoom_view、number_input、mobile_stepper，以及 time_picker 的時和分。
  - **其他**：title_bar 和 window_controls 的視窗按鈕、transfer 的移動方向、icon_button（取 IconName）、float_button（有 label 用 label，否則取 IconName）、speed dial 主按鈕（Open actions／Close actions）、bottom_navigation（`show_labels=false` 時用 action label）。

## 驗證

| Gate | 狀態 |
|---|---|
| `an_accessible_name_replaces_the_painted_glyph`（acme-accessibility） | 「✕」加上名稱後匯出 "Close"。名稱的優先序高於 `navigation_item`。沒有設名稱的按鈕仍然匯出「✕」。 |
| `crates/acme-ui/tests/icon_button_names.rs` | 建構 27 個元件共 35 個 case。有 handler 時按鈕走另一支的元件，也各測了有 handler 的版本。測試走過整棵 widget tree，任何沒有字母或數字的按鈕都必須有名稱，名稱也要和預期一致。 |
| Mutation：bridge 忽略名稱、builder 丟掉名稱、toast 沒有名稱、pagination 有 handler 那支取錯名稱、float_button 忽略 label、speed dial 沒有名稱、bottom_navigation 沒有名稱 | 全部被測試抓到。pagination 那個 mutation 第一次存活，因為測試只走了沒有 handler 的那支；補上有 handler 的 case 之後就抓到了。 |
| 掃描 | 用括號配對解析所有 `button(…, "符號")` 呼叫，acme-ui 和 apps 已沒有沒命名的。mobile_carousel 的圓點 label 是變數，掃描器看不到，是不變式測試抓出來的。 |
| 真實視窗（autogui UIA） | Overlay 頁沒有任何叫「✕」的按鈕了，原本 3 個都讀成 "Close"，speed dial 主按鈕讀成 "Open actions"。UIA Invoke fullscreen 的 "Close" 後，"Preview Close count" 變成 1。沒有 panic。 |
| `cargo test --workspace` | rebase 前 2,468 passed；rebase 到 `857e908` 後 2,472 passed，0 failed |
| `cargo test -p acme-ui --features full` | 1,000 passed, 0 failed |
| workspace Clippy、acme-ui all-features Clippy、`cargo fmt --all -- --check` | PASS |
| CI 的 minimal feature 步驟（`--no-default-features --features inputs`、`layout`，以及各 feature 的 check） | 第一次 CI 在 ubuntu 失敗：整合測試用到的 module 需要全部 feature。測試檔加上 `#![cfg(all(feature = …))]` 後，本機重現這些步驟：inputs 460 passed、layout 584 passed，各 feature 的 check 都通過；`--features full` 下測試仍會執行 |

## 限制

- 名稱是英文常數，還沒有在地化。在地化要等 i18n 的 API 決策。
- 只用來顯示、不能按的符號 Label（例如沒有 `on_close` 的 modal「✕」、input_group 的尾端「✕」、radio 的圓點）沒有處理。
- 這次沒有改 apps/gallery（原始 Gallery）裡 render 層的空字串按鈕。
