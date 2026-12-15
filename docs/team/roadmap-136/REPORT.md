# ROADMAP 136 — rustdoc 連結全部修正

2026-12-15。基底 `master` @ `5261784`，分支 `sdk/roadmap-136-rustdoc-links`。執行模式：Claude Opus 5.5 單一寫入者。來源：ROADMAP 133 發現 `RUSTDOCFLAGS="-D warnings" cargo doc -p acmeui-ui --features full` 在 master 上就有 19 個錯誤。

## 變更

- **acmeui-ui，19 個**：
  - `[`Row`]`、`[`Column`]`、`[`Card`]`、`[`Button`]`、`[`ScrollView`]`、`[`WidgetNode<M>`]` 改成指向 `crate::WidgetNode` 和它的 variant。
  - `tag()` 連結改用 `fn@crate::foundations::tag`，因為同名的有函式也有模組，需要指明是函式。
  - 不存在的 `TagInput` 連結改成指向 `tag_input`。
- **workspace 其他地方，17 個**：acmeui-ui 修好後，整個 workspace 執行 `cargo doc` 才看得到這些：

  | 位置 | 修法 |
  |---|---|
  | acmeui-theme | packs 文件連到 `crate::packs::ThemePack` 和 `crate::packs::theme_by_name` |
  | acmeui-core | `size[0]` 被誤當成連結，改用 code span |
  | acmeui-style | `ThemeColor` 和 `Theme` 改指向 `acmeui_theme` |
  | acmeui-widgets | 原本連到私有模組路徑，改用公開的 re-export，例如 `acmeui_core::HitTestLayer`、`acmeui_core::Painter`、`acmeui_core::Color`；`painter_bridge` 裡的元件名稱改指向 `WidgetNode` 的 variant |
  | playground | `[scrollable]` 加上跳脫 |
  | Gallery | 原本連到只在測試時編譯的函式，改成純文字 |

- **CI**：`rust` job 在 Ubuntu 上新增「Check rustdoc links」步驟，在 `RUSTDOCFLAGS=-D warnings` 下執行：
  - `cargo doc --locked --workspace --no-deps`
  - `cargo doc --locked -p acmeui-ui --all-features --no-deps`

## 驗證

| Gate | 狀態 |
|---|---|
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | 沒有錯誤或警告 |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p acmeui-ui --features full --no-deps` | 沒有錯誤或警告 |
| Mutation | 把 `rating.rs` 的連結改回原樣，`cargo doc` 就會失敗，顯示「unresolved link to `Row`」 |
| `cargo check --workspace --all-targets`、`cargo fmt --check` | PASS |
| CI 設定 | ci.yml 用 YAML parser 讀取沒有錯誤；新步驟要等這個 PR 的 CI 實際跑過才算驗證 |

## 限制

- **只檢查 Ubuntu**：只在一個 OS 上跑。rustdoc 解析連結的結果和平台無關，所以一個就夠了。
- **改動範圍**：這次只改了文件註解和 CI，沒有任何 API 或行為的改動。
