# ROADMAP 200 — Gallery 的 surface 色票改用 token 填色

2026-12-16。基底 `master` @ `8cbc43f`，#224 合併後 rebase 到 `ff61ddb`。分支 `sdk/roadmap-200-surface-swatches`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 199 期間看到的 Design System 頁「Base Surface Colors」。

## 變更

| 色票 | 之前 | 現在 |
|---|---|---|
| Background | 用 Outlined card 代替 | Outlined card，填 `Background` token |
| Surface | 用 Elevated card 代替（多了陰影） | Outlined card，填 `Surface` token |
| 第三個（原名「Elevated」） | 用 Interactive card 代替，畫出藍色的焦點 ring，看起來像被選取 | 改名「Overlay」，Outlined card，填 `SurfaceOverlay` token |

Foundations 頁「Surface Colors」的兩個色票也一起改。只動 Gallery，不影響 SDK。

在淺色主題下，Surface 和 Overlay 本來就都是白色；深色主題可以看出三層的差別。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | 新增 `surface_swatch_tests`，檢查三個色票都是 Outlined、填對應的 token、標籤正確 |
| Mutation | 以下 2 種改動都會讓測試失敗：<br>• 不填 token<br>• 改回 Interactive |
| 畫面 | 看過 Design System 頁色票的淺色和深色畫面（暫時改的 golden 測試檔已還原）；golden 截圖不受影響 |
| 測試數量（rebase 後） | • workspace 2,732 個<br>• acmeui-ui full 1,177 個<br>• Gallery 300 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
