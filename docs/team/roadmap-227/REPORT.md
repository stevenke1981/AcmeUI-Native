# ROADMAP 227 — Gallery 的 modal 畫出面板

2026-12-16。基底 `master` @ `1b49948`，分支 `sdk/roadmap-227-modal-panel`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Overlay 頁時發現。

## 問題

Overlay 頁的「Modal Demo」只看得到標題、關閉按鈕和內文，看不到面板。量像素確認：面板位置只有頁面背景色，連邊框都沒有。

原因在 Gallery 自己的 content painter：
- 它只幫非 modal 的 inline Dialog 畫面板（ROADMAP 193），modal 的面板留給 overlay pass 畫。
- 但 overlay pass 只在開啟「點擊背景收起」時才會跑。
- 預設不開，所以 modal 的面板從來沒被畫出來。

SDK 本身的 painter 沒有這個問題，只有 Gallery 有。

## 變更

- `apps/acme-gallery/src/content_painter.rs`：所有開著的 Dialog 都畫面板（surface_overlay 底色、lg 圓角、1px Border），不再跳過 modal。
- 開啟「點擊背景收起」時，overlay pass 仍然會加上遮罩，並在同一個位置把面板重畫一次蓋在上面，所以那個狀態的畫面不變。
- 只改了 Gallery，SDK 的公開 API 和樹狀結構都沒變。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 原本的 `muted_and_plain_cards_and_inline_dialogs_paint_as_the_sdk_does` 擴充成：<br>• 淺色和深色主題下，modal 與非 modal 的 Dialog 都畫出一個面板，顏色、邊框和尺寸都正確<br>• 關閉的 Dialog 就算指定了寬高，也不畫任何東西 |
| Mutation | • 加回 `!d.modal` 的條件：被抓到<br>• 拿掉 `d.open` 的檢查：存活。這是等價 mutation，因為關閉的 Dialog 在 layout 裡是 0 尺寸，`paint_dialog_panel` 本來就會跳過。這個檢查是 ROADMAP 193 留下的防禦性檢查，我保留了 |
| Gallery | 淺色和深色畫面都看過：Modal Demo 有白色或深藍色的面板和邊框，關閉按鈕在面板右上角 |
| 測試數量 | • workspace 2,769 個<br>• acmeui-ui full 1,204 個<br>• Gallery 307 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 已知、未處理

「點擊背景收起」開啟後的畫面沒有用截圖看過，因為 golden 測試只能截預設狀態。程式碼上那條路徑沒有改動。
