# ROADMAP 160 — switch 的外觀、無障礙資訊和點擊

2026-12-15。基底 `master` @ `baecc72`，#184 合併後快轉到 `20b037c`。分支 `sdk/roadmap-160-switch`。執行模式：Claude Opus 5.5 單一寫入者。

## 來源

用 regex 掃描「builder 存了值卻從來沒讀取」的欄位時，發現 `switch` 的 `on_click` 根本沒送出。截圖時又發現 switch 只畫出一條細細的直線。

## 變更

| 項目 | 之前 | 現在 |
|---|---|---|
| 外觀 | 用 card 組成。圓鈕裡是空字串 label，寬度為 0，所以只畫出一條細線 | 用 canvas 畫 36 × 20 的膠囊形：<br>• 開：Primary 軌道，PrimaryForeground 圓鈕在右側<br>• 關：MutedForeground 軌道，Surface 圓鈕在左側 |
| 無障礙資訊 | 沒有角色和狀態 | CheckBox 角色，名稱用 label，checked 反映開或關；畫面上的 label 設為 decorative，不會被念兩次 |
| 點擊 | `on_click` 存了值但從來沒送出 | 沒有 disabled 時送出 `on_click` |

AccessRole 沒有 switch 角色，新增會改到公開 enum，所以這一輪先比照 checkbox（ROADMAP 139）用 CheckBox 角色，新增角色的事記到 todos。公開 API 沒有改變。

## 掃描結果

`crates/acme-ui/src` 裡大約有 100 個欄位被標成「只寫不讀」。這是 regex 推測，透過解構讀取的欄位會被誤判，所以每一個都要個別確認。優先處理的訊息類欄位已經列在 todos。

## 驗證

| Gate | 狀態 |
|---|---|
| 繪製 | 淺色和深色主題、開和關兩種狀態都測過：軌道顏色正確、寬 36、圓角 10；圓鈕是半徑 8 的圓，圓心在離端點 10 px 的位置 |
| 無障礙資訊和點擊 | • 角色、名稱、checked 狀態都正確<br>• 內容垂直置中<br>• label 是 decorative<br>• 有 `on_click` 時會送出，disabled 時不送 |
| Mutation | 以下 6 種改動都會讓測試失敗：<br>• 不送出訊息<br>• 忽略 disabled<br>• checked 固定為 false<br>• 圓鈕左右對調<br>• 關閉時的軌道改用 border 色<br>• label 不是 decorative |
| 畫面 | 看過 Inputs 頁 switch 開和關兩種狀態的淺色、深色畫面。關閉狀態是暫時在 catalog 加一個 switch 來看；暫時的改動都已還原，golden 截圖不受影響 |
| 測試數量（快轉前量測） | • workspace 2,678 個<br>• acmeui-ui full 1,126 個<br>• Gallery 297 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings`、inputs 單一 feature 檢查 | PASS |

結構測試 `switch_checked_has_accent_track` 原本檢查第一個子節點是 card，已經不適用，改由新的繪製測試取代。
