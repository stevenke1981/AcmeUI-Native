# ROADMAP 131 — 按鈕圖示改用 Lucide 向量圖示

2026-12-15。基底 `master` @ `e1d222a`，分支 `sdk/roadmap-131-lucide-icons`。執行模式：Claude Opus 5.5 單一寫入者。依據：[owner 決定](../../status/owner-decisions-2026-12-15.md)的「Button icons」一項。

## 變更

- **圖示來源**：
  - 從 Lucide 1.91.0 官方 repo 取得 29 個 SVG，連同授權書放在 `crates/acme-widgets/assets/lucide/`。Lucide 是 ISC 授權，從 Feather 衍生的圖示是 MIT 授權。
  - `scripts/gen_lucide_icons.py` 把 SVG 壓平成 polyline（弧線誤差 0.05 單位），產生 `foundations/lucide.rs`。`--check` 可以確認產生的檔案是最新的。
- **acmeui-widgets `vector_icon`**：
  - `IconName` 從 acmeui-ui 移到這裡，`acmeui_ui::IconName` 仍然可用。
  - 新增 Filter、Save、Edit、Share、Home、Delete 六個圖示，並加上 `ALL`，標成 `#[non_exhaustive]`。
  - `IconSet` 預設是 `Lucide`，之後可以加 Fluent。`paint_icon` 負責畫圖示：線寬 2、圓頭、圓角；半透明顏色會在一個 layer 裡合成一次。
  - `icon_size_for`：14 px 的字配 16 px 的圖示。
- **Button**：
  - `leading_icon` 和 `trailing_icon` 改成收 `IconName`。原本存的是字串，但版面計算和畫面都沒有用到。
  - 版面計算會在 padding 裡預留圖示的空間；`content_layout` 讓圖示和文字整組對齊。
  - 沒有文字的按鈕，無障礙名稱會用圖示的名稱。
- **Canvas**：新增 `decorative`，設定後不會出現在無障礙樹，做法和 Label 一樣。
- **三個 host**：都會畫按鈕圖示，包括實際畫面的 `content_painter` 和 `apps/gallery`。只在測試中使用的 `render_content` 只調整文字位置。
- **元件**：

  | 元件 | 改動 |
  |---|---|
  | `icon()` | 改成跟著主題前景色的裝飾 canvas；原本 `.color()` 被忽略，現在會生效 |
  | icon_button | 改用向量圖示 |
  | float_button、speed_dial（含切換鈕） | 改用向量圖示 |
  | bottom_navigation | 改用 `with_navigation_item` 和 `selected`，回報目前項目，不再畫 ▣/▢ |
  | sidebar | 有圖示的項目改用向量圖示，目前項目只用主色標示 |
  | mobile_action、mobile_list_item | 改用裝飾圖示 |
  | mobile_chip | 選取時畫勾，並回報按下狀態；移除鈕改用圖示 |
  | mobile_search | 送出鈕改用圖示；可以點的那一列加上名稱「Search」，原本是空的 |
  | collapsible、list、title_bar、alert | 圖示在該行垂直置中 |

- **順帶修正 command_bar**：
  - 原本的問題：搜尋框沒有設寬度，被壓成 0 寬，佔位文字畫到第一個按鈕上。
  - 現在：搜尋框佔滿按鈕以外的空間，最少 120 px。
  - 發現經過：新的場景測試找到的。
- **Gallery**：
  - Foundations 頁的 icon 項目展示全部 29 個圖示。
  - command_bar 改用 Search、Filter、Save 圖示。
  - mobile_action 改用 Share、Delete 圖示。
  - bottom_navigation 的 Home 改用 Home 圖示。

## 驗證

| Gate | 狀態 |
|---|---|
| 圖示 | • 29 個圖示在 16、24、48 px 下都畫在自己的方框內，而且彼此不同<br>• 寬的方框裡會置中<br>• 空的方框或透明色不畫<br>• 半透明時只用一個 layer<br>• 線的兩端是圓頭 |
| Button | • 版面會預留圖示空間<br>• 圖示和文字整組置中<br>• 後置圖示排在整組的最後 |
| 無障礙 | 只有圖示的按鈕會用圖示名稱；明確設定的名稱優先；裝飾 canvas 不出現在樹裡 |
| 元件 | 12 個原本檢查符號文字的測試，改成檢查向量圖示：`is_icon` 會把節點畫出來，再和參考圖示的繪製指令比對 |
| Gallery scene 測試 | • icon 項目在亮色和暗色下，用前景色畫出向量線條，而且都在項目範圍內<br>• command_bar 的三個按鈕透過實際畫面的路徑，在文字左邊畫出圖示 |
| Golden 截圖 | Foundations 和 Mobile 兩頁有差異。我看過實際畫面才重新 bless：<br>• collapsible 的箭頭原本偏上，已改成置中<br>• 浮動按鈕的加號置中 |
| Mutation | 以下 10 種改動都會讓測試失敗：<br>• 不畫按鈕圖示<br>• 線的兩端沒有圓頭<br>• 不預留圖示空間<br>• 只有圖示的按鈕沒有名稱<br>• 裝飾 canvas 沒有被排除<br>• bottom_navigation 不回報目前項目<br>• 搜尋框寬度改回原樣<br>• `icon()` 忽略固定顏色<br>• 圖示對應錯誤<br>• 後置圖示位置錯誤 |
| 真實視窗（UIA） | • Layout、Overlay、Mobile 三頁的按鈕名稱都不帶圖示符號<br>• 例如：Home、Search、Saved、Find · 尋找、Filter · 篩選、Open actions、Close、Add、Create · 新增、Remove<br>• Mobile 頁原本有一個沒有名稱的按鈕，現在已經沒有<br>• Filter chip 回報按下狀態 On<br>• 沒有 panic<br>• 視窗截圖仍被前面的視窗擋住，所以外觀改看 golden 截圖 |
| 測試數量 | • workspace 2,604 個全部通過，含 golden 截圖和記憶體配置預算<br>• acmeui-ui full 1,060 個<br>• foundations 247 個<br>• 其他 feature 的 check 都沒有警告<br>• SDK consumer 25 個，新增 M20 snippet |
| Clippy `-D warnings`、`cargo fmt --check`、`gen_lucide_icons.py --check` | PASS |

## 限制與後續

- **選取記號還是文字**：
  - mobile_segmented 的「▣ … (selected)」。
  - slider_marks、multi_select。
  - 被動模式的 label：input_group、app_bar、search_input，以及沒有回呼的 chip、bottom_navigation、speed_dial。
  - 這些屬於狀態或純文字，不是按鈕圖示，留給後續處理。
- **尚未支援 Fluent**：目前沒有 Fluent `IconSet`，也還沒有讓主題或平台樣板選擇圖示集的機制。
- **浮動按鈕的圖示尺寸**：圖示依文字大小算出，所以在 56 px 的浮動按鈕上只有 15 px，偏小。
- **破壞性變更**：見遷移指南 M20。
- **人工確認**：在真實視窗看圖示的粗細和對齊，亮色和暗色都要看。
