# ROADMAP 219 — gauge 和 progress ring 的軌道看得見，ring 的百分比置中

2026-12-16。基底 `master` @ `e189a3e`，分支 `sdk/roadmap-219-dial-tracks`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 218 報告的已知問題，以及視覺巡檢時看到的 progress ring 問題。

## 問題

1. **軌道太淡：** gauge 和 progress ring 的灰色軌道用 `muted`。淺色主題下 `muted`（#F4F5F7）和背景（#FAFBFC）幾乎一樣，看不出還剩多少。
2. **百分比疊在左上角：** progress ring 是 Stack，Stack 會把子節點都放在左上角，所以「68%」疊在圓環的左上方，沒有置中。

## 變更

- **軌道：** 兩者都改成 `border`（淺色 #E2E5EA），和 slider 的軌道一致（ROADMAP 162）。進度弧仍然是 Primary。
- **ring 的百分比：**
  - 放進一個和圓環一樣大的 Column，key 是 `{key}_label`，水平和垂直都置中；
  - 字級是圓環大小的四分之一，限制在 10 到 24px 之間，所以 48px 的圓環用 12px，「100%」也放得進圓環內側。
- **相容性：** ring 的 Stack 第二個子節點從 Label 變成 Column（MIGRATION M53）。gauge 的樹狀結構不變。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • 兩個繪製測試改成檢查顏色：軌道是 Border，進度弧是 Primary；ring 在淺色和深色主題都檢查<br>• `progress_ring_with_label` 檢查 Column 的 key、尺寸、置中、百分比文字和字級 |
| Mutation | 7 個全部被抓到：gauge 軌道改回 muted、ring 軌道改回 muted、拿掉垂直置中、拿掉水平置中、字級上限、字級比例、拿掉 Column 尺寸 |
| Gallery | 淺色和深色畫面都看過：兩個軌道都看得見，「68%」在圓環正中央；三張 golden 截圖都沒變 |
| 測試數量 | • workspace 2,759 個<br>• acmeui-ui full 1,194 個<br>• Gallery 307 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |
