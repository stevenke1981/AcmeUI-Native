# ROADMAP 232 — Spacing Grid 改用真正寬度的色條

2026-12-16。基底 `master` @ `9984805`，分支 `sdk/roadmap-232-spacing-bars`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Design System 頁時發現。

## 問題

Spacing Grid 的每一列都是一個 label，文字格式是 `"px4   16px — ━━━━…"`：
- **長度不準：** 長條是重複 px 次的「━」字元，所以長度取決於字元寬度，不是真正的像素寬，看不出間距的實際大小。
- **顯示成方塊：** 字型裡沒有「━」時，會變成一排缺字方塊。golden 截圖用的字型就沒有這個字元。
- **對齊靠空白：** 名稱後面用空白補齊，只有在等寬字型下才對得齊。

## 變更

`spacing_demo()` 改成一個置中的 row，裡面有兩個子項：
- 96px（`SPACING_NAME_WIDTH`）寬的名稱 label，例如「px4 16px」，所以每一列的色條起點都對齊；
- Primary 色的 Plain card，寬度就是 token 的實際 px，高 8px。

這次只改了 Gallery，SDK 沒有任何變動。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `a_spacing_token_is_a_bar_of_its_width`，用 2、16、40px 三個 token 檢查：<br>• row 置中<br>• 子項是名稱和色條<br>• 名稱文字正確<br>• 只畫出一個 Primary 色、寬度等於 px、高 8px 的方塊<br>• 三列色條的起點相同，而且在 96px 之後 |
| Mutation | 4 個全部被抓到：<br>• 色條寬度改成 2 倍<br>• 拿掉名稱的固定寬度<br>• 拿掉 `.bg`<br>• 拿掉置中 |
| Gallery | 淺色和深色畫面都看過：2px 到 40px 的色條長度依序增加，起點對齊 |
| Golden | 三張 golden 截圖不變 |
| 測試數量 | • workspace 2,776 個<br>• acmeui-ui full 1,206 個<br>• Gallery 311 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 已知、未處理

`native_button_for` 那一列的各平台按鈕高度不同，而且是靠上對齊。這是在示範各平台的按鈕尺寸，沒有改。
