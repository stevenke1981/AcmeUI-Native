# ROADMAP 223 — breadcrumb 連結像連結，form 輔助文字變淡

2026-12-16。基底 `master` @ `b009a97`，分支 `sdk/roadmap-223-breadcrumb-links`。執行模式：Claude Opus 5.5 單一寫入者。來源：視覺巡檢 Layout 頁時發現。

## 問題

1. **breadcrumb：**
   - 連結畫成 Secondary 按鈕，看起來像一般按鈕，不像麵包屑；
   - row 沒有垂直置中，「Gallery」和「/ Layout」的文字基線不齊；
   - 最後一項如果是連結，會顯示成「[Layout]」，和 ROADMAP 203 修掉的「[3]」是同一類問題；
   - 分隔符號沒有變淡；
   - `size()` 會存起來，但從來沒被使用。
2. **form：** 輔助文字的註解寫著「small muted label」，實際上卻用 Foreground。

## 變更

- **breadcrumb：**
  - row 改成 `items_center`；
  - 連結改成 Subtle 按鈕，尺寸跟著 `size()`，預設 `Sm` 對應 Small；
  - 連結都用 `with_navigation_item` 回報成導覽項目；最後一項若是連結，就是目前頁面（selected 為 true），保留原本的文字，不再加方括號；
  - 分隔符號改用 MutedForeground。
- **form：** 輔助文字改用 MutedForeground，字級維持 12px。
- **相容性：** 樹狀結構不變。行為有兩點變更：最後一個連結的文字少了方括號，連結會回報導覽狀態。都寫在 CHANGELOG。

## 驗證

| Gate | 狀態 |
|---|---|
| 單元測試 | • 新增 `links_are_subtle_navigation_buttons`：置中、Subtle、尺寸對應、導覽狀態、沒有方括號、點擊訊息、淡色分隔符號、預設 Small<br>• `form_field_shows_help_text` 新增檢查：12px 和淡色 |
| Mutation | 6 個全部被抓到：拿掉置中、改回 Secondary、拿掉尺寸、最後一項不是目前頁面、分隔符號不是淡色、form 輔助文字不是淡色 |
| Gallery | 淺色和深色畫面都看過：「Gallery / Layout」對齊在同一條線上，連結沒有按鈕外框；form 的說明變淡 |
| 測試數量 | • workspace 2,765 個<br>• acmeui-ui full 1,200 個<br>• Gallery 307 個<br>• SDK consumer 31 個 |
| Clippy `-D warnings`、`cargo fmt --check`、rustdoc `-D warnings` | PASS |

## 已知、未處理

pagination 的頁碼擠在一起。這屬於擁有者沒選的「分頁頁碼」那一項，所以沒有改。
