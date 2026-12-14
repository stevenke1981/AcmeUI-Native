# ROADMAP 093 — Label text reaches platform names

2026-12-14。基底 `master` @ `7b5a176`，分支 `sdk/roadmap-093-label-value`。執行模式：Claude Opus 5.5 單一寫入者。

## 背景

ROADMAP 092 用 UI Automation 檢查 Gallery 時發現：Button 都有名稱，但所有 Text 元素（Label）的 Name 都是空的。螢幕閱讀器念到這些地方只會是一片空白。

原因出在 AccessKit 的慣例：`Role::Label` 的文字放在 `value`，平台 adapter 透過 `accesskit_consumer` 的 `label_comes_from_value` 從 value 讀出 name。`acme-accessibility` 卻只呼叫了 `set_label`。

## 變更

- `crates/acme-accessibility/src/lib.rs`：role 為 `Label` 的節點，在 `set_label` 之外再 `set_value(text)`。label 保留，讓直接讀 name 的使用端（包括既有測試）不受影響。其他 role 不變。

## 驗證

| Gate | 狀態 |
|---|---|
| `label_text_is_exported_as_the_value_platform_adapters_read` | 一般 Label 和 live Label 的 value 都等於文字，label 也保留；Button 只有 label，沒有 value |
| Mutation：拿掉 `set_value` | 測試失敗；已還原 |
| 真實視窗（在 detached HEAD 上把 092 加 093 組起來，Windows 11 150 %，用 autogui 讀 UIA） | Text 元素有名稱：「AcmeUI」「Typography」「Anatomy」「Variants」「Sizes」等；結束後還原 |
| `cargo test --locked --workspace` | 2,435 passed, 0 failed（基底 `0c95b41`） |
| workspace Clippy `-D warnings`、`cargo fmt --all -- --check` | PASS |

## 發現

- Gallery Anatomy 範例中的框線字元（`┌──┐`、`│ … │`）原本也會被念出來。已在同一個 PR 修正：六行框線改成 decorative，並加上一句 font size 0 的說明（ROADMAP 088 之後它不佔版面）。測試 `the_anatomy_diagram_reads_as_one_sentence` 確認只匯出這一句，而且第一行框線的 y 是 0。
- 用螢幕閱讀器實際收聽：`NOT_RUN`（E1）。
