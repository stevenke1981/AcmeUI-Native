# ROADMAP 074 — Mesh follow-ups: grow-only wgpu mask and one-pass translucent long strokes

2026-12-14。基底 `master` @ `6888ba6`（PR #97 合併後），分支 `sdk/roadmap-074-mesh-followups`。執行模式：Claude Opus 5.5 單一寫入者（lead 與實作同一人），Sonnet 5.5 未參與本批。Windows 11 Pro 22631，Rust/Cargo 1.88.0，`x86_64-pc-windows-gnu`。

處理 [ROADMAP 073 lead review](../roadmap-073/REPORT.md#lead-review) 的兩個 P3。

## 實作

| 項目 | 變更 | 紅燈 → 綠燈 |
|---|---|---|
| wgpu 遮罩只增不減 | `crates/acme-render-wgpu/src/mesh.rs`：新增 `mask_size`，遮罩只在任一軸不足時才重建，且只會變大。`MeshResources::prepare` 回傳實際遮罩尺寸。composite UV 改在 `prepare` 之後由 `normalize_uvs` 依實際遮罩尺寸換算，不再依本幀最大 mesh 尺寸。`renderer/frame.rs` 改為先準備遮罩再上傳 glyph instance。離屏測試 harness 跨幀保留遮罩，與 renderer 行為一致。 | 變異測試：`prepare` 改回以本幀尺寸換算 UV 時，新的 GPU 測試 `offscreen_mesh_reused_larger_mask_parity_ignored` 失敗；還原後於 RTX 3060／Vulkan 與 DX12 WARP 通過。[GPU 紀錄](logs/gpu-mesh.txt) |
| 長筆畫切段只合成一次 | `crates/acme-core/src/painter.rs`：`stroke_path` 預估三角形數超過單一 mesh 上限，且顏色半透明時，改在 opacity = alpha 的 layer 內以不透明色繪製。各 mesh 在 layer 內取聯集後一次合成，結果與單一 mesh 相同。不透明或短路徑不受影響。 | CPU 像素測試 `translucent_stroke_split_across_meshes_blends_once`：修正前重疊處紅色為 192（兩次合成），修正後為 128。core 測試 `split_translucent_stroke_is_grouped_in_one_layer` 檢查命令結構。 |

公開 API 無變動，Scene 命令格式無變動。

## 驗證

| Gate | 狀態 | 實測 |
|---|---|---|
| acme-core | PASS | 86 + 11 doctests / 0 / 0 |
| acme-render-cpu `tests/mesh.rs` | PASS | 8 / 0 / 0 |
| acme-render-wgpu | PASS | 83 / 0 / 8，doctest 1 / 0 / 0 |
| [GPU ignored mesh tests](logs/gpu-mesh.txt) | PASS | 2 / 0 / 0，RTX 3060 Vulkan 與 DX12 WARP |
| [Targeted Clippy](logs/clippy-targeted.txt) | PASS | 3 個套件、all-targets、all-features、`-D warnings` |
| [CPU profile](logs/cpu-profile.txt) | PASS | 3 / 3 |
| [Workspace tests](logs/workspace-test.txt) | PASS | 2,379 / 0 / 17，56 個 suites，`--locked` |

手動繁中 IME、螢幕閱讀器、真實視窗與人工 GPU 視覺檢查：**NOT_RUN**（本批不涉及輸入與無障礙）。遮罩重用的效能改善未量測。
