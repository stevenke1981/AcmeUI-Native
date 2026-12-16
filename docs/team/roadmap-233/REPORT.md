# ROADMAP 233 — radio_cards 和 checkbox_cards 的標題不再框中有框

2026-12-16。基底 `master` @ `5cf877e`，分支 `sdk/roadmap-233-option-cards`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Inputs 頁時發現。

## 問題

`radio_cards` 和 `checkbox_cards` 的每張卡片是 Outlined card，標題是一個按鈕：
- **沒選中：** 標題是 Ghost 按鈕。Ghost 有外框，所以卡片外框裡面又有一個框，看起來像在卡片裡塞了一個輸入框。
- **選中：** 標題是實心的 Primary 按鈕。

擁有者先前沒有選「移除 Ghost 外框」，所以全域的 Ghost 樣式維持不變。這次只改這兩個元件選用哪一種按鈕。

## 變更

- **標題樣式：** 兩個元件的標題一律改用 Subtle 按鈕（沒有外框）。
- **選中狀態：** 選中或勾選的那張加上 `.selected(true)`，套用主題的選取色（淡 Primary 底色、Primary 文字），和 ROADMAP 225 的 tabs 一樣。
- **保留的部分：**
  - 打勾圖示；
  - `with_accessibility_toggled`，所以無障礙角色仍然是 toggle button；
  - 卡片本身的 variant，checkbox_cards 在有焦點時仍然用 Interactive。

樹狀結構不變。按鈕的 variant 和選取狀態這兩個值改了，屬於行為變更，寫在 CHANGELOG。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 更新兩個元件的 variant 測試，檢查：<br>• 每個標題都是 Subtle<br>• 只有選中或勾選的才有選取狀態<br>• toggled 狀態不變<br>• 焦點不會改變勾選狀態 |
| Mutation | 4 個全部被抓到：兩個元件各把 Subtle 改回 Ghost、各拿掉 `.selected(..)` |
| Gallery | Gallery 預設沒有選中任何方案，所以我暫時改成選中「Pro」，截完圖就還原，`git diff` 是空的。淺色和深色畫面都看過：沒選中的標題不再有內框，選中的有淡 Primary 底色和打勾 |
| Golden | 三張 golden 截圖不變 |
| 測試數量 | • workspace 2,776 個<br>• acmeui-ui full 1,206 個<br>• Gallery 311 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
